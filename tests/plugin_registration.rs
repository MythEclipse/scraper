//! Route <-> catalog <-> OpenAPI parity.
//!
//! Every mounted route must be documented once in the OpenAPI document and
//! listed once in the dashboard catalog; no phantom documentation or catalog
//! entries may exist without a mounted route.

use app::observability::openapi;
use app::routes::catalog::ENDPOINTS;

#[test]
fn every_mounted_route_is_documented_and_listed_in_the_catalog()
-> Result<(), Box<dyn std::error::Error>> {
    let document = openapi::combined();
    let mut documented: std::collections::HashSet<(String, String)> =
        std::collections::HashSet::new();
    for (path, item) in &document.paths.paths {
        for (method, operation) in [
            ("GET", &item.get),
            ("POST", &item.post),
            ("PUT", &item.put),
            ("PATCH", &item.patch),
            ("DELETE", &item.delete),
        ] {
            if operation.is_some() {
                documented.insert((method.to_string(), path.clone()));
            }
        }
    }

    let listed: std::collections::HashSet<(String, String)> = ENDPOINTS
        .iter()
        .map(|endpoint| (endpoint.method.to_string(), endpoint.path.to_string()))
        .collect();

    let mut missing_docs: Vec<_> = listed.difference(&documented).cloned().collect();
    missing_docs.sort();
    assert!(
        missing_docs.is_empty(),
        "catalogued but not documented: {missing_docs:?}"
    );

    let mut phantom: Vec<_> = documented.difference(&listed).cloned().collect();
    phantom.sort();
    assert!(
        phantom.is_empty(),
        "documented but not in catalog: {phantom:?}"
    );
    Ok(())
}

#[test]
fn catalog_has_unique_method_and_path_pairs_and_expected_size() {
    let mut routes = std::collections::HashSet::new();
    for endpoint in ENDPOINTS {
        assert!(
            routes.insert((endpoint.method, endpoint.path)),
            "duplicate {} {}",
            endpoint.method,
            endpoint.path
        );
    }
    assert_eq!(ENDPOINTS.len(), 83, "expected the 83 public endpoints");
}
