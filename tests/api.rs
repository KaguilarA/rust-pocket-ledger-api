use axum::{
    Router,
    body::Body,
    http::{HeaderValue, Request, StatusCode},
};
use http_body_util::BodyExt;
use pocket_ledger_api::{app, db};
use serde_json::{Value, json};
use tower::ServiceExt;

async fn setup() -> (Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path().join("test.db")).await.unwrap();
    db::migrate(&pool).await.unwrap();
    (
        app(pool, HeaderValue::from_static("http://localhost:8081")),
        dir,
    )
}
async fn request(
    app: &Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .header("content-type", "application/json")
                .body(Body::from(body.map(|v| v.to_string()).unwrap_or_default()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}
fn input(cents: i64, date: &str) -> Value {
    json!({"title":"Coffee","cents":cents,"category":"Comida","date":date})
}

#[tokio::test]
async fn exact_cents_month_filter_and_budget() {
    let (app, _dir) = setup().await;
    for cents in [29, 105] {
        assert_eq!(
            request(&app, "POST", "/expenses", Some(input(cents, "2026-12-01")))
                .await
                .0,
            StatusCode::CREATED
        );
    }
    request(&app, "POST", "/expenses", Some(input(999, "2027-01-01"))).await;
    request(
        &app,
        "PUT",
        "/budgets/2026-12",
        Some(json!({"budgetCents":100})),
    )
    .await;
    let (status, summary) = request(&app, "GET", "/summary?month=2026-12", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(summary["totalCents"], 134);
    assert_eq!(summary["remainingCents"], -34);
    assert_eq!(summary["byCategory"].as_array().unwrap().len(), 5);
    assert_eq!(
        request(&app, "GET", "/expenses?month=2026-12&limit=1", None)
            .await
            .1["total"],
        2
    );
    assert_eq!(
        request(&app, "GET", "/summary?month=2027-01", None).await.1["budgetCents"],
        90000
    );
}
#[tokio::test]
async fn validates_money_dates_and_categories() {
    let (app, _dir) = setup().await;
    for payload in [
        input(0, "2026-12-01"),
        input(20, "2026-02-30"),
        input(-1, "2026-12-01"),
        json!({"title":"x","cents":1.5,"category":"Comida","date":"2026-12-01"}),
        json!({"title":"x","cents":10,"category":"Unknown","date":"2026-12-01"}),
    ] {
        let (status, error) = request(&app, "POST", "/expenses", Some(payload)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(error["error"]["code"].is_string());
    }
    assert_eq!(
        request(&app, "GET", "/summary?month=bad", None).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
}
#[tokio::test]
async fn edit_delete_and_empty_month() {
    let (app, _dir) = setup().await;
    let (_, created) = request(&app, "POST", "/expenses", Some(input(100, "2026-12-01"))).await;
    let route = format!("/expenses/{}", created["id"].as_str().unwrap());
    assert_eq!(
        request(&app, "PUT", &route, Some(input(200, "2026-12-01")))
            .await
            .1["cents"],
        200
    );
    assert_eq!(
        request(&app, "DELETE", &route, None).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        request(&app, "GET", &route, None).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(&app, "GET", "/summary?month=2026-12", None).await.1["totalCents"],
        0
    );
}
#[tokio::test]
async fn expenses_survive_reopening_database() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("persist.db");
    let pool = db::open(&path).await.unwrap();
    db::migrate(&pool).await.unwrap();
    let router = app(
        pool.clone(),
        HeaderValue::from_static("http://localhost:8081"),
    );
    request(&router, "POST", "/expenses", Some(input(29, "2026-12-01"))).await;
    drop(router);
    pool.close().await;
    let pool = db::open(path).await.unwrap();
    db::migrate(&pool).await.unwrap();
    let router = app(pool, HeaderValue::from_static("http://localhost:8081"));
    assert_eq!(
        request(&router, "GET", "/summary?month=2026-12", None)
            .await
            .1["totalCents"],
        29
    );
}
