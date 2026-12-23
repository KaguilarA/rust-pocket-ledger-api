use crate::{
    errors::api_error::ApiError,
    interfaces::expense::{input::ExpenseInput, query::ExpenseQuery},
    models::expense::model::Expense,
    repositories::expense::repository,
};
use sqlx::SqlitePool;
pub async fn list(pool: &SqlitePool, query: ExpenseQuery) -> Result<(Vec<Expense>, i64), ApiError> {
    repository::list(pool, &query.validate()?).await
}
pub async fn find(pool: &SqlitePool, id: &str) -> Result<Expense, ApiError> {
    repository::find(pool, id).await
}
pub async fn create(pool: &SqlitePool, input: ExpenseInput) -> Result<Expense, ApiError> {
    repository::create(pool, input.validate()?).await
}
pub async fn replace(
    pool: &SqlitePool,
    id: &str,
    input: ExpenseInput,
) -> Result<Expense, ApiError> {
    repository::replace(pool, id, input.validate()?).await
}
pub async fn delete(pool: &SqlitePool, id: &str) -> Result<(), ApiError> {
    repository::delete(pool, id).await
}
