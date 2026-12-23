# Pruebas de rust-pocket-ledger-api

Ejecuta cargo test --locked. Las pruebas HTTP usan el Router real y SQLite temporal; transport.rs comprueba salud, OpenAPI, CORS y rechazos de JSON con ServiceExt::oneshot.

## [api.rs](api.rs)

- exact_cents_month_filter_and_budget
- validates_money_dates_and_categories
- edit_delete_and_empty_month
- expenses_survive_reopening_database

## [transport.rs](transport.rs)

- health_openapi_and_cors
- json_rejection_and_body_limits

Los tests unitarios internos también viven en los módulos de src. Las pruebas usan bases desechables y no deben apuntar a data/app.db de una sesión personal.

[Guía de pruebas](../docs/TESTING.md) · [Evidencia registrada](../docs/VALIDATION.md)
