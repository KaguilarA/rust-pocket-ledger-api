use crate::errors::api_error::ApiError;
use sqlx::SqlitePool;

pub async fn budget(pool: &SqlitePool, month: &str, cents: i64) -> Result<(), ApiError> {
    sqlx::query("INSERT INTO budgets(month,budget_cents) VALUES(?,?) ON CONFLICT(month) DO UPDATE SET budget_cents=excluded.budget_cents")
        .bind(month).bind(cents).execute(pool).await?;
    Ok(())
}
