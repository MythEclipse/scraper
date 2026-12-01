//! The wire contract: DTOs must serialize to exactly the JSON the domain
//! entities produced before the mirror was introduced.
//!
//! The fixtures in `tests/fixtures/wire/` were recorded from the domain
//! entities themselves, so this test fails if a conversion drops, renames, or
//! reorders a field — the kind of drift that no compiler check can catch.

use std::fs;
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

mod support;

fn assert_wire_shape<T: Serialize>(name: &str, dto: T) -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/wire")
        .join(format!("{name}.json"));
    let golden = fs::read_to_string(&path)?;
    let expected: Value = serde_json::from_str(&golden)?;
    let actual = serde_json::to_value(&dto)?;

    assert_eq!(actual, expected, "wire contract drifted for {name}");
    Ok(())
}

#[test]
fn pagination_matches() -> Result<(), Box<dyn std::error::Error>> {
    assert_wire_shape("pagination", support::wire_fixtures::pagination())?;
    Ok(())
}

#[test]
fn anime_detail_matches() -> Result<(), Box<dyn std::error::Error>> {
    assert_wire_shape("anime_detail", support::wire_fixtures::anime_detail())?;
    Ok(())
}

#[test]
fn anime_full_matches() -> Result<(), Box<dyn std::error::Error>> {
    assert_wire_shape("anime_full", support::wire_fixtures::anime_full())?;
    Ok(())
}

#[test]
fn anime2_detail_matches() -> Result<(), Box<dyn std::error::Error>> {
    assert_wire_shape("anime2_detail", support::wire_fixtures::anime2_detail())?;
    Ok(())
}

#[test]
fn komik_detail_matches() -> Result<(), Box<dyn std::error::Error>> {
    assert_wire_shape("komik_detail", support::wire_fixtures::komik_detail())?;
    Ok(())
}

#[test]
fn alq_detail_matches() -> Result<(), Box<dyn std::error::Error>> {
    assert_wire_shape("alq_detail", support::wire_fixtures::alq_detail())?;
    Ok(())
}

#[test]
fn download_result_matches() -> Result<(), Box<dyn std::error::Error>> {
    assert_wire_shape("download_result", support::wire_fixtures::download_result())?;
    Ok(())
}
