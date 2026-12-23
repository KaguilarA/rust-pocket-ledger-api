use crate::{
    errors::api_error::ApiError,
    repositories::budget::repository,
    services::expense::validation::{validate_cents, validate_month},
};
use sqlx::SqlitePool;
pub async fn save(pool: &SqlitePool, month: &str, cents: i64) -> Result<(), ApiError> {
    validate_month(month)?;
    validate_cents(cents)?;
    repository::budget(pool, month, cents).await
}
