# Entradas y consultas: expense

Módulo de `rust-pocket-ledger-api` en `src/interfaces/expense`. Define DTOs Serde y consultas que reciben los handlers; algunos recursos incluyen un tipo de entrada ya validada.

## Archivos y módulos

- [input.rs](input.rs)
- [mod.rs](mod.rs)
- [query.rs](query.rs)

## Declaraciones del módulo

Inventario de nombres exportados; sus tipos y comportamiento se consultan en el archivo propietario.

| Archivo              | Declaraciones  |
| -------------------- | -------------- |
| [input.rs](input.rs) | `ExpenseInput` |
| [query.rs](query.rs) | `ExpenseQuery` |

## Mantenimiento

Revisar validación, vistas, OpenAPI y pruebas antes de cambiar nombres o formatos JSON.

Volver a [interfaces](../readme.md) y consultar la [arquitectura](../../../docs/ARCHITECTURE.md).
