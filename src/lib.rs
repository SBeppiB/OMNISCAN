//! Omniscan - Omniversal scanning and navigational software system.
//!
//! Simulates the detection, identification, classification and cataloguing of
//! universes within the Great Omniverse.
//!
//! # Module layout
//! - `coordinates` - Omniversal coordinate system (Stratum/Divergence/Instance/Position).
//! - `models` - Core data models (universe entries, scan results, classifications).
//! - `error` - Central error type.
//! - `registry` - Universe registration and persistence.
//! - `scanner` - Scan simulation.
//! - `mapper` - Structural mapping.
//! - `anomalies` - Anomaly detection.
//! - `database` - Exploration database.

pub mod coordinates;
pub mod error;
pub mod models;
pub mod registry;
pub mod scanner;
pub mod mapper;
pub mod anomalies;
pub mod database;

pub use error::OmniscanError;
pub use models::*;
pub use coordinates::*;

/// Result type alias used throughout Omniscan.
pub type Result<T> = std::result::Result<T, OmniscanError>;
