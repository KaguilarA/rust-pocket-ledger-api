use crate::config::calendar::current_month;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct MonthQuery {
    #[serde(default = "current_month")]
    pub month: String,
}
