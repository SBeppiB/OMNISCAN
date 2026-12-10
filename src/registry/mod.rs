//! Universe Registry.
//!
//! Registers discovered universes, assigns unique identifiers, stores discovery
//! information, tracks exploration status, and persists data between sessions.

use crate::coordinates::{Coordinate, CoordinateConfig};
use crate::models::{
    Classification, EnvironmentalData, ExplorationStatus, ScanResult, ScanStatus, StructuralIntegrity,
    TemporalSignature, UniverseEntry,
};
use crate::{OmniscanError, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Unique identifier for a registered universe.
pub type UniverseId = String;

/// The on-disk storage format for the registry (custom text format, no external deps).
#[derive(Debug, Clone, Default)]
pub struct RegistryStorage {
    pub version: u32,
    pub entries: BTreeMap<String, UniverseEntry>,   // keyed by coordinate string
    pub id_index: BTreeMap<String, String>,         // unique_id -> coordinate string
    pub next_id_seed: u64,
}

/// Configuration for the registry.
#[derive(Debug, Clone)]
pub struct RegistryConfig {
    pub data_dir: PathBuf,
    pub config: CoordinateConfig,
}

impl Default for RegistryConfig {
    fn default() -> Self {
        Self {
            data_dir: PathBuf::from("data"),
            config: CoordinateConfig::default(),
        }
    }
}

/// The universe registry.
pub struct UniverseRegistry {
    config: RegistryConfig,
    entries: BTreeMap<String, UniverseEntry>,
    id_index: BTreeMap<String, String>,  // unique_id -> coordinate key
    next_id_seed: u64,
    dirty: bool,
}

impl UniverseRegistry {
    /// Create a new registry, loading from disk if a store exists.
    pub fn load(config: RegistryConfig) -> Result<Self> {
        let path = storage_path(&config.data_dir);
        let (entries, id_index, next_id_seed) = if path.exists() {
            let data = std::fs::read_to_string(&path)
                .map_err(|e| OmniscanError::Persistence(format!("read registry: {e}")))?;
            parse_storage(&data).map_err(|e| OmniscanError::Persistence(format!("parse registry: {e}")))?
        } else {
            (BTreeMap::new(), BTreeMap::new(), 1)
        };

        Ok(Self {
            config,
            entries,
            id_index,
            next_id_seed,
            dirty: false,
        })
    }

    /// Persist the registry to disk if dirty.
    pub fn save(&mut self) -> Result<()> {
        if !self.dirty {
            return Ok(());
        }
        std::fs::create_dir_all(&self.config.data_dir)
            .map_err(|e| OmniscanError::Persistence(format!("create data dir: {e}")))?;
        let storage = RegistryStorage {
            version: 1,
            entries: self.entries.clone(),
            id_index: self.id_index.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
            next_id_seed: self.next_id_seed,
        };
        let data = serialize_storage(&storage);
        let path = storage_path(&self.config.data_dir);
        std::fs::write(&path, data).map_err(|e| OmniscanError::Persistence(format!("write registry: {e}")))?;
        self.dirty = false;
        Ok(())
    }

    /// Generate the next unique identifier.
    fn next_id(&mut self) -> String {
        let id = format!("U{:06}", self.next_id_seed);
        self.next_id_seed += 1;
        id
    }

    /// Register a universe from a scan result.
    pub fn register_from_scan(&mut self, coordinate: Coordinate, scan: ScanResult) -> Result<UniverseEntry> {
        let ckey = coordinate.to_string();
        if self.entries.contains_key(&ckey) {
            return Err(OmniscanError::UniverseAlreadyRegistered(ckey));
        }
        let id = self.next_id();
        let mut entry = UniverseEntry::new(coordinate, id.clone(), Some(scan.clone()));
        entry.temporal_signature = scan.temporal_signature;
        self.entries.insert(ckey.clone(), entry);
        self.id_index.insert(id.clone(), ckey.clone());
        self.dirty = true;
        Ok(self.entries.get(&ckey).unwrap().clone())
    }

    /// Register a universe without a scan (detected signature only).
    pub fn register_detected(&mut self, coordinate: Coordinate) -> Result<UniverseEntry> {
        let ckey = coordinate.to_string();
        if self.entries.contains_key(&ckey) {
            return Err(OmniscanError::UniverseAlreadyRegistered(ckey));
        }
        let id = self.next_id();
        let entry = UniverseEntry::new(coordinate, id.clone(), None);
        self.entries.insert(ckey.clone(), entry);
        self.id_index.insert(id, ckey.clone());
        self.dirty = true;
        Ok(self.entries.get(&ckey).unwrap().clone())
    }

    /// Look up an entry by coordinate.
    pub fn get_by_coordinate(&self, coordinate: &Coordinate) -> Option<&UniverseEntry> {
        self.entries.get(&coordinate.to_string())
    }

    /// Look up an entry by unique id.
    pub fn get_by_id(&self, id: &str) -> Option<&UniverseEntry> {
        self.id_index.get(id).and_then(|ckey| self.entries.get(ckey))
    }

    /// List all registered universe coordinates.
    pub fn coordinates(&self) -> Vec<Coordinate> {
        self.entries.values().map(|e| e.coordinate).collect()
    }

    /// Count of registered universes.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Update the classification of a registered universe.
    pub fn set_classification(&mut self, id: &str, classification: Classification) -> Result<()> {
        let ckey = self.id_index_get(id).ok_or_else(|| OmniscanError::UniverseNotFound(id.to_string()))?.clone();
        let entry = self.entries.get_mut(&ckey).ok_or_else(|| OmniscanError::UniverseNotFound(id.to_string()))?;
        entry.classification = classification;
        entry.last_updated = crate::models::now_seconds();
        self.dirty = true;
        Ok(())
    }

    /// Update the exploration status of a registered universe.
    pub fn set_exploration_status(&mut self, id: &str, status: ExplorationStatus) -> Result<()> {
        let ckey = self.id_index_get(id).ok_or_else(|| OmniscanError::UniverseNotFound(id.to_string()))?.clone();
        let entry = self.entries.get_mut(&ckey).ok_or_else(|| OmniscanError::UniverseNotFound(id.to_string()))?;
        entry.exploration_status = status;
        entry.last_updated = crate::models::now_seconds();
        self.dirty = true;
        Ok(())
    }

    /// Store environmental data for an explored universe.
    pub fn set_environmental_data(&mut self, id: &str, data: EnvironmentalData) -> Result<()> {
        let ckey = self.id_index_get(id).ok_or_else(|| OmniscanError::UniverseNotFound(id.to_string()))?.clone();
        let entry = self.entries.get_mut(&ckey).ok_or_else(|| OmniscanError::UniverseNotFound(id.to_string()))?;
        entry.environmental_data = Some(data);
        entry.classification = Classification::Explored;
        entry.exploration_status = ExplorationStatus::Catalogued;
        entry.last_updated = crate::models::now_seconds();
        self.dirty = true;
        Ok(())
    }

    /// Add a tag to a universe entry.
    pub fn add_tag(&mut self, id: &str, tag: String) -> Result<()> {
        let ckey = self.id_index_get(id).ok_or_else(|| OmniscanError::UniverseNotFound(id.to_string()))?.clone();
        let entry = self.entries.get_mut(&ckey).ok_or_else(|| OmniscanError::UniverseNotFound(id.to_string()))?;
        if !entry.tags.contains(&tag) {
            entry.tags.push(tag);
            entry.last_updated = crate::models::now_seconds();
            self.dirty = true;
        }
        Ok(())
    }

    /// Set structural integrity.
    pub fn set_structural_integrity(&mut self, id: &str, integrity: StructuralIntegrity) -> Result<()> {
        let ckey = self.id_index_get(id).ok_or_else(|| OmniscanError::UniverseNotFound(id.to_string()))?.clone();
        let entry = self.entries.get_mut(&ckey).ok_or_else(|| OmniscanError::UniverseNotFound(id.to_string()))?;
        entry.structural_integrity = integrity;
        entry.last_updated = crate::models::now_seconds();
        self.dirty = true;
        Ok(())
    }

    /// Set temporal signature.
    pub fn set_temporal_signature(&mut self, id: &str, sig: TemporalSignature) -> Result<()> {
        let ckey = self.id_index_get(id).ok_or_else(|| OmniscanError::UniverseNotFound(id.to_string()))?.clone();
        let entry = self.entries.get_mut(&ckey).ok_or_else(|| OmniscanError::UniverseNotFound(id.to_string()))?;
        entry.temporal_signature = sig;
        entry.last_updated = crate::models::now_seconds();
        self.dirty = true;
        Ok(())
    }

    pub fn config(&self) -> &RegistryConfig {
        &self.config
    }

    /// Get the coordinate key for a unique id.
    pub fn id_index_get(&self, id: &str) -> Option<&String> {
        self.id_index.get(id)
    }

    /// References to all universe entries.
    pub fn entries_values(&self) -> Vec<&UniverseEntry> {
        self.entries.values().collect()
    }

    /// Mark the registry as needing persistence.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }
}

impl Drop for UniverseRegistry {
    fn drop(&mut self) {
        let _ = self.save();
    }
}

fn storage_path(data_dir: &Path) -> PathBuf {
    data_dir.join("registry.txt")
}

/// Serialize storage to the custom text format.
fn serialize_storage(storage: &RegistryStorage) -> String {
    let mut out = String::new();
    out.push_str(&format!("OMNISCAN_REGISTRY_V{}\n", storage.version));
    out.push_str(&format!("next_id_seed: {}\n", storage.next_id_seed));
    out.push_str("\n");
    for (ckey, entry) in &storage.entries {
        out.push_str(&format!("[{}]\n", ckey));
        out.push_str(&format!("unique_id={}\n", entry.unique_id));
        out.push_str(&format!("classification={}\n", entry.classification));
        out.push_str(&format!("structural_integrity={}\n", entry.structural_integrity));
        out.push_str(&format!("exploration_status={}\n", entry.exploration_status));
        out.push_str(&format!("temporal_signature={}\n", entry.temporal_signature));
        out.push_str(&format!("discovered_at={}\n", entry.discovered_at));
        out.push_str(&format!("last_updated={}\n", entry.last_updated));
        out.push_str(&format!("tags={}\n", entry.tags.join(",")));
        // discovery scan (optional)
        if let Some(scan) = &entry.discovery_scan {
            out.push_str(&format!("discovery_scan={}|{}|{}|{}|{}\n",
                scan.coordinate, scan.confidence,
                match scan.status { ScanStatus::Pending=>"PENDING", ScanStatus::Complete=>"COMPLETE", ScanStatus::Failed=>"FAILED", ScanStatus::Inconclusive=>"INCONCLUSIVE" },
                scan.temporal_signature,
                scan.scanned_at));
            out.push_str(&format!("anomaly_flags={}\n", scan.anomaly_flags.join(",")));
        } else {
            out.push_str("discovery_scan=0\n");
        }
        // environmental data (optional)
        if let Some(env) = &entry.environmental_data {
            out.push_str(&format!("environmental_data=1|{}|{}|{}|{}|{}\n",
                env.atmosphere.as_deref().unwrap_or(""),
                env.temperature_kelvin.unwrap_or(0.0),
                env.gravity_standard.unwrap_or(0.0),
                env.biosphere.as_deref().unwrap_or(""),
                env.notes.as_deref().unwrap_or("")));
        } else {
            out.push_str("environmental_data=0\n");
        }
        out.push_str("\n");
    }
    out
}

/// Parse storage from the custom text format.
fn parse_storage(data: &str) -> Result<(BTreeMap<String, UniverseEntry>, BTreeMap<String, String>, u64)> {
    let mut _version: u32 = 1;
    let mut next_id_seed: u64 = 1;
    let mut entries: BTreeMap<String, UniverseEntry> = BTreeMap::new();
    let mut id_index: BTreeMap<String, String> = BTreeMap::new();

    let mut lines = data.lines().peekable();
    while let Some(line) = lines.next() {
        let line = line.trim();
        if line.is_empty() { continue; }
        if let Some(rest) = line.strip_prefix("OMNISCAN_REGISTRY_V") {
            _version = rest.parse().unwrap_or(1);
            continue;
        }
        if let Some(rest) = line.strip_prefix("next_id_seed:") {
            next_id_seed = rest.trim().parse().unwrap_or(1);
            continue;
        }
        // Entry block: [coordinate]
        if let Some(ckey) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            let mut entry = UniverseEntry {
                coordinate: Coordinate::parse(ckey, &CoordinateConfig::default())
                    .map_err(|e| OmniscanError::Persistence(format!("bad coordinate in registry: {e}")))?,
                unique_id: String::new(),
                classification: Classification::Detected,
                structural_integrity: StructuralIntegrity::Unknown,
                exploration_status: ExplorationStatus::Unexplored,
                temporal_signature: TemporalSignature::Undetected,
                discovery_scan: None,
                environmental_data: None,
                discovered_at: 0,
                last_updated: 0,
                tags: Vec::new(),
            };
            // Read fields until blank line or next block or EOF.
            while let Some(l) = lines.peek() {
                let l = l.trim();
                if l.is_empty() || l.starts_with('[') { break; }
                let l = lines.next().unwrap();
                parse_entry_field(l, &mut entry)?;
            }
            let id = entry.unique_id.clone();
            let ckey_s = entry.coordinate.to_string();
            id_index.insert(id.clone(), ckey_s.clone());
            entries.insert(ckey_s, entry);
            continue;
        }
    }

    let id_index: BTreeMap<String, String> = id_index;
    Ok((entries, id_index, next_id_seed))
}

fn parse_entry_field(line: &str, entry: &mut UniverseEntry) -> Result<()> {
    let (key, val) = split_kv(line)?;
    match key {
        "unique_id" => entry.unique_id = val.to_string(),
        "classification" => entry.classification = parse_classification(&val)?,
        "structural_integrity" => entry.structural_integrity = parse_integrity(&val)?,
        "exploration_status" => entry.exploration_status = parse_exploration_status(&val)?,
        "temporal_signature" => entry.temporal_signature = parse_temporal(&val)?,
        "discovered_at" => entry.discovered_at = val.parse().map_err(|e| OmniscanError::Persistence(format!("bad discovered_at: {e}")))?,
        "last_updated" => entry.last_updated = val.parse().map_err(|e| OmniscanError::Persistence(format!("bad last_updated: {e}")))?,
        "tags" => entry.tags = if val.is_empty() { Vec::new() } else { val.split(',').map(|s| s.to_string()).collect() },
        "discovery_scan" => {
            if val == "0" { entry.discovery_scan = None; }
            else if let Some(scan) = parse_discovery_scan(val)? { entry.discovery_scan = Some(scan); }
        }
        "anomaly_flags" => {
            if let Some(scan) = entry.discovery_scan.as_mut() {
                scan.anomaly_flags = if val.is_empty() { Vec::new() } else { val.split(',').map(|s| s.to_string()).collect() };
            }
        }
        "environmental_data" => {
            if val != "0" {
                entry.environmental_data = parse_environmental_data(val)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn split_kv(line: &str) -> Result<(&str, &str)> {
    let mut parts = line.splitn(2, '=');
    let key = parts.next().ok_or_else(|| OmniscanError::Persistence(format!("missing key in `{line}`")))?;
    let val = parts.next().ok_or_else(|| OmniscanError::Persistence(format!("missing value in `{line}`")))?;
    Ok((key, val))
}

fn parse_classification(val: &str) -> Result<Classification> {
    match val {
        "DETECTED" => Ok(Classification::Detected),
        "CLASSIFIED" => Ok(Classification::Classified),
        "EXPLORED" => Ok(Classification::Explored),
        _ => Err(OmniscanError::Persistence(format!("unknown classification `{val}`"))),
    }
}

fn parse_integrity(val: &str) -> Result<StructuralIntegrity> {
    match val {
        "UNKNOWN" => Ok(StructuralIntegrity::Unknown),
        "STABLE" => Ok(StructuralIntegrity::Stable),
        "UNSTABLE" => Ok(StructuralIntegrity::Unstable),
        "COLLAPSING" => Ok(StructuralIntegrity::Collapsing),
        _ => Err(OmniscanError::Persistence(format!("unknown integrity `{val}`"))),
    }
}

fn parse_exploration_status(val: &str) -> Result<ExplorationStatus> {
    match val {
        "UNEXPLORED" => Ok(ExplorationStatus::Unexplored),
        "SURVEYED" => Ok(ExplorationStatus::Surveyed),
        "MAPPED" => Ok(ExplorationStatus::Mapped),
        "CATALOGUED" => Ok(ExplorationStatus::Catalogued),
        _ => Err(OmniscanError::Persistence(format!("unknown exploration status `{val}`"))),
    }
}

fn parse_temporal(val: &str) -> Result<TemporalSignature> {
    match val {
        "UNDETECTED" => Ok(TemporalSignature::Undetected),
        "DETECTED" => Ok(TemporalSignature::Detected),
        _ => Err(OmniscanError::Persistence(format!("unknown temporal signature `{val}`"))),
    }
}

fn parse_discovery_scan(val: &str) -> Result<Option<ScanResult>> {
    if val == "0" { return Ok(None); }
    let parts: Vec<&str> = val.split('|').collect();
    if parts.len() != 5 {
        return Err(OmniscanError::Persistence(format!("bad discovery_scan `{val}`")));
    }
    let coordinate = Coordinate::parse(parts[0], &CoordinateConfig::default())
        .map_err(|e| OmniscanError::Persistence(format!("bad scan coordinate: {e}")))?;
    let confidence: f64 = parts[1].parse().map_err(|e| OmniscanError::Persistence(format!("bad confidence: {e}")))?;
    let status = match parts[2] {
        "PENDING" => ScanStatus::Pending,
        "COMPLETE" => ScanStatus::Complete,
        "FAILED" => ScanStatus::Failed,
        "INCONCLUSIVE" => ScanStatus::Inconclusive,
        _ => return Err(OmniscanError::Persistence(format!("bad scan status `{}`", parts[2]))),
    };
    let temporal = parse_temporal(parts[3])?;
    let scanned_at: u64 = parts[4].parse().map_err(|e| OmniscanError::Persistence(format!("bad scanned_at: {e}")))?;
    Ok(Some(ScanResult {
        coordinate,
        confidence,
        status,
        temporal_signature: temporal,
        scanned_at,
        anomaly_flags: Vec::new(),
    }))
}

fn parse_environmental_data(val: &str) -> Result<Option<EnvironmentalData>> {
    let parts: Vec<&str> = val.split('|').collect();
    if parts.len() != 5 {
        return Err(OmniscanError::Persistence(format!("bad environmental_data `{val}`")));
    }
    Ok(Some(EnvironmentalData {
        atmosphere: if parts[0].is_empty() { None } else { Some(parts[0].to_string()) },
        temperature_kelvin: if parts[1].parse::<f64>().unwrap_or(0.0) == 0.0 && parts[1] != "0" { None } else { parts[1].parse::<f64>().ok() },
        gravity_standard: if parts[2].parse::<f64>().unwrap_or(0.0) == 0.0 && parts[2] != "0" { None } else { parts[2].parse::<f64>().ok() },
        biosphere: if parts[3].is_empty() { None } else { Some(parts[3].to_string()) },
        notes: if parts[4].is_empty() { None } else { Some(parts[4].to_string()) },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coordinates::*;

    fn test_config(name: &str) -> RegistryConfig {
        let dir = PathBuf::from(format!("data/tmp_registry_{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        RegistryConfig {
            data_dir: dir,
            config: CoordinateConfig::default(),
        }
    }

    #[test]
    fn register_and_lookup() {
        let mut reg = UniverseRegistry::load(test_config("lookup")).unwrap();
        let c = Coordinate::parse("S01-D04-I143-P078", &reg.config().config).unwrap();
        let scan = ScanResult::new(c, 0.95);
        let entry = reg.register_from_scan(c, scan).unwrap();
        assert_eq!(entry.unique_id, "U000001");
        assert_eq!(reg.get_by_id("U000001").unwrap().unique_id, "U000001");
        assert_eq!(reg.get_by_coordinate(&c).unwrap().unique_id, "U000001");
    }

    #[test]
    fn reject_duplicate() {
        let mut reg = UniverseRegistry::load(test_config("dup")).unwrap();
        let c = Coordinate::parse("S01-D01-I001-P000", &reg.config().config).unwrap();
        reg.register_detected(c).unwrap();
        assert!(reg.register_detected(c).is_err());
    }

    #[test]
    fn id_sequence_increments() {
        let mut reg = UniverseRegistry::load(test_config("seq")).unwrap();
        let c1 = Coordinate::parse("S01-D01-I001-P000", &reg.config().config).unwrap();
        let c2 = Coordinate::parse("S01-D01-I002-P000", &reg.config().config).unwrap();
        reg.register_detected(c1).unwrap();
        let e2 = reg.register_detected(c2).unwrap();
        assert_eq!(e2.unique_id, "U000002");
    }

    #[test]
    fn update_classification_and_env() {
        let mut reg = UniverseRegistry::load(test_config("env")).unwrap();
        let c = Coordinate::parse("S01-D01-I001-P000", &reg.config().config).unwrap();
        let id = reg.register_detected(c).unwrap().unique_id.clone();
        reg.set_classification(&id, Classification::Classified).unwrap();
        reg.set_environmental_data(&id, EnvironmentalData {
            atmosphere: Some("nitrogen-oxygen".into()),
            temperature_kelvin: Some(288.0),
            gravity_standard: Some(1.0),
            biosphere: Some("terrestrial".into()),
            notes: None,
        }).unwrap();
        let e = reg.get_by_id(&id).unwrap();
        assert_eq!(e.classification, Classification::Explored);
        assert_eq!(e.environmental_data.as_ref().unwrap().temperature_kelvin, Some(288.0));
    }

    #[test]
    fn serialize_and_parse_roundtrip() {
        let mut reg = UniverseRegistry::load(test_config("roundtrip")).unwrap();
        let c = Coordinate::parse("S01-D04-I143-P078", &reg.config().config).unwrap();
        let scan = ScanResult::new(c, 0.92);
        reg.register_from_scan(c, scan).unwrap();
        let c2 = Coordinate::parse("S02-D01-I009-P003", &reg.config().config).unwrap();
        reg.register_detected(c2).unwrap();

        let storage = RegistryStorage {
            version: 1,
            entries: reg.entries.clone(),
            id_index: reg.id_index.iter().map(|(k,v)|(k.clone(),v.clone())).collect(),
            next_id_seed: reg.next_id_seed,
        };
        let data = serialize_storage(&storage);
        let (entries, id_index, seed) = parse_storage(&data).unwrap();
        assert_eq!(seed, reg.next_id_seed);
        assert_eq!(entries.len(), 2);
        assert_eq!(id_index.get("U000001").unwrap(), &c.to_string());
        let e = entries.get(&c.to_string()).unwrap();
        assert_eq!(e.discovery_scan.as_ref().unwrap().confidence, 0.92);
    }
}
