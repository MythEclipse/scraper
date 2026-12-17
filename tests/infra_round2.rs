//! Runtime smoke tests for the scraper's panic-isolated compute helper used
//! by the gzip fallback path in proxy fetching.

use app::core::scraping::compute;

#[tokio::test]
async fn compute_returns_values() -> Result<(), Box<dyn std::error::Error>> {
    let result = compute(|| Ok(7 + 7));
    assert_eq!(result?, 14);
    Ok(())
}

#[tokio::test]
async fn compute_contains_panics() -> Result<(), Box<dyn std::error::Error>> {
    let panicked = compute(|| -> Result<u64, String> {
        let v = [1u64];
        Ok(v[std::hint::black_box(5)])
    });
    assert!(panicked.is_err(), "compute must contain panics");
    Ok(())
}

#[tokio::test]
async fn compute_recovers_after_panic() -> Result<(), Box<dyn std::error::Error>> {
    assert!(
        compute(|| -> Result<u32, String> {
            let v = [1u32];
            Ok(v[std::hint::black_box(7)])
        })
        .is_err()
    );
    assert_eq!(compute(|| Ok(1u32 + 2))?, 3);
    Ok(())
}
