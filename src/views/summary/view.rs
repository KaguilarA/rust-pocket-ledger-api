use crate::models::summary::model::Summary;
use serde_json::{Value, json};
pub fn monthly(s: Summary) -> Value {
    let by_category: Vec<Value> = s
        .by_category
        .into_iter()
        .map(|c| json!({"category":c.category,"cents":c.cents}))
        .collect();
    json!({"month":s.month,"currency":"USD","totalCents":s.total_cents,"budgetCents":s.budget_cents,"remainingCents":s.remaining_cents,"byCategory":by_category})
}
