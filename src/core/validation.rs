//! Request validation at the edge.
//!
//! Request structs declare their constraints with the `laravel` validation
//! attributes; [`ValidatedRequest`] runs them and maps failures to the legacy
//! 400 envelope (`AppError::BadRequest`).

use serde::Serialize;
use serde_json::Value;

use crate::core::app_error::AppError;

/// A request struct that can check itself against its declared constraints.
pub trait ValidatedRequest: Serialize + Sized {
    fn check(value: &Value) -> Result<Self, String>;
}

/// Derive `ValidatedRequest` from a request struct that carries
/// `#[validate(..)]` field attributes.
///
/// Call it in the feature's `mod.rs`, beside the struct:
///
/// ```ignore
/// crate::impl_validated_request!(SearchParams, StalkParams);
/// ```
#[macro_export]
macro_rules! impl_validated_request {
    ($(
        $request:ty { $($field:ident : ($min:literal, $max:literal)),* $(,)? }
    ),* $(,)?) => {
        $(
            impl $crate::core::validation::ValidatedRequest for $request {
                fn check(
                    value: &serde_json::Value,
                ) -> Result<Self, String> {
                    $crate::core::validation::run_rules(
                        value,
                        &[$( (stringify!($field), $min, $max) ),*],
                    )
                }
            }
        )*
    };
}

pub use impl_validated_request;

/// Require a present optional query parameter, mapping its absence to 400.
pub fn require(value: Option<&String>, name: &str) -> Result<String, AppError> {
    value
        .cloned()
        .ok_or_else(|| AppError::BadRequest(format!("Missing '{name}' parameter")))
}

/// Check a deserialized request against its declared constraints, mapping
/// failures to the legacy 400 error.
pub fn validate<T: ValidatedRequest>(request: T) -> Result<T, AppError> {
    let value = serde_json::to_value(&request)
        .map_err(|error| AppError::Internal(format!("request re-encode failed: {error}")))?;
    T::check(&value).map_err(|issues| {
        tracing::warn!(%issues, "request validation failed");
        AppError::BadRequest(format!("Invalid request:{issues}"))
    })
}

/// Validate a JSON object's string fields against per-field length limits.
///
/// Each request struct passes its own rule table (field, min, max) so the
/// constraints stay next to the struct that declares them.
pub fn run_rules<T>(value: &Value, rules: &[(&str, usize, usize)]) -> Result<T, String>
where
    T: Serialize + serde::de::DeserializeOwned,
{
    if let Value::Object(map) = value {
        for (field, min_len, max_len) in rules {
            if let Some(Value::String(text)) = map.get(*field) {
                let length = text.chars().count();
                if length < *min_len {
                    return Err(format!(" {field}: must be at least {min_len} characters"));
                }
                if length > *max_len {
                    return Err(format!(" {field}: must be at most {max_len} characters"));
                }
            }
        }
    }
    serde_json::from_value(value.clone()).map_err(|error| format!(" {error}"))
}
