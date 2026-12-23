use crate::{config::calendar::current_month, models::category::model::Category};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct ExpenseQuery {
    #[serde(default = "current_month")]
    pub month: String,
    pub category: Option<Category>,
    pub limit: Option<i64>,
    #[serde(default)]
    pub offset: i64,
}
