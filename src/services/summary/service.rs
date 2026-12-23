use crate::{
    errors::api_error::ApiError,
    models::{
        category::model::Category,
        summary::model::{CategoryTotal, Summary},
    },
    repositories::summary::repository,
    services::expense::validation::validate_month,
};
use sqlx::SqlitePool;
pub async fn monthly(pool: &SqlitePool, month: &str) -> Result<Summary, ApiError> {
    validate_month(month)?;
    let totals = repository::summary(pool, month).await?;
    let total_cents = totals.categories.iter().map(|(_, cents)| cents).sum();
    let by_category = Category::ALL
        .into_iter()
        .map(|category| {
            let cents = totals
                .categories
                .iter()
                .find(|(name, _)| name == category.as_str())
                .map(|(_, amount)| *amount)
                .unwrap_or(0);
            CategoryTotal { category, cents }
        })
        .collect();
    Ok(Summary {
        month: month.to_owned(),
        budget_cents: totals.budget_cents,
        total_cents,
        remaining_cents: totals.budget_cents - total_cents,
        by_category,
    })
}
