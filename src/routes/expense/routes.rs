use crate::controllers::expense::controller;
use axum::{Router, routing::get};
use sqlx::SqlitePool;
pub fn router() -> Router<SqlitePool> {
    Router::new()
        .route("/expenses", get(controller::list).post(controller::create))
        .route(
            "/expenses/{id}",
            get(controller::find)
                .put(controller::replace)
                .delete(controller::delete),
        )
}
