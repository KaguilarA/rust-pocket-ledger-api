use serde_json::{Value, json};
pub fn saved(month: &str, budget_cents: i64) -> Value {
    json!({"month":month,"budgetCents":budget_cents})
}
