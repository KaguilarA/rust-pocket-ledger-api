use crate::models::category::model::Category;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpenseInput {
    pub title: String,
    pub cents: i64,
    pub category: Category,
    pub date: String,
}
