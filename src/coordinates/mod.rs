//! Omniversal coordinate system.
//!
//! Coordinates are expressed as `S{D}-{R}-I{U}-P{P}`:
//! - **Stratum** (Layer): the omniversal layer a universe resides in.
//! - **Divergence** (Ring): the divergence ring within a stratum.
//! - **Instance** (Alternate Universe): the alternate universe index within a ring.
//! - **Position** (Positional index): index around a fixed 180-position arrangement.
//!
//! Positions are arranged on a circle of 180 slots (0..=179). Distance between two
//! positions is the shorter arc around that circle.
//!
//! Structural constants (position count, etc.) are configurable via [`CoordinateConfig`].
//! Ambiguities in the cosmological model are intentionally not silently resolved:
//! invalid coordinates produce errors rather than being coerced.

use crate::error::OmniscanError;
use std::fmt;

/// Structural constants for the coordinate system.
///
/// These values define the boundaries of the omniversal coordinate space.
/// They are kept configurable but must remain self-consistent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoordinateConfig {
    /// Number of positions around the circular arrangement.
    pub position_count: u16,
    /// Maximum stratum index (exclusive).
    pub max_stratum: u32,
    /// Maximum divergence index (exclusive).
    pub max_divergence: u32,
    /// Maximum instance index (exclusive).
    pub max_instance: u32,
}

impl Default for CoordinateConfig {
    fn default() -> Self {
        Self {
            position_count: 180,
            max_stratum: 10_000,
            max_divergence: 10_000,
            max_instance: 1_000_000,
        }
    }
}

/// A stratum (layer) within the omniverse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stratum(pub u32);

/// A divergence ring within a stratum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Divergence(pub u32);

/// An alternate universe instance within a divergence ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instance(pub u32);

/// A positional index around the circular 180-position arrangement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position(pub u16);

impl Position {
    /// Create a new Position, validating that it is within `[0, position_count)`.
    pub fn new(value: u16, config: &CoordinateConfig) -> Result<Self, OmniscanError> {
        if value >= config.position_count {
            return Err(OmniscanError::InvalidCoordinate(format!(
                "position {} is outside [0, {})",
                value, config.position_count
            )));
        }
        Ok(Self(value))
    }

    /// Circular distance to another position on the same arrangement.
    pub fn circular_distance(self, other: Self, config: &CoordinateConfig) -> u16 {
        let n = config.position_count as i32;
        let diff = (self.0 as i32 - other.0 as i32).rem_euclid(n);
        let half = n / 2;
        let dist = if diff > half { n - diff } else { diff };
        dist as u16
    }
}

/// A full omniversal coordinate: S{D}-{R}-I{U}-P{P}.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Coordinate {
    pub stratum: Stratum,
    pub divergence: Divergence,
    pub instance: Instance,
    pub position: Position,
}

impl Coordinate {
    /// Parse a coordinate from a string of the form `S01-D04-I143-P078`.
    pub fn parse(s: &str, config: &CoordinateConfig) -> Result<Self, OmniscanError> {
        let parts: Vec<&str> = s.split('-').collect();
        if parts.len() != 4 {
            return Err(OmniscanError::InvalidCoordinate(format!(
                "expected 4 dash-separated segments, got {} in `{}`",
                parts.len(), s
            )));
        }

        let stratum = parse_segment(parts[0], 'S', config.max_stratum, |v| Stratum(v))?;
        let divergence = parse_segment(parts[1], 'D', config.max_divergence, |v| Divergence(v))?;
        let instance = parse_segment(parts[2], 'I', config.max_instance, |v| Instance(v))?;
        let position = parse_position_segment(parts[3], config)?;

        Ok(Self {
            stratum,
            divergence,
            instance,
            position,
        })
    }

    /// Render the coordinate to its canonical string form `S01-D04-I143-P078`.
    pub fn to_string_fixed(&self) -> String {
        format!(
            "S{:02}-D{:02}-I{:03}-P{:03}",
            self.stratum.0, self.divergence.0, self.instance.0, self.position.0
        )
    }

    /// Circular positional distance to another coordinate.
    /// Returns None if the coordinates differ in stratum/divergence/instance
    /// (they are not on the same positional ring).
    pub fn positional_distance_to(&self, other: &Self, config: &CoordinateConfig) -> Option<u16> {
        if self.stratum != other.stratum
            || self.divergence != other.divergence
            || self.instance != other.instance
        {
            return None;
        }
        Some(self.position.circular_distance(other.position, config))
    }
}

fn parse_segment<T, F>(
    seg: &str,
    prefix: char,
    max: u32,
    wrap: F,
) -> Result<T, OmniscanError>
where
    F: Fn(u32) -> T,
{
    let seg = seg.strip_prefix(prefix).ok_or_else(|| {
        OmniscanError::InvalidCoordinate(format!("expected segment starting with '{prefix}', got `{seg}`"))
    })?;
    let value: u32 = seg
        .parse()
        .map_err(|_| OmniscanError::InvalidCoordinate(format!("invalid integer in segment `{seg}`")))?;
    if value == 0 || value >= max {
        return Err(OmniscanError::InvalidCoordinate(format!(
            "value {value} out of range [1, {}) for `{}`",
            prefix, seg
        )));
    }
    Ok(wrap(value))
}

fn parse_position_segment(seg: &str, config: &CoordinateConfig) -> Result<Position, OmniscanError> {
    let seg = seg.strip_prefix('P').ok_or_else(|| {
        OmniscanError::InvalidCoordinate(format!("expected segment starting with 'P', got `{seg}`"))
    })?;
    let value: u16 = seg
        .parse()
        .map_err(|_| OmniscanError::InvalidCoordinate(format!("invalid integer in segment `{seg}`")))?;
    Position::new(value, config)
}

impl fmt::Display for Coordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string_fixed())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid_coordinate() {
        let config = CoordinateConfig::default();
        let c = Coordinate::parse("S01-D04-I143-P078", &config).unwrap();
        assert_eq!(c.stratum, Stratum(1));
        assert_eq!(c.divergence, Divergence(4));
        assert_eq!(c.instance, Instance(143));
        assert_eq!(c.position, Position(78));
    }

    #[test]
    fn circular_distance_halfway() {
        let config = CoordinateConfig::default();
        let a = Position::new(0, &config).unwrap();
        let b = Position::new(90, &config).unwrap();
        assert_eq!(a.circular_distance(b, &config), 90);
    }

    #[test]
    fn circular_distance_wraps() {
        let config = CoordinateConfig::default();
        let a = Position::new(0, &config).unwrap();
        let b = Position::new(179, &config).unwrap();
        assert_eq!(a.circular_distance(b, &config), 1);
    }

    #[test]
    fn circular_distance_same() {
        let config = CoordinateConfig::default();
        let a = Position::new(42, &config).unwrap();
        assert_eq!(a.circular_distance(a, &config), 0);
    }

    #[test]
    fn positional_distance_different_ring_is_none() {
        let config = CoordinateConfig::default();
        let a = Coordinate::parse("S01-D04-I143-P078", &config).unwrap();
        let b = Coordinate::parse("S01-D04-I144-P078", &config).unwrap();
        assert!(a.positional_distance_to(&b, &config).is_none());
    }

    #[test]
    fn reject_zero_stratum() {
        let config = CoordinateConfig::default();
        assert!(Coordinate::parse("S00-D01-I001-P000", &config).is_err());
    }

    #[test]
    fn reject_position_out_of_range() {
        let config = CoordinateConfig::default();
        assert!(Coordinate::parse("S01-D01-I001-P180", &config).is_err());
    }

    #[test]
    fn display_matches_input() {
        let config = CoordinateConfig::default();
        let c = Coordinate::parse("S01-D04-I143-P078", &config).unwrap();
        assert_eq!(c.to_string(), "S01-D04-I143-P078");
    }
}
