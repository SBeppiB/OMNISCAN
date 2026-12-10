//! Anomaly Detector.
//!
//! Identifies unusual structural signatures, detects incomplete or inconsistent
//! scan data, and represents True Infinity Rift interference. Anomalies are
//! tracked without assuming their origins.

use crate::coordinates::{Coordinate, CoordinateConfig};
use crate::models::{ScanResult, ScanStatus, UniverseEntry};
use crate::{Result};
use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// A detected anomaly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anomaly {
    pub id: String,
    pub coordinate: Coordinate,
    pub kind: AnomalyKind,
    pub severity: AnomalySeverity,
    pub description: String,
    pub detected_at: u64,
    pub related_coordinates: Vec<Coordinate>,
}

/// The kind of anomaly, without assuming origin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AnomalyKind {
    /// Scan data is incomplete or inconsistent.
    IncompleteScanData,
    /// Structural signature does not match any known pattern.
    UnusualStructuralSignature,
    /// True Infinity Rift interference.
    TrueInfinityRiftInterference,
    /// Coordinate sits at a structural boundary seam.
    BoundarySeam,
    /// Scan confidence is below acceptable threshold.
    LowConfidence,
}

/// Severity of an anomaly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AnomalySeverity {
    Low,
    Moderate,
    High,
    Critical,
}

impl fmt::Display for AnomalySeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Low => write!(f, "LOW"),
            Self::Moderate => write!(f, "MODERATE"),
            Self::High => write!(f, "HIGH"),
            Self::Critical => write!(f, "CRITICAL"),
        }
    }
}

/// The anomaly detector.
pub struct AnomalyDetector {
    config: CoordinateConfig,
    anomalies: BTreeMap<String, Anomaly>,
    next_id: u64,
}

impl Default for AnomalyDetector {
    fn default() -> Self {
        Self::new(CoordinateConfig::default())
    }
}

impl AnomalyDetector {
    pub fn new(config: CoordinateConfig) -> Self {
        Self {
            config,
            anomalies: BTreeMap::new(),
            next_id: 1,
        }
    }

    /// Analyse a scan result and record any anomalies found.
    pub fn analyse_scan(&mut self, scan: &ScanResult) -> Result<Vec<Anomaly>> {
        let mut found = Vec::new();

        // Low confidence.
        if scan.confidence < 0.5 {
            let a = self.create_anomaly(
                scan.coordinate,
                AnomalyKind::LowConfidence,
                AnomalySeverity::Moderate,
                format!("scan confidence {:.2} below threshold 0.5", scan.confidence),
                vec![],
            )?;
            found.push(a.clone());
        }

        // Inconclusive scan status indicates incomplete data.
        if matches!(scan.status, ScanStatus::Inconclusive) {
            let a = self.create_anomaly(
                scan.coordinate,
                AnomalyKind::IncompleteScanData,
                AnomalySeverity::High,
                "scan result inconclusive; structural data incomplete".into(),
                vec![],
            )?;
            found.push(a.clone());
        }

        // Scan-reported anomaly flags.
        for flag in &scan.anomaly_flags {
            let kind = match flag.as_str() {
                "structural_irregularity" => AnomalyKind::UnusualStructuralSignature,
                "boundary_position" => AnomalyKind::BoundarySeam,
                _ => AnomalyKind::UnusualStructuralSignature,
            };
            let severity = if flag == "boundary_position" {
                AnomalySeverity::Low
            } else {
                AnomalySeverity::Moderate
            };
            let a = self.create_anomaly(
                scan.coordinate,
                kind,
                severity,
                format!("scan anomaly flag: {flag}"),
                vec![],
            )?;
            found.push(a.clone());
        }

        // True Infinity Rift interference: deterministic signature based on
        // coordinate hash, representing rift interference without assuming origin.
        let h = coordinate_hash(scan.coordinate);
        if h % 1000 == 777 {
            let a = self.create_anomaly(
                scan.coordinate,
                AnomalyKind::TrueInfinityRiftInterference,
                AnomalySeverity::Critical,
                "True Infinity Rift interference detected at coordinate".into(),
                vec![scan.coordinate],
            )?;
            found.push(a.clone());
        }

        Ok(found)
    }

    /// Detect anomalies from a registered universe entry (e.g. missing
    /// environmental data on an explored universe).
    pub fn analyse_entry(&mut self, entry: &UniverseEntry) -> Result<Vec<Anomaly>> {
        let mut found = Vec::new();
        if entry.classification == crate::models::Classification::Explored
            && entry.environmental_data.is_none()
        {
            let a = self.create_anomaly(
                entry.coordinate,
                AnomalyKind::IncompleteScanData,
                AnomalySeverity::Moderate,
                "explored universe lacks environmental data".into(),
                vec![],
            )?;
            found.push(a);
        }
        Ok(found)
    }

    /// All recorded anomalies, sorted by severity then id.
    pub fn anomalies(&self) -> Vec<&Anomaly> {
        let mut list: Vec<&Anomaly> = self.anomalies.values().collect();
        list.sort_by(|a, b| b.severity.cmp(&a.severity).then(a.id.cmp(&b.id)));
        list
    }

    /// Anomalies for a specific coordinate.
    pub fn anomalies_for_coordinate(&self, coordinate: &Coordinate) -> Vec<&Anomaly> {
        self.anomalies.values()
            .filter(|a| &a.coordinate == coordinate)
            .collect()
    }

    /// Count of anomalies by kind.
    pub fn count_by_kind(&self) -> BTreeMap<AnomalyKind, u64> {
        let mut m = BTreeMap::new();
        for a in self.anomalies.values() {
            *m.entry(a.kind).or_insert(0) += 1;
        }
        m
    }

    pub fn config(&self) -> &CoordinateConfig {
        &self.config
    }

    fn create_anomaly(
        &mut self,
        coordinate: Coordinate,
        kind: AnomalyKind,
        severity: AnomalySeverity,
        description: String,
        related: Vec<Coordinate>,
    ) -> Result<Anomaly> {
        let id = format!("A{:06}", self.next_id);
        self.next_id += 1;
        let anomaly = Anomaly {
            id: id.clone(),
            coordinate,
            kind,
            severity,
            description,
            detected_at: now_seconds(),
            related_coordinates: related,
        };
        self.anomalies.insert(id, anomaly.clone());
        Ok(anomaly)
    }
}

fn coordinate_hash(coordinate: Coordinate) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for byte in coordinate.to_string().bytes() {
        h ^= byte as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

use std::fmt;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coordinates::*;
    use crate::models::ScanStatus;

    #[test]
    fn low_confidence_anomaly() {
        let mut detector = AnomalyDetector::default();
        let c = Coordinate::parse("S01-D01-I001-P000", &CoordinateConfig::default()).unwrap();
        let scan = ScanResult {
            coordinate: c,
            confidence: 0.3,
            status: ScanStatus::Complete,
            temporal_signature: Default::default(),
            scanned_at: 0,
            anomaly_flags: vec![],
        };
        let found = detector.analyse_scan(&scan).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, AnomalyKind::LowConfidence);
    }

    #[test]
    fn inconclusive_is_incomplete_data() {
        let mut detector = AnomalyDetector::default();
        let c = Coordinate::parse("S01-D01-I001-P000", &CoordinateConfig::default()).unwrap();
        let scan = ScanResult {
            coordinate: c,
            confidence: 0.9,
            status: ScanStatus::Inconclusive,
            temporal_signature: Default::default(),
            scanned_at: 0,
            anomaly_flags: vec![],
        };
        let found = detector.analyse_scan(&scan).unwrap();
        assert!(found.iter().any(|a| a.kind == AnomalyKind::IncompleteScanData));
    }

    #[test]
    fn boundary_seam_flag() {
        let mut detector = AnomalyDetector::default();
        let c = Coordinate::parse("S01-D01-I001-P000", &CoordinateConfig::default()).unwrap();
        let scan = ScanResult {
            coordinate: c,
            confidence: 0.9,
            status: ScanStatus::Complete,
            temporal_signature: Default::default(),
            scanned_at: 0,
            anomaly_flags: vec!["boundary_position".into()],
        };
        let found = detector.analyse_scan(&scan).unwrap();
        assert!(found.iter().any(|a| a.kind == AnomalyKind::BoundarySeam));
    }

    #[test]
    fn rift_interference_is_critical() {
        let mut detector = AnomalyDetector::default();
        let mut found_rift = false;
        for stratum in 1..10u32 {
            for divergence in 1..10u32 {
                for instance in 1..100u32 {
                    for position in 0..180u16 {
                        let c = Coordinate {
                            stratum: Stratum(stratum),
                            divergence: Divergence(divergence),
                            instance: Instance(instance),
                            position: Position(position),
                        };
                        if coordinate_hash(c) % 1000 == 777 {
                            let scan = ScanResult {
                                coordinate: c,
                                confidence: 0.9,
                                status: ScanStatus::Complete,
                                temporal_signature: Default::default(),
                                scanned_at: 0,
                                anomaly_flags: vec![],
                            };
                            let found = detector.analyse_scan(&scan).unwrap();
                            assert!(found.iter().any(|a| a.kind == AnomalyKind::TrueInfinityRiftInterference));
                            assert_eq!(found.iter().find(|a| a.kind == AnomalyKind::TrueInfinityRiftInterference).unwrap().severity, AnomalySeverity::Critical);
                            found_rift = true;
                            break;
                        }
                    }
                    if found_rift { break; }
                }
                if found_rift { break; }
            }
            if found_rift { break; }
        }
        assert!(found_rift, "should find a coordinate producing rift interference");
    }

    #[test]
    fn explore_entry_missing_env_data() {
        use crate::models::{Classification, ExplorationStatus, TemporalSignature};
        let mut detector = AnomalyDetector::default();
        let c = Coordinate::parse("S01-D01-I001-P000", &CoordinateConfig::default()).unwrap();
        let entry = UniverseEntry {
            coordinate: c,
            unique_id: "U000001".into(),
            classification: Classification::Explored,
            structural_integrity: Default::default(),
            exploration_status: ExplorationStatus::Catalogued,
            temporal_signature: TemporalSignature::Detected,
            discovery_scan: None,
            environmental_data: None,
            discovered_at: 0,
            last_updated: 0,
            tags: vec![],
        };
        let found = detector.analyse_entry(&entry).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, AnomalyKind::IncompleteScanData);
    }
}
