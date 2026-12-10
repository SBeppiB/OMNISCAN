//! Structural Mapper.
//!
//! Represents layers (strata) and rings (divergences), maps discovered universes,
//! tracks relationships between coordinates, and supports incomplete structural
//! information. The architecture is prepared for future visualisation.

use crate::coordinates::{Coordinate, CoordinateConfig, Divergence, Instance, Position, Stratum};
use crate::models::UniverseEntry;
use crate::{OmniscanError, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// A known layer (stratum) in the structure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StratumInfo {
    pub stratum: Stratum,
    pub divergences: BTreeSet<Divergence>,
    pub universe_count: u64,
}

/// A known ring (divergence) within a stratum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DivergenceInfo {
    pub stratum: Stratum,
    pub divergence: Divergence,
    pub instances: BTreeSet<Instance>,
    pub positions_occupied: BTreeSet<Position>,
}

/// Relationship between two coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinateRelationship {
    SamePositionDifferentInstance,
    SameInstanceAdjacentPosition,
    SameRingDifferentInstance,
    SameStratumDifferentRing,
    DifferentStratum,
    Unknown,
}

/// The structural map.
#[derive(Debug, Clone, Default)]
pub struct StructuralMap {
    pub config: CoordinateConfig,
    /// stratum -> divergence -> instance -> set of positions
    pub strata: BTreeMap<Stratum, BTreeMap<Divergence, BTreeMap<Instance, BTreeSet<Position>>>>,
    /// coordinate string -> universe entry (optional, for full data)
    pub entries: HashMap<String, UniverseEntry>,
}

/// The structural mapper.
pub struct StructuralMapper {
    map: StructuralMap,
}

impl StructuralMapper {
    pub fn new(config: CoordinateConfig) -> Self {
        Self {
            map: StructuralMap { config, ..Default::default() },
        }
    }

    pub fn with_map(map: StructuralMap) -> Self {
        Self { map }
    }

    /// Record a discovered universe at a coordinate. Supports incomplete
    /// structural information (missing intermediate layers are created).
    pub fn map_universe(&mut self, coordinate: &Coordinate, entry: Option<UniverseEntry>) -> Result<()> {
        let ckey = coordinate.to_string();
        let stratum_entry = self.map.strata.entry(coordinate.stratum).or_default();
        let divergence_entry = stratum_entry.entry(coordinate.divergence).or_default();
        let instance_entry = divergence_entry.entry(coordinate.instance).or_default();
        instance_entry.insert(coordinate.position);

        if let Some(entry) = entry {
            self.map.entries.insert(ckey, entry);
        }
        Ok(())
    }

    /// Get all known strata.
    pub fn strata(&self) -> Vec<StratumInfo> {
        self.map.strata.iter().map(|(s, divergences)| {
            let count = divergences.values()
                .flat_map(|instances| instances.values())
                .flat_map(|positions| positions.iter())
                .count() as u64;
            StratumInfo {
                stratum: *s,
                divergences: divergences.keys().copied().collect(),
                universe_count: count,
            }
        }).collect()
    }

    /// Get all known divergences within a stratum.
    pub fn divergences_in_stratum(&self, stratum: Stratum) -> Option<Vec<DivergenceInfo>> {
        self.map.strata.get(&stratum).map(|divergences| {
            divergences.iter().map(|(d, instances)| {
                let positions: BTreeSet<Position> = instances.values().flatten().copied().collect();
                DivergenceInfo {
                    stratum,
                    divergence: *d,
                    instances: instances.keys().copied().collect(),
                    positions_occupied: positions,
                }
            }).collect()
        })
    }

    /// Get the positions occupied for a specific instance.
    pub fn positions_for_instance(&self, stratum: Stratum, divergence: Divergence, instance: Instance) -> Option<BTreeSet<Position>> {
        self.map.strata.get(&stratum)
            .and_then(|d| d.get(&divergence))
            .and_then(|i| i.get(&instance))
            .cloned()
    }

    /// Determine the relationship between two coordinates.
    pub fn relationship(&self, a: &Coordinate, b: &Coordinate) -> CoordinateRelationship {
        if a.stratum != b.stratum {
            return CoordinateRelationship::DifferentStratum;
        }
        if a.divergence != b.divergence {
            return CoordinateRelationship::SameStratumDifferentRing;
        }
        if a.instance != b.instance {
            return CoordinateRelationship::SameRingDifferentInstance;
        }
        let dist = a.position.circular_distance(b.position, &self.map.config);
        if dist == 0 {
            CoordinateRelationship::SamePositionDifferentInstance
        } else if dist == 1 {
            CoordinateRelationship::SameInstanceAdjacentPosition
        } else {
            CoordinateRelationship::SameInstanceAdjacentPosition
        }
    }

    /// Check whether structural information is complete for a coordinate.
    /// Complete means the position is recorded as occupied.
    pub fn is_position_known(&self, coordinate: &Coordinate) -> bool {
        self.map.strata.get(&coordinate.stratum)
            .and_then(|d| d.get(&coordinate.divergence))
            .and_then(|i| i.get(&coordinate.instance))
            .map(|positions| positions.contains(&coordinate.position))
            .unwrap_or(false)
    }

    /// Return coordinates that are known but lack a universe entry (incomplete info).
    pub fn incomplete_coordinates(&self) -> Vec<Coordinate> {
        let mut out = Vec::new();
        for (stratum, divergences) in &self.map.strata {
            for (divergence, instances) in divergences {
                for (instance, positions) in instances {
                    for position in positions {
                        let coord = Coordinate {
                            stratum: *stratum,
                            divergence: *divergence,
                            instance: *instance,
                            position: *position,
                        };
                        if self.map.entries.get(&coord.to_string()).is_none() {
                            out.push(coord);
                        }
                    }
                }
            }
        }
        out
    }

    /// Coordinates adjacent (distance 1) to a given position within the same instance.
    pub fn adjacent_positions(&self, coordinate: &Coordinate) -> Result<Vec<Coordinate>> {
        if !self.is_position_known(coordinate) {
            return Err(OmniscanError::InvalidCoordinate(format!(
                "coordinate {} is not mapped", coordinate
            )));
        }
        let n = self.map.config.position_count;
        let p = coordinate.position.0 as i32;
        let prev = Position::new(((p - 1).rem_euclid(n as i32)) as u16, &self.map.config)?;
        let next = Position::new(((p + 1).rem_euclid(n as i32)) as u16, &self.map.config)?;
        let mut result = Vec::new();
        for pos in [prev, next] {
            let adj = Coordinate {
                stratum: coordinate.stratum,
                divergence: coordinate.divergence,
                instance: coordinate.instance,
                position: pos,
            };
            if self.is_position_known(&adj) {
                result.push(adj);
            }
        }
        Ok(result)
    }

    pub fn config(&self) -> &CoordinateConfig {
        &self.map.config
    }

    pub fn entry_count(&self) -> usize {
        self.map.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coordinates::*;

    #[test]
    fn map_universe_records_position() {
        let mut mapper = StructuralMapper::new(CoordinateConfig::default());
        let c = Coordinate::parse("S01-D04-I143-P078", &CoordinateConfig::default()).unwrap();
        mapper.map_universe(&c, None).unwrap();
        assert!(mapper.is_position_known(&c));
    }

    #[test]
    fn strata_listing() {
        let mut mapper = StructuralMapper::new(CoordinateConfig::default());
        let c1 = Coordinate::parse("S01-D01-I001-P000", &CoordinateConfig::default()).unwrap();
        let c2 = Coordinate::parse("S02-D01-I001-P000", &CoordinateConfig::default()).unwrap();
        mapper.map_universe(&c1, None).unwrap();
        mapper.map_universe(&c2, None).unwrap();
        assert_eq!(mapper.strata().len(), 2);
    }

    #[test]
    fn relationship_same_stratum_diff_ring() {
        let mapper = StructuralMapper::new(CoordinateConfig::default());
        let a = Coordinate::parse("S01-D01-I001-P000", &CoordinateConfig::default()).unwrap();
        let b = Coordinate::parse("S01-D02-I001-P000", &CoordinateConfig::default()).unwrap();
        assert_eq!(mapper.relationship(&a, &b), CoordinateRelationship::SameStratumDifferentRing);
    }

    #[test]
    fn relationship_adjacent_position() {
        let mapper = StructuralMapper::new(CoordinateConfig::default());
        let a = Coordinate::parse("S01-D01-I001-P000", &CoordinateConfig::default()).unwrap();
        let b = Coordinate::parse("S01-D01-I001-P001", &CoordinateConfig::default()).unwrap();
        assert_eq!(mapper.relationship(&a, &b), CoordinateRelationship::SameInstanceAdjacentPosition);
    }

    #[test]
    fn incomplete_coordinates_detected() {
        let mut mapper = StructuralMapper::new(CoordinateConfig::default());
        let c = Coordinate::parse("S01-D01-I001-P000", &CoordinateConfig::default()).unwrap();
        mapper.map_universe(&c, None).unwrap();
        assert_eq!(mapper.incomplete_coordinates().len(), 1);
    }

    #[test]
    fn adjacent_positions_wrap() {
        let mut mapper = StructuralMapper::new(CoordinateConfig::default());
        let c = Coordinate::parse("S01-D01-I001-P000", &CoordinateConfig::default()).unwrap();
        let b = Coordinate::parse("S01-D01-I001-P179", &CoordinateConfig::default()).unwrap();
        mapper.map_universe(&c, None).unwrap();
        mapper.map_universe(&b, None).unwrap();
        let adj = mapper.adjacent_positions(&c).unwrap();
        assert!(adj.iter().any(|x| *x == b));
    }
}
