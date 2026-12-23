use crate::models::category::model::Category;
pub struct MonthlyTotals {
    pub budget_cents: i64,
    pub categories: Vec<(String, i64)>,
}
pub struct CategoryTotal {
    pub category: Category,
    pub cents: i64,
}
pub struct Summary {
    pub month: String,
    pub budget_cents: i64,
    pub total_cents: i64,
    pub remaining_cents: i64,
    pub by_category: Vec<CategoryTotal>,
}
