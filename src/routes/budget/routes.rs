use crate::controllers::budget::controller;
use axum::{Router, routing::put};
use sqlx::SqlitePool;
pub fn router() -> Router<SqlitePool> {
    Router::new().route("/budgets/{month}", put(controller::save))
}
