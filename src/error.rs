//! Central error type for Omniscan.

use std::fmt;

/// All errors produced by the Omniscan system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OmniscanError {
    /// A coordinate string was malformed or out of range.
    InvalidCoordinate(String),
    /// A universe with the given identifier is not registered.
    UniverseNotFound(String),
    /// A universe with the given identifier is already registered.
    UniverseAlreadyRegistered(String),
    /// An I/O or persistence failure occurred.
    Persistence(String),
    /// An anomaly was detected during scanning or mapping.
    Anomaly(String),
    /// Requested data is unavailable (e.g. no environmental data on file).
    Unavailable(String),
    /// The operation is not supported in the current state.
    InvalidState(String),
}

impl fmt::Display for OmniscanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCoordinate(msg) => write!(f, "invalid coordinate: {msg}"),
            Self::UniverseNotFound(id) => write!(f, "universe not found: {id}"),
            Self::UniverseAlreadyRegistered(id) => write!(f, "universe already registered: {id}"),
            Self::Persistence(msg) => write!(f, "persistence error: {msg}"),
            Self::Anomaly(msg) => write!(f, "anomaly detected: {msg}"),
            Self::Unavailable(msg) => write!(f, "data unavailable: {msg}"),
            Self::InvalidState(msg) => write!(f, "invalid state: {msg}"),
        }
    }
}

impl std::error::Error for OmniscanError {}
