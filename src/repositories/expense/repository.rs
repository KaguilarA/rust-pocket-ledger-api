use crate::{
    errors::api_error::ApiError,
    interfaces::expense::{input::ExpenseInput, query::ExpenseQuery},
    models::{category::model::Category, expense::model::Expense},
};
use sqlx::SqlitePool;
use uuid::Uuid;

pub async fn list(
    pool: &SqlitePool,
    query: &ExpenseQuery,
) -> Result<(Vec<Expense>, i64), ApiError> {
    let category = query.category.map(Category::as_str);
    let mut tx = pool.begin().await?;
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM expenses WHERE substr(date,1,7)=?1 AND (?2 IS NULL OR category=?2)",
    )
    .bind(&query.month)
    .bind(category)
    .fetch_one(&mut *tx)
    .await?;
    let expenses: Vec<Expense> = sqlx::query_as("SELECT * FROM expenses WHERE substr(date,1,7)=?1 AND (?2 IS NULL OR category=?2) ORDER BY date DESC, id LIMIT ?3 OFFSET ?4")
    .bind(&query.month)
    .bind(category)
    .bind(query.limit.unwrap_or(20))
    .bind(query.offset)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok((expenses, total))
}

pub async fn find(pool: &SqlitePool, id: &str) -> Result<Expense, ApiError> {
    Ok(sqlx::query_as("SELECT * FROM expenses WHERE id=?")
        .bind(id)
        .fetch_one(pool)
        .await?)
}

pub async fn create(pool: &SqlitePool, input: ExpenseInput) -> Result<Expense, ApiError> {
    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO expenses(id,title,cents,category,date) VALUES(?,?,?,?,?)")
        .bind(&id)
        .bind(input.title)
        .bind(input.cents)
        .bind(input.category.as_str())
        .bind(input.date)
        .execute(pool)
        .await?;
    find(pool, &id).await
}

pub async fn replace(
    pool: &SqlitePool,
    id: &str,
    input: ExpenseInput,
) -> Result<Expense, ApiError> {
    let result = sqlx::query("UPDATE expenses SET title=?,cents=?,category=?,date=? WHERE id=?")
        .bind(input.title)
        .bind(input.cents)
        .bind(input.category.as_str())
        .bind(input.date)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    find(pool, id).await
}

pub async fn delete(pool: &SqlitePool, id: &str) -> Result<(), ApiError> {
    if sqlx::query("DELETE FROM expenses WHERE id=?")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected()
        == 0
    {
        return Err(ApiError::not_found());
    }
    Ok(())
}
