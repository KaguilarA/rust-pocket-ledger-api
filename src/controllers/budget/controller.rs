use crate::{
    errors::api_error::ApiError, interfaces::budget::input::BudgetInput,
    middlewares::json::ApiJson, services::budget::service, views::budget::view,
};
use axum::{
    Json,
    extract::{Path, State},
};
use serde_json::Value;
use sqlx::SqlitePool;
pub async fn save(
    State(pool): State<SqlitePool>,
    Path(month): Path<String>,
    ApiJson(input): ApiJson<BudgetInput>,
) -> Result<Json<Value>, ApiError> {
    service::save(&pool, &month, input.budget_cents).await?;
    Ok(Json(view::saved(&month, input.budget_cents)))
}
