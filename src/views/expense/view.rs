use crate::models::expense::model::Expense;
use serde::Serialize;
use serde_json::{Value, json};
#[derive(Serialize)]
pub struct ExpenseView {
    pub id: String,
    pub title: String,
    pub cents: i64,
    pub category: String,
    pub date: String,
}
impl From<Expense> for ExpenseView {
    fn from(e: Expense) -> Self {
        Self {
            id: e.id,
            title: e.title,
            cents: e.cents,
            category: e.category,
            date: e.date,
        }
    }
}
pub fn page(expenses: Vec<Expense>, total: i64, limit: i64, offset: i64) -> Value {
    let expenses: Vec<ExpenseView> = expenses.into_iter().map(Into::into).collect();
    json!({"expenses":expenses,"total":total,"limit":limit,"offset":offset})
}
