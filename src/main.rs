use omniscan::coordinates::{Coordinate, CoordinateConfig};
use omniscan::database::{ExplorationDatabase, generate_report};
use omniscan::registry::RegistryConfig;
use omniscan::scanner::OmniScanner;
use omniscan::{OmniscanError, Result};

fn main() -> Result<()> {
    let config = CoordinateConfig::default();
    let registry_config = RegistryConfig {
        data_dir: std::path::PathBuf::from("data"),
        config,
    };
    let mut db = ExplorationDatabase::load(omniscan::registry::UniverseRegistry::load(
        registry_config,
    )?);
    let scanner = OmniScanner::with_defaults();

    // Example coordinates to scan.
    let targets = [
        "S01-D04-I143-P078",
        "S01-D01-I001-P000",
        "S02-D07-I333-P179",
    ];

    println!("OMNISCAN :: Omniversal Scanning and Navigational System\n");

    for target in targets {
        let coordinate = Coordinate::parse(target, &config)
            .map_err(|e| OmniscanError::InvalidCoordinate(format!("{target}: {e}")))?;
        let scan = scanner.scan(coordinate)?;
        db.register_from_scan(coordinate, scan)?;
        println!("{}", generate_report(&db, &coordinate)?);
        println!();
    }

    // Persist between sessions.
    db.save()?;

    let (detected, classified, explored) = db.counts();
    println!(
        "Registry summary: {} detected, {} classified, {} explored (total {})",
        detected,
        classified,
        explored,
        db.len()
    );

    Ok(())
}
