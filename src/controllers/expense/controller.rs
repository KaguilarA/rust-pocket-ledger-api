use crate::{
    errors::api_error::ApiError,
    interfaces::expense::{input::ExpenseInput, query::ExpenseQuery},
    middlewares::{json::ApiJson, query::ApiQuery},
    services::expense::service,
    views::expense::view::{self, ExpenseView},
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde_json::Value;
use sqlx::SqlitePool;
pub async fn list(
    State(pool): State<SqlitePool>,
    ApiQuery(query): ApiQuery<ExpenseQuery>,
) -> Result<Json<Value>, ApiError> {
    let (limit, offset) = (query.limit.unwrap_or(20), query.offset);
    let (expenses, total) = service::list(&pool, query).await?;
    Ok(Json(view::page(expenses, total, limit, offset)))
}
pub async fn find(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Result<Json<ExpenseView>, ApiError> {
    Ok(Json(service::find(&pool, &id).await?.into()))
}
pub async fn create(
    State(pool): State<SqlitePool>,
    ApiJson(input): ApiJson<ExpenseInput>,
) -> Result<(StatusCode, Json<ExpenseView>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(service::create(&pool, input).await?.into()),
    ))
}
pub async fn replace(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
    ApiJson(input): ApiJson<ExpenseInput>,
) -> Result<Json<ExpenseView>, ApiError> {
    Ok(Json(service::replace(&pool, &id, input).await?.into()))
}
pub async fn delete(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    service::delete(&pool, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}
