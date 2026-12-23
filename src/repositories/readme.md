# Persistencia SQLite

Ejecuta sentencias SQL parametrizadas y devuelve modelos/proyecciones.

## Módulos de rust-pocket-ledger-api

- [budget/](budget/readme.md)
- [expense/](expense/readme.md)
- [mod.rs](mod.rs)
- [summary/](summary/readme.md)

## Regla de dependencia

No devolver respuestas Axum ni interpolar entradas del cliente en SQL. Preservar la atomicidad de operaciones sensibles a concurrencia.

[Mapa de código](../readme.md) · [Arquitectura](../../docs/ARCHITECTURE.md)
