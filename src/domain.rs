use crate::error::ApiError;
use chrono::{Datelike, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub enum Category {
    Comida,
    Transporte,
    Hogar,
    Ocio,
    Otros,
}
impl Category {
    pub const ALL: [Self; 5] = [
        Self::Comida,
        Self::Transporte,
        Self::Hogar,
        Self::Ocio,
        Self::Otros,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Comida => "Comida",
            Self::Transporte => "Transporte",
            Self::Hogar => "Hogar",
            Self::Ocio => "Ocio",
            Self::Otros => "Otros",
        }
    }
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Expense {
    pub id: String,
    pub title: String,
    pub cents: i64,
    pub category: String,
    pub date: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpenseInput {
    pub title: String,
    pub cents: i64,
    pub category: Category,
    pub date: String,
}
impl ExpenseInput {
    pub fn validate(mut self) -> Result<Self, ApiError> {
        self.title = self.title.trim().to_owned();
        if self.title.is_empty() || self.title.chars().count() > 80 {
            return Err(ApiError::validation("title must contain 1–80 characters"));
        }
        validate_cents(self.cents)?;
        validate_date(&self.date)?;
        Ok(self)
    }
}

pub fn validate_cents(cents: i64) -> Result<(), ApiError> {
    if !(1..=99_999_999).contains(&cents) {
        return Err(ApiError::validation(
            "cents must be an integer between 1 and 99999999",
        ));
    }
    Ok(())
}
pub fn validate_date(raw: &str) -> Result<NaiveDate, ApiError> {
    let date = NaiveDate::parse_from_str(raw, "%Y-%m-%d")
        .map_err(|_| ApiError::validation("date must be a real YYYY-MM-DD date"))?;
    if date.format("%Y-%m-%d").to_string() != raw || !(2000..=2100).contains(&date.year()) {
        return Err(ApiError::validation(
            "date must use YYYY-MM-DD between 2000 and 2100",
        ));
    }
    Ok(date)
}
pub fn validate_month(raw: &str) -> Result<(), ApiError> {
    if raw.len() != 7 {
        return Err(ApiError::validation("month must use YYYY-MM"));
    }
    validate_date(&format!("{raw}-01"))?;
    Ok(())
}
pub fn current_month() -> String {
    Utc::now().format("%Y-%m").to_string()
}

#[derive(Deserialize)]
pub struct MonthQuery {
    #[serde(default = "current_month")]
    pub month: String,
}
#[derive(Deserialize)]
pub struct ExpenseQuery {
    #[serde(default = "current_month")]
    pub month: String,
    pub category: Option<Category>,
    pub limit: Option<i64>,
    #[serde(default)]
    pub offset: i64,
}
impl ExpenseQuery {
    pub fn validate(self) -> Result<Self, ApiError> {
        validate_month(&self.month)?;
        if !(1..=100).contains(&self.limit.unwrap_or(20)) || !(0..=100_000).contains(&self.offset) {
            return Err(ApiError::validation(
                "limit must be 1–100 and offset 0–100000",
            ));
        }
        Ok(self)
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BudgetInput {
    pub budget_cents: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_calendar_validation() {
        assert!(validate_date("2028-02-29").is_ok());
        for date in ["2026-02-29", "2026-04-31", "2026-1-01", "1999-01-01"] {
            assert!(validate_date(date).is_err(), "{date}");
        }
        assert!(validate_month("2026-13").is_err());
    }
    #[test]
    fn money_has_explicit_bounds() {
        assert!(validate_cents(29).is_ok());
        for amount in [0, -1, 100_000_000] {
            assert!(validate_cents(amount).is_err());
        }
    }
}
