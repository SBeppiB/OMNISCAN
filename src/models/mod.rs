//! Core data models for Omniscan.
//!
//! Distinguishes between *detected*, *classified*, and *explored* universes:
//! - **Detected**: a signature was observed; little is known.
//! - **Classification**: the universe has been assigned a class (e.g. Alternate Universe).
//! - **Explored**: environmental, temporal, and historical data are on file.

use crate::coordinates::Coordinate;
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

/// Classification tier of a known universe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Classification {
    /// A signature was detected but nothing else is known.
    #[default]
    Detected,
    /// The universe has been classified into a known category.
    Classified,
    /// The universe has been explored; environmental data exists.
    Explored,
}

impl fmt::Display for Classification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Detected => write!(f, "DETECTED"),
            Self::Classified => write!(f, "CLASSIFIED"),
            Self::Explored => write!(f, "EXPLORED"),
        }
    }
}

/// Structural integrity of a universe (unknown by default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StructuralIntegrity {
    #[default]
    Unknown,
    Stable,
    Unstable,
    Collapsing,
}

impl fmt::Display for StructuralIntegrity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown => write!(f, "UNKNOWN"),
            Self::Stable => write!(f, "STABLE"),
            Self::Unstable => write!(f, "UNSTABLE"),
            Self::Collapsing => write!(f, "COLLAPSING"),
        }
    }
}

/// Exploration status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExplorationStatus {
    #[default]
    Unexplored,
    Surveyed,
    Mapped,
    Catalogued,
}

impl fmt::Display for ExplorationStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unexplored => write!(f, "UNEXPLORED"),
            Self::Surveyed => write!(f, "SURVEYED"),
            Self::Mapped => write!(f, "MAPPED"),
            Self::Catalogued => write!(f, "CATALOGUED"),
        }
    }
}

/// Temporal signature presence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TemporalSignature {
    #[default]
    Undetected,
    Detected,
}

impl fmt::Display for TemporalSignature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Undetected => write!(f, "UNDETECTED"),
            Self::Detected => write!(f, "DETECTED"),
        }
    }
}

/// Result of a single structural scan of a coordinate.
#[derive(Debug, Clone)]
pub struct ScanResult {
    pub coordinate: Coordinate,
    pub confidence: f64,
    pub status: ScanStatus,
    pub temporal_signature: TemporalSignature,
    pub scanned_at: u64,
    pub anomaly_flags: Vec<String>,
}

impl ScanResult {
    pub fn new(coordinate: Coordinate, confidence: f64) -> Self {
        Self {
            coordinate,
            confidence,
            status: ScanStatus::Complete,
            temporal_signature: TemporalSignature::Detected,
            scanned_at: now_seconds(),
            anomaly_flags: Vec::new(),
        }
    }

    pub fn is_confident(&self, threshold: f64) -> bool {
        self.confidence >= threshold
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanStatus {
    Pending,
    Complete,
    Failed,
    Inconclusive,
}

/// A registered universe in the Omniscan registry.
#[derive(Debug, Clone)]
pub struct UniverseEntry {
    pub coordinate: Coordinate,
    pub unique_id: String,
    pub classification: Classification,
    pub structural_integrity: StructuralIntegrity,
    pub exploration_status: ExplorationStatus,
    pub temporal_signature: TemporalSignature,
    pub discovery_scan: Option<ScanResult>,
    pub environmental_data: Option<EnvironmentalData>,
    pub discovered_at: u64,
    pub last_updated: u64,
    pub tags: Vec<String>,
}

impl UniverseEntry {
    pub fn new(coordinate: Coordinate, unique_id: String, scan: Option<ScanResult>) -> Self {
        let now = now_seconds();
        Self {
            coordinate,
            unique_id,
            classification: Classification::Detected,
            structural_integrity: StructuralIntegrity::default(),
            exploration_status: ExplorationStatus::default(),
            temporal_signature: scan
                .as_ref()
                .map(|s| s.temporal_signature)
                .unwrap_or_default(),
            discovery_scan: scan,
            environmental_data: None,
            discovered_at: now,
            last_updated: now,
            tags: Vec::new(),
        }
    }

    pub fn coordinate_key(&self) -> String {
        self.coordinate.to_string()
    }
}

/// Environmental information, only present when a universe has been explored.
#[derive(Debug, Clone)]
pub struct EnvironmentalData {
    pub atmosphere: Option<String>,
    pub temperature_kelvin: Option<f64>,
    pub gravity_standard: Option<f64>,
    pub biosphere: Option<String>,
    pub notes: Option<String>,
}

/// A scan report formatted for output.
#[derive(Debug, Clone)]
pub struct ScanReport {
    pub coordinate: Coordinate,
    pub classification: Classification,
    pub structural_integrity: StructuralIntegrity,
    pub temporal_signature: TemporalSignature,
    pub environmental_data: bool,
    pub exploration_status: ExplorationStatus,
    pub coordinate_acquisition: bool,
    pub structural_scan: bool,
    pub anomaly_detection: bool,
    pub recommendation: String,
}

pub fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn now_seconds_is_nonzero_after_epoch() {
        assert!(now_seconds() > 0);
    }
}
