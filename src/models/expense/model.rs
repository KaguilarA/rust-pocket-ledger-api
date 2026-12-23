#[derive(Debug, sqlx::FromRow)]
pub struct Expense {
    pub id: String,
    pub title: String,
    pub cents: i64,
    pub category: String,
    pub date: String,
}
