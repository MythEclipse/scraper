//! Request schemas: the constraints `serde` cannot express.
//!
//! `validate` is the single entry point handlers use, so these cases pin the
//! contract: a required value must be non-empty, an optional value may be
//! absent, and a violation becomes a 400 (`AppError::BadRequest`).

use scraper_service::core::validation::validate;
use scraper_service::features::image::BratParams;
use scraper_service::features::stalk::StalkParams;
use scraper_service::features::tools::{DomainParams, IpParams};

#[test]
fn required_value_must_not_be_empty() -> Result<(), Box<dyn std::error::Error>> {
    let error = validate(DomainParams {
        domain: Some(String::new()),
    })
    .err()
    .ok_or("empty domain must be rejected")?;

    assert!(
        error.to_string().contains("Invalid request"),
        "unexpected error: {error}"
    );
    Ok(())
}

#[test]
fn required_value_is_accepted() -> Result<(), Box<dyn std::error::Error>> {
    let params = validate(DomainParams {
        domain: Some("example.com".to_string()),
    })?;
    assert_eq!(params.domain.as_deref(), Some("example.com"));
    Ok(())
}

#[test]
fn missing_optional_value_is_allowed() -> Result<(), Box<dyn std::error::Error>> {
    let params = validate(StalkParams {
        username: None,
        user_id: None,
        userid: None,
        zone_id: None,
        zoneid: None,
    })?;
    assert!(params.username.is_none());
    Ok(())
}

#[test]
fn overlong_value_is_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let error = validate(IpParams {
        ip: Some("1".repeat(64)),
    })
    .err()
    .ok_or("64-char IP must be rejected")?;

    assert!(error.to_string().contains("Invalid request"));
    Ok(())
}

#[test]
fn text_length_ceiling_is_enforced() -> Result<(), Box<dyn std::error::Error>> {
    let error = validate(BratParams {
        text: Some("x".repeat(501)),
    })
    .err()
    .ok_or("501-char brat text must be rejected")?;

    assert!(error.to_string().contains("Invalid request"));
    Ok(())
}
