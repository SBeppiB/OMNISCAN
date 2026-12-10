//! Exploration Database.
//!
//! Stores universe descriptions, records exploration status, stores environmental
//! information when available, and distinguishes between detected, classified and
//! explored universes. Builds on the Universe Registry.

use crate::coordinates::{Coordinate, CoordinateConfig};
use crate::models::{
    Classification, EnvironmentalData, ExplorationStatus, ScanResult, UniverseEntry,
};
use crate::registry::UniverseRegistry;
use crate::{OmniscanError, Result};
use std::collections::BTreeMap;

/// A human-readable description of a universe.
#[derive(Debug, Clone)]
pub struct UniverseDescription {
    pub coordinate: Coordinate,
    pub summary: String,
    pub notable_features: Vec<String>,
    pub hazards: Vec<String>,
}

/// Query results grouped by classification.
#[derive(Debug, Clone, Default)]
pub struct ClassificationSummary {
    pub detected: Vec<Coordinate>,
    pub classified: Vec<Coordinate>,
    pub explored: Vec<Coordinate>,
}

/// The exploration database.
pub struct ExplorationDatabase {
    registry: UniverseRegistry,
    descriptions: BTreeMap<String, UniverseDescription>, // keyed by coordinate string
}

impl ExplorationDatabase {
    pub fn load(registry: UniverseRegistry) -> Self {
        Self {
            registry,
            descriptions: BTreeMap::new(),
        }
    }

    pub fn registry(&self) -> &UniverseRegistry {
        &self.registry
    }

    pub fn registry_mut(&mut self) -> &mut UniverseRegistry {
        &mut self.registry
    }

    /// Register a detected universe (signature only, no info).
    pub fn register_detected(&mut self, coordinate: Coordinate) -> Result<UniverseEntry> {
        self.registry.register_detected(coordinate)
    }

    /// Register a universe from a scan result.
    pub fn register_from_scan(&mut self, coordinate: Coordinate, scan: ScanResult) -> Result<UniverseEntry> {
        self.registry.register_from_scan(coordinate, scan)
    }

    /// Store or update a description for a universe.
    pub fn set_description(&mut self, id: &str, description: UniverseDescription) -> Result<()> {
        self.registry.get_by_id(id).ok_or_else(|| OmniscanError::UniverseNotFound(id.to_string()))?;
        let ckey = self.registry.get_by_id(id).unwrap().coordinate.to_string();
        self.descriptions.insert(ckey, description);
        self.registry.mark_dirty();
        Ok(())
    }

    /// Get the description for a universe by id.
    pub fn description(&self, id: &str) -> Option<&UniverseDescription> {
        let ckey = self.registry.id_index_get(id)?;
        self.descriptions.get(ckey)
    }

    /// Record exploration status for a universe.
    pub fn set_exploration_status(&mut self, id: &str, status: ExplorationStatus) -> Result<()> {
        self.registry.set_exploration_status(id, status)
    }

    /// Store environmental data (marks universe as explored).
    pub fn set_environmental_data(&mut self, id: &str, data: EnvironmentalData) -> Result<()> {
        self.registry.set_environmental_data(id, data)
    }

    /// Classify a universe (detected -> classified).
    pub fn classify(&mut self, id: &str, classification: Classification) -> Result<()> {
        self.registry.set_classification(id, classification)
    }

    /// Look up an entry by coordinate.
    pub fn get_by_coordinate(&self, coordinate: &Coordinate) -> Option<&UniverseEntry> {
        self.registry.get_by_coordinate(coordinate)
    }

    /// Look up an entry by unique id.
    pub fn get_by_id(&self, id: &str) -> Option<&UniverseEntry> {
        self.registry.get_by_id(id)
    }

    /// Summary of all universes grouped by classification.
    pub fn classification_summary(&self) -> ClassificationSummary {
        let mut summary = ClassificationSummary::default();
        for entry in self.registry.entries_values() {
            match entry.classification {
                Classification::Detected => summary.detected.push(entry.coordinate),
                Classification::Classified => summary.classified.push(entry.coordinate),
                Classification::Explored => summary.explored.push(entry.coordinate),
            }
        }
        summary
    }

    /// All explored universes.
    pub fn explored(&self) -> Vec<&UniverseEntry> {
        self.registry.entries_values().into_iter()
            .filter(|e| e.classification == Classification::Explored)
            .collect()
    }

    /// All detected-but-not-classified universes.
    pub fn detected_only(&self) -> Vec<&UniverseEntry> {
        self.registry.entries_values().into_iter()
            .filter(|e| e.classification == Classification::Detected)
            .collect()
    }

    /// Count of universes by classification.
    pub fn counts(&self) -> (usize, usize, usize) {
        let (mut detected, mut classified, mut explored) = (0, 0, 0);
        for entry in self.registry.entries_values() {
            match entry.classification {
                Classification::Detected => detected += 1,
                Classification::Classified => classified += 1,
                Classification::Explored => explored += 1,
            }
        }
        (detected, classified, explored)
    }

    /// Total registered universes.
    pub fn len(&self) -> usize {
        self.registry.len()
    }

    pub fn is_empty(&self) -> bool {
        self.registry.is_empty()
    }

    /// Persist the database (registry) to disk.
    pub fn save(&mut self) -> Result<()> {
        self.registry.save()
    }

    pub fn config(&self) -> &CoordinateConfig {
        &self.registry.config().config
    }
}

/// Generate a formatted scan report for a universe.
pub fn generate_report(db: &ExplorationDatabase, coordinate: &Coordinate) -> Result<String> {
    let entry = db.get_by_coordinate(coordinate)
        .ok_or_else(|| OmniscanError::UniverseNotFound(coordinate.to_string()))?;
    let env_available = entry.environmental_data.is_some();
    let report = crate::models::ScanReport {
        coordinate: entry.coordinate,
        classification: entry.classification,
        structural_integrity: entry.structural_integrity,
        temporal_signature: entry.temporal_signature,
        environmental_data: env_available,
        exploration_status: entry.exploration_status,
        coordinate_acquisition: true,
        structural_scan: entry.discovery_scan.is_some(),
        anomaly_detection: true,
        recommendation: if entry.classification == Classification::Explored {
            "No further investigation required.".into()
        } else {
            "Further investigation recommended.".into()
        },
    };
    Ok(format_report(&report))
}

fn format_report(report: &crate::models::ScanReport) -> String {
    let mut out = String::new();
    out.push_str("OMNISCAN :: SCAN REPORT\n");
    out.push_str("\n");
    out.push_str(&format!("Universe: {}\n", report.coordinate));
    out.push_str("\n");
    out.push_str(&format!("Classification: {}\n", report.classification));
    out.push_str(&format!("Structural Integrity: {}\n", report.structural_integrity));
    out.push_str(&format!("Temporal Signature: {}\n", report.temporal_signature));
    out.push_str(&format!("Environmental Data: {}\n", if report.environmental_data { "AVAILABLE" } else { "UNAVAILABLE" }));
    out.push_str(&format!("Exploration Status: {}\n", report.exploration_status));
    out.push_str("\n");
    out.push_str(&format!("Coordinate Acquisition: {}\n", if report.coordinate_acquisition { "SUCCESS" } else { "FAILED" }));
    out.push_str(&format!("Structural Scan: {}\n", if report.structural_scan { "COMPLETE" } else { "PENDING" }));
    out.push_str(&format!("Anomaly Detection: {}\n", if report.anomaly_detection { "COMPLETE" } else { "PENDING" }));
    out.push_str("\n");
    out.push_str(&format!("{}\n", report.recommendation));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coordinates::*;
    use crate::models::EnvironmentalData;

    fn make_db(name: &str) -> (ExplorationDatabase, Coordinate) {
        use std::path::PathBuf;
        let dir = PathBuf::from(format!("data/tmp_db_{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        let config = crate::registry::RegistryConfig {
            data_dir: dir,
            config: CoordinateConfig::default(),
        };
        let registry = UniverseRegistry::load(config).unwrap();
        let c = Coordinate::parse("S01-D04-I143-P078", &CoordinateConfig::default()).unwrap();
        (ExplorationDatabase::load(registry), c)
    }

    #[test]
    fn register_and_classify() {
        let (mut db, c) = make_db("classify");
        let entry = db.register_detected(c).unwrap();
        let id = entry.unique_id.clone();
        assert_eq!(db.classification_summary().detected.len(), 1);
        db.classify(&id, Classification::Classified).unwrap();
        let summary = db.classification_summary();
        assert_eq!(summary.classified.len(), 1);
        assert_eq!(summary.detected.len(), 0);
    }

    #[test]
    fn explored_with_env_data() {
        let (mut db, c) = make_db("envdata");
        let entry = db.register_detected(c).unwrap();
        let id = entry.unique_id.clone();
        db.set_environmental_data(&id, EnvironmentalData {
            atmosphere: Some("nitrogen-oxygen".into()),
            temperature_kelvin: Some(288.0),
            gravity_standard: Some(1.0),
            biosphere: Some("terrestrial".into()),
            notes: None,
        }).unwrap();
        let e = db.get_by_id(&id).unwrap();
        assert_eq!(e.classification, Classification::Explored);
        assert_eq!(db.explored().len(), 1);
        assert_eq!(db.detected_only().len(), 0);
    }

    #[test]
    fn generate_report_output() {
        let (mut db, c) = make_db("report");
        db.register_detected(c).unwrap();
        let report = generate_report(&db, &c).unwrap();
        assert!(report.contains("OMNISCAN :: SCAN REPORT"));
        assert!(report.contains("S01-D04-I143-P078"));
        assert!(report.contains("Further investigation recommended."));
    }
}
