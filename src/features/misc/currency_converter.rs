//! Miscellaneous data endpoints.
use crate::core::app_error::AppError;
use crate::core::validation::validate;
use laravel::http::{Json, Query, StatusCode};
use serde::Serialize;
use serde_json::Value;
use tracing::instrument;
use utoipa::IntoParams;
/// Query params for currency converter.
#[derive(Debug, IntoParams, Serialize)]
#[laravel::query]
pub struct CurrencyParams {
    pub amount: Option<f64>,
    pub from: Option<String>,
    pub to: Option<String>,
}

crate::impl_validated_request!(CurrencyParams { from: (1, 8) });

/// GET /misc/currency-converter?amount=100&from=USD&to=IDR
#[utoipa::path(
    get,
    path = "/misc/currency-converter",
    tag = "misc",
    operation_id = "currency_converter",
    params(CurrencyParams),
    responses(
        (status = 200, description = "Currency conversion result", body = Value),
        (status = 502, description = "Upstream error"),
    )
)]
#[instrument(skip_all, fields(params = ?params))]
pub async fn currency_converter_handler(
    Query(params): Query<CurrencyParams>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let params = validate(params)?;
    let amount = params.amount.unwrap_or(1.0);
    let from = params.from.unwrap_or_else(|| "USD".to_string());
    let to = params.to.unwrap_or_else(|| "IDR".to_string());

    let result = super::repository::fetch_currency_converter(amount, &from, &to).await?;
    Ok((StatusCode::OK, Json(result)))
}
