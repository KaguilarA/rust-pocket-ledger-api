use crate::{
    errors::api_error::ApiError, interfaces::summary::query::MonthQuery,
    middlewares::query::ApiQuery, services::summary::service, views::summary::view,
};
use axum::{Json, extract::State};
use serde_json::Value;
use sqlx::SqlitePool;
pub async fn monthly(
    State(pool): State<SqlitePool>,
    ApiQuery(query): ApiQuery<MonthQuery>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(view::monthly(
        service::monthly(&pool, &query.month).await?,
    )))
}
