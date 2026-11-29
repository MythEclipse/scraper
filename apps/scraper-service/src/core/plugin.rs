//! Static, self-registering HTTP endpoint plugins.
//!
//! Each endpoint implementation is owned by one source file. The file submits
//! the same declaration to Axum routing and OpenAPI, avoiding parallel lists.
use axum::Router;
use utoipa::OpenApi;

pub struct EndpointPlugin {
    pub method: &'static str,
    pub path: &'static str,
    pub register: fn(Router) -> Router,
    pub document: fn() -> utoipa::openapi::OpenApi,
}

inventory::collect!(EndpointPlugin);

pub fn router() -> Router {
    inventory::iter::<EndpointPlugin>
        .into_iter()
        .fold(Router::new(), |router, plugin| (plugin.register)(router))
}

pub fn register_endpoint<H, T>(router: Router, path: &'static str, handler: H) -> Router
where
    H: axum::handler::Handler<T, ()> + Clone + Send + Sync + 'static,
    T: 'static,
{
    router.route(path, axum::routing::get(handler))
}

#[macro_export]
macro_rules! endpoint_plugin {
    ($path:literal, $handler:path, $route:path) => {
        const _: () = {
            fn __register_endpoint_plugin(router: axum::Router) -> axum::Router {
                ($route)(router)
            }
            fn document() -> utoipa::openapi::OpenApi {
                #[derive(utoipa::OpenApi)]
                #[openapi(paths($handler))]
                struct EndpointDoc;
                <EndpointDoc as utoipa::OpenApi>::openapi()
            }
            inventory::submit! {
                $crate::core::plugin::EndpointPlugin {
                    method: "GET",
                    path: $path,
                    register: __register_endpoint_plugin,
                    document,
                }
            }
        };
    };
}

pub use endpoint_plugin;

pub fn openapi() -> utoipa::openapi::OpenApi {
    #[derive(utoipa::OpenApi)]
    #[openapi(info(title = "Scraper API", version = "1.0.0"))]
    struct EmptyDocument;

    inventory::iter::<EndpointPlugin>.into_iter().fold(
        EmptyDocument::openapi(),
        |mut document, plugin| {
            document.merge((plugin.document)());
            document
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_routes_have_unique_method_and_path_pairs() {
        let document = openapi();
        let mut routes = std::collections::HashSet::new();
        for (path, item) in &document.paths.paths {
            for (method, operation) in [
                ("GET", &item.get),
                ("POST", &item.post),
                ("PUT", &item.put),
                ("PATCH", &item.patch),
                ("DELETE", &item.delete),
            ] {
                if operation.is_some() {
                    assert!(routes.insert((method, path)), "duplicate {method} {path}");
                }
            }
        }
        assert_eq!(
            routes.len(),
            document
                .paths
                .paths
                .values()
                .map(|item| {
                    [&item.get, &item.post, &item.put, &item.patch, &item.delete]
                        .into_iter()
                        .filter(|operation| operation.is_some())
                        .count()
                })
                .sum::<usize>()
        );
    }

    /// Every registered plugin must document itself, and every documented path
    /// must come from a registered plugin.
    ///
    /// Registration and documentation are two halves of one declaration, so a
    /// mismatch means an endpoint was mounted without docs (invisible in the
    /// dashboard catalog) or documented without being mounted (a phantom route).
    #[test]
    fn every_registered_endpoint_is_documented_and_vice_versa() {
        let document = openapi();
        let mut documented: std::collections::HashSet<(&str, &str)> =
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
                    documented.insert((method, path.as_str()));
                }
            }
        }

        let registered: std::collections::HashSet<(&str, &str)> = inventory::iter::<EndpointPlugin>
            .into_iter()
            .map(|plugin| (plugin.method, plugin.path))
            .collect();

        let mut undocumented: Vec<_> = registered.difference(&documented).collect();
        undocumented.sort();
        assert!(
            undocumented.is_empty(),
            "registered but not documented: {undocumented:?}"
        );

        let mut unmounted: Vec<_> = documented.difference(&registered).collect();
        unmounted.sort();
        assert!(
            unmounted.is_empty(),
            "documented but not registered: {unmounted:?}"
        );
    }
}
