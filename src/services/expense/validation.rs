use crate::{
    errors::api_error::ApiError,
    interfaces::expense::{input::ExpenseInput, query::ExpenseQuery},
};
use chrono::{Datelike, NaiveDate};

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
