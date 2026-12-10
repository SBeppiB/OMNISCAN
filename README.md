# OMNISCAN

Omniscan is a Rust-based Omniversal scanning and navigational software system. It
simulates the detection, identification, classification and cataloguing of
universes within the Great Omniverse.

## Core distinction

Detecting a universe does **not** mean possessing information about its
environment, inhabitants or history. A detection is a signature observation;
classification and exploration are separate, later stages.

## Architecture

```
src/
  coordinates/  - Omniversal coordinate system (Stratum/Divergence/Instance/Position)
  models/       - Core data models (universe entries, scan results, classifications)
  error/        - Central error type
  registry/     - Universe registration, unique IDs, persistence
  scanner/      - Scan simulation, confidence, status
  mapper/       - Structural mapping (layers, rings, relationships)
  anomalies/    - Anomaly detection (incl. True Infinity Rift interference)
  database/     - Exploration database (descriptions, env data, status)
```

## Coordinate system

Coordinates use the form `S{D}-{R}-I{U}-P{P}`:

- `S` — Stratum (Layer)
- `D` — Divergence (Ring)
- `I` — Instance (Alternate Universe)
- `P` — Position (0..=179, around a circular 180-position arrangement)

Example: `S01-D04-I143-P078`

Positional distance is the shorter arc around the circle, so `P000` and `P179`
are distance `1` apart. Structural constants (position count, max stratum,
divergence, instance) are configurable via `CoordinateConfig`. Invalid
coordinates produce errors; ambiguities are not silently resolved.

## Persistence

The registry persists to `data/registry.txt` in a human-readable custom text
format. Data survives between sessions via `UniverseRegistry::load` / `save`.

## Example scan output

```
OMNISCAN :: SCAN REPORT

Universe: S01-D04-I143-P078

Classification: DETECTED
Structural Integrity: UNKNOWN
Temporal Signature: DETECTED
Environmental Data: UNAVAILABLE
Exploration Status: UNEXPLORED

Coordinate Acquisition: SUCCESS
Structural Scan: COMPLETE
Anomaly Detection: COMPLETE

Further investigation recommended.
```

## Building and testing

This project uses only the Rust standard library (no external crates).

```sh
cargo check     # type-check
cargo test      # run unit and integration tests
cargo build     # build
cargo run       # run the example scan driver
```

Note: linking a binary requires a working MSVC toolchain with the Windows SDK
libs (e.g. `msvcrt.lib`). If those are not installed, `cargo check` and
`cargo test` still work, but `cargo build`/`cargo run` will fail at the link
stage with `cannot open file 'msvcrt.lib'`.

## Development stages (completed)

1. Rust project established (Cargo, modular layout)
2. Coordinate system implemented
3. Universe data structures implemented
4. Registry with persistence implemented
5. Scanner simulation implemented
6. Structural mapping implemented
7. Anomaly detection implemented
8. Comprehensive unit tests added
9. README documentation

## License

Unspecified.
