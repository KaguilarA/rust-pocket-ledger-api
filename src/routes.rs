use crate::{
    domain::{
        BudgetInput, Expense, ExpenseInput, ExpenseQuery, MonthQuery, validate_cents,
        validate_month,
    },
    error::{ApiError, ApiJson, ApiQuery},
    repository,
};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, put},
};
use serde_json::{Value, json};
use sqlx::SqlitePool;

pub fn router() -> Router<SqlitePool> {
    Router::new()
        .route("/expenses", get(list).post(create))
        .route("/expenses/{id}", get(find).put(replace).delete(delete))
        .route("/summary", get(summary))
        .route("/budgets/{month}", put(budget))
}
async fn list(
    State(pool): State<SqlitePool>,
    ApiQuery(query): ApiQuery<ExpenseQuery>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(repository::list(&pool, &query.validate()?).await?))
}
async fn find(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Result<Json<Expense>, ApiError> {
    Ok(Json(repository::find(&pool, &id).await?))
}
async fn create(
    State(pool): State<SqlitePool>,
    ApiJson(input): ApiJson<ExpenseInput>,
) -> Result<(StatusCode, Json<Expense>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(repository::create(&pool, input.validate()?).await?),
    ))
}
async fn replace(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
    ApiJson(input): ApiJson<ExpenseInput>,
) -> Result<Json<Expense>, ApiError> {
    Ok(Json(
        repository::replace(&pool, &id, input.validate()?).await?,
    ))
}
async fn delete(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    repository::delete(&pool, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}
async fn summary(
    State(pool): State<SqlitePool>,
    ApiQuery(query): ApiQuery<MonthQuery>,
) -> Result<Json<Value>, ApiError> {
    validate_month(&query.month)?;
    Ok(Json(repository::summary(&pool, &query.month).await?))
}
async fn budget(
    State(pool): State<SqlitePool>,
    Path(month): Path<String>,
    ApiJson(input): ApiJson<BudgetInput>,
) -> Result<Json<Value>, ApiError> {
    validate_month(&month)?;
    validate_cents(input.budget_cents)?;
    repository::budget(&pool, &month, input.budget_cents).await?;
    Ok(Json(
        json!({"month":month,"budgetCents":input.budget_cents}),
    ))
}
