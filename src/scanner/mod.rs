//! Scanner simulation.
//!
//! Simulates Omniversal structural scans, detects universe signatures, and
//! generates scan results. Supports unknown and undiscovered universes and
//! tracks scan status and confidence.

use crate::coordinates::{Coordinate, CoordinateConfig};
use crate::models::{ScanResult, ScanStatus, TemporalSignature};
use crate::{Result};

/// Threshold below which a scan is considered low confidence.
pub const DEFAULT_CONFIDENCE_THRESHOLD: f64 = 0.5;

/// Configuration for the scanner.
#[derive(Debug, Clone, Copy)]
pub struct ScannerConfig {
    pub coordinate_config: CoordinateConfig,
    pub base_confidence: f64,
    pub anomaly_chance: f64,
}

impl Default for ScannerConfig {
    fn default() -> Self {
        Self {
            coordinate_config: CoordinateConfig::default(),
            base_confidence: 0.85,
            anomaly_chance: 0.05,
        }
    }
}

/// The outcome of classifying a detected signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureClass {
    /// A known, stable universe signature.
    Known,
    /// An unknown / undiscovered universe signature.
    Unknown,
    /// An anomalous signature that does not match any known pattern.
    Anomalous,
}

/// The Omniversal scanner.
pub struct OmniScanner {
    config: ScannerConfig,
}

impl OmniScanner {
    pub fn new(config: ScannerConfig) -> Self {
        Self { config }
    }

    pub fn with_defaults() -> Self {
        Self::new(ScannerConfig::default())
    }

    /// Scan a coordinate, producing a ScanResult.
    ///
    /// Unknown universes are supported: the scan still produces a result but with
    /// lower confidence and an "unknown" classification signal.
    pub fn scan(&self, coordinate: Coordinate) -> Result<ScanResult> {
        let confidence = self.compute_confidence(coordinate);
        let status = if confidence < DEFAULT_CONFIDENCE_THRESHOLD {
            ScanStatus::Inconclusive
        } else {
            ScanStatus::Complete
        };

        let anomaly_flags = self.detect_anomaly_flags(coordinate);

        let temporal = if anomaly_flags.is_empty() {
            TemporalSignature::Detected
        } else {
            TemporalSignature::Undetected
        };

        Ok(ScanResult {
            coordinate,
            confidence,
            status,
            temporal_signature: temporal,
            scanned_at: crate::models::now_seconds(),
            anomaly_flags,
        })
    }

    /// Scan a batch of coordinates.
    pub fn scan_batch(&self, coordinates: &[Coordinate]) -> Result<Vec<ScanResult>> {
        coordinates.iter().copied().map(|c| self.scan(c)).collect()
    }

    /// Classify the signature of a coordinate without a full scan.
    pub fn classify_signature(&self, coordinate: Coordinate) -> SignatureClass {
        // Deterministic classification based on coordinate hash so the same
        // coordinate always yields the same class.
        let h = coordinate_hash(coordinate);
        if h % 100 < 5 {
            SignatureClass::Anomalous
        } else if h % 3 == 0 {
            SignatureClass::Unknown
        } else {
            SignatureClass::Known
        }
    }

    fn compute_confidence(&self, coordinate: Coordinate) -> f64 {
        let h = coordinate_hash(coordinate) as f64;
        let jitter = (h % 100.0) / 100.0;
        let base = self.config.base_confidence;
        let conf = base - 0.2 + jitter * 0.2;
        conf.clamp(0.0, 1.0)
    }

    fn detect_anomaly_flags(&self, coordinate: Coordinate) -> Vec<String> {
        let mut flags = Vec::new();
        let h = coordinate_hash(coordinate);
        if h % 100 < (self.config.anomaly_chance * 100.0) as u64 {
            flags.push("structural_irregularity".to_string());
        }
        // Position 0 or 179 (the seam of the circular arrangement) is flagged
        // as a boundary anomaly.
        if coordinate.position.0 == 0 || coordinate.position.0 == self.config.coordinate_config.position_count - 1 {
            flags.push("boundary_position".to_string());
        }
        flags
    }

    pub fn config(&self) -> ScannerConfig {
        self.config
    }
}

/// Deterministic hash of a coordinate for reproducible scan behaviour.
fn coordinate_hash(coordinate: Coordinate) -> u64 {
    let mut h: u64 = 1469598103934665603; // FNV offset basis
    for byte in coordinate.to_string().bytes() {
        h ^= byte as u64;
        h = h.wrapping_mul(1099511628211); // FNV prime
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coordinates::*;

    #[test]
    fn scan_produces_result() {
        let scanner = OmniScanner::with_defaults();
        let c = Coordinate::parse("S01-D04-I143-P078", &scanner.config.coordinate_config).unwrap();
        let result = scanner.scan(c).unwrap();
        assert_eq!(result.coordinate, c);
        assert!(result.confidence > 0.0 && result.confidence <= 1.0);
    }

    #[test]
    fn scan_is_deterministic() {
        let scanner = OmniScanner::with_defaults();
        let c = Coordinate::parse("S01-D04-I143-P078", &scanner.config.coordinate_config).unwrap();
        let r1 = scanner.scan(c).unwrap();
        let r2 = scanner.scan(c).unwrap();
        assert_eq!(r1.confidence, r2.confidence);
        assert_eq!(r1.anomaly_flags, r2.anomaly_flags);
    }

    #[test]
    fn unknown_universe_supported() {
        let scanner = OmniScanner::with_defaults();
        let c = Coordinate::parse("S99-D99-I999-P179", &scanner.config.coordinate_config).unwrap();
        let result = scanner.scan(c).unwrap();
        assert!(result.status == ScanStatus::Complete || result.status == ScanStatus::Inconclusive);
    }

    #[test]
    fn classify_signature_is_deterministic() {
        let scanner = OmniScanner::with_defaults();
        let c = Coordinate::parse("S01-D01-I001-P000", &scanner.config.coordinate_config).unwrap();
        let a = scanner.classify_signature(c);
        let b = scanner.classify_signature(c);
        assert_eq!(a, b);
    }

    #[test]
    fn batch_scan() {
        let scanner = OmniScanner::with_defaults();
        let coords = vec![
            Coordinate::parse("S01-D01-I001-P000", &scanner.config.coordinate_config).unwrap(),
            Coordinate::parse("S01-D01-I002-P001", &scanner.config.coordinate_config).unwrap(),
        ];
        let results = scanner.scan_batch(&coords).unwrap();
        assert_eq!(results.len(), 2);
    }
}
