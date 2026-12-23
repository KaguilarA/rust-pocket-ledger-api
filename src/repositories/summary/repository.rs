use crate::{errors::api_error::ApiError, models::summary::model::MonthlyTotals};
use sqlx::SqlitePool;

pub async fn summary(pool: &SqlitePool, month: &str) -> Result<MonthlyTotals, ApiError> {
    let mut tx = pool.begin().await?;
    let budget_cents: i64 = sqlx::query_scalar("SELECT budget_cents FROM budgets WHERE month=?")
        .bind(month)
        .fetch_optional(&mut *tx)
        .await?
        .unwrap_or(90_000);
    let totals: Vec<(String, i64)> = sqlx::query_as(
        "SELECT category, SUM(cents) FROM expenses WHERE substr(date,1,7)=? GROUP BY category",
    )
    .bind(month)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(MonthlyTotals {
        budget_cents,
        categories: totals,
    })
}
