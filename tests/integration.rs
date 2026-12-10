//! Integration tests covering scanning and registration end-to-end.

use omniscan::coordinates::{Coordinate, CoordinateConfig};
use omniscan::database::ExplorationDatabase;
use omniscan::registry::{RegistryConfig, UniverseRegistry};
use omniscan::scanner::OmniScanner;
use omniscan::models::EnvironmentalData;

fn temp_config(name: &str) -> RegistryConfig {
    use std::path::PathBuf;
    let dir = PathBuf::from(format!("target/tmp_integ_{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    RegistryConfig {
        data_dir: dir,
        config: CoordinateConfig::default(),
    }
}

#[test]
fn scan_register_and_classify_flow() {
    let config = CoordinateConfig::default();
    let mut db = ExplorationDatabase::load(UniverseRegistry::load(temp_config("flow")).unwrap());
    let scanner = OmniScanner::with_defaults();

    let c = Coordinate::parse("S01-D04-I143-P078", &config).unwrap();
    let scan = scanner.scan(c).unwrap();
    let entry = db.register_from_scan(c, scan).unwrap();
    assert_eq!(entry.unique_id, "U000001");

    db.classify(&entry.unique_id, omniscan::models::Classification::Classified).unwrap();
    db.set_environmental_data(&entry.unique_id, EnvironmentalData {
        atmosphere: Some("nitrogen-oxygen".into()),
        temperature_kelvin: Some(288.0),
        gravity_standard: Some(1.0),
        biosphere: Some("terrestrial".into()),
        notes: None,
    }).unwrap();

    let e = db.get_by_id(&entry.unique_id).unwrap();
    assert_eq!(e.classification, omniscan::models::Classification::Explored);
    assert!(e.environmental_data.is_some());
    assert!(db.get_by_coordinate(&c).is_some());

    let report = omniscan::database::generate_report(&db, &c).unwrap();
    assert!(report.contains("S01-D04-I143-P078"));
    assert!(report.contains("No further investigation required."));
}

#[test]
fn detected_universe_remains_unexplored() {
    let config = CoordinateConfig::default();
    let mut db = ExplorationDatabase::load(UniverseRegistry::load(temp_config("unexplored")).unwrap());
    let scanner = OmniScanner::with_defaults();

    let c = Coordinate::parse("S09-D03-I007-P050", &config).unwrap();
    let _scan = scanner.scan(c).unwrap();
    let entry = db.register_detected(c).unwrap();

    let summary = db.classification_summary();
    assert_eq!(summary.detected.len(), 1);
    assert_eq!(summary.explored.len(), 0);

    let e = db.get_by_id(&entry.unique_id).unwrap();
    assert_eq!(e.exploration_status, omniscan::models::ExplorationStatus::Unexplored);
}
