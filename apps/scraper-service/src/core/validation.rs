//! Request validation at the edge.
//!
//! Each request struct carries its own `zod-rs` schema (`#[derive(ZodSchema)]`
//! plus `#[zod(..)]` field constraints). The derive generates an *inherent*
//! `validate_and_parse`, so [`impl_validated_request!`] bridges it to the
//! [`ValidatedRequest`] trait and [`validate`] gives every endpoint one call.
//!
//! The macro call sits next to the struct it validates, in the feature's own
//! `mod.rs`, so adding an endpoint never edits a shared list.

use serde::Serialize;
use serde_json::Value;

use crate::core::app_error::AppError;

/// A request struct that can check itself against its own schema.
pub trait ValidatedRequest: Serialize + Sized {
    fn check(value: &Value) -> Result<Self, zod_rs::__private::ValidationResult>;
}

/// Bridge `#[derive(ZodSchema)]` into [`ValidatedRequest`].
///
/// Call it in the feature's `mod.rs`, beside the struct:
///
/// ```ignore
/// crate::impl_validated_request!(SearchParams, StalkParams);
/// ```
#[macro_export]
macro_rules! impl_validated_request {
    ($($request:ty),* $(,)?) => {
        $(
            impl $crate::core::validation::ValidatedRequest for $request {
                fn check(
                    value: &serde_json::Value,
                ) -> Result<Self, ::zod_rs::__private::ValidationResult> {
                    Self::validate_and_parse(value)
                }
            }
        )*
    };
}

pub use impl_validated_request;

/// Check a deserialized request against its schema, mapping failures to 400.
///
/// The struct is already typed by `serde`; the schema re-checks the *values*
/// (lengths, formats, ranges) that `serde` cannot express.
pub fn validate<T: ValidatedRequest>(request: T) -> Result<T, AppError> {
    let value = serde_json::to_value(&request)
        .map_err(|error| AppError::Internal(format!("request re-encode failed: {error}")))?;
    T::check(&value).map_err(|issues| {
        tracing::warn!(%issues, "request validation failed");
        AppError::BadRequest(format!("Invalid request:{issues}"))
    })
}
