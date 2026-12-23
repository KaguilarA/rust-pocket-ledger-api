use crate::controllers::summary::controller;
use axum::{Router, routing::get};
use sqlx::SqlitePool;
pub fn router() -> Router<SqlitePool> {
    Router::new().route("/summary", get(controller::monthly))
}
