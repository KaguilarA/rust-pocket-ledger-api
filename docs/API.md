# Contrato HTTP de Pocket Ledger API

La especificación versionada es [openapi.json](../openapi.json); también se sirve en `GET /openapi.json`. Los ejemplos para REST Client están en [requests.http](../requests.http). Los controladores y pruebas son la referencia del comportamiento ejecutado; una discrepancia debe corregirse junto con el contrato.

## Operaciones declaradas

| Método y ruta           | Parámetros declarados                  | Respuestas declaradas                                  |
| ----------------------- | -------------------------------------- | ------------------------------------------------------ |
| `GET /health`           | —                                      | `200`                                                  |
| `GET /openapi.json`     | —                                      | `200`                                                  |
| `GET /expenses`         | `month`, `category`, `limit`, `offset` | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `POST /expenses`        | —                                      | `201`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `GET /expenses/{id}`    | `id` (requerido)                       | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `PUT /expenses/{id}`    | `id` (requerido)                       | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `DELETE /expenses/{id}` | `id` (requerido)                       | `204`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `GET /summary`          | `month`                                | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `PUT /budgets/{month}`  | `month` (requerido)                    | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |

Los cuerpos y schemas completos se encuentran en OpenAPI. La tabla enumera respuestas declaradas, no todos los fallos posibles de infraestructura.

## Errores y frontera HTTP

El formato común es `{"error":{"code":"...","message":"..."}}`. Los extractores JSON/query convierten sus errores a ese formato. El cuerpo JSON está limitado a 32 KiB. Consulta [middlewares](../src/middlewares/readme.md), [ApiError](../src/errors/api_error.rs) y las pruebas de transporte.

Esta demo no incluye autenticación ni autorización por usuario. No atribuyas a CORS un control de acceso para clientes que no sean navegador.

## Integración móvil

El resumen conserva las cinco categorías incluso con cero movimientos. El presupuesto por mes difiere del presupuesto global de la app móvil.

[Guía de integración](INTEGRATION.md) · [Datos](DATA_MODEL.md)
