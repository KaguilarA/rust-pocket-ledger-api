# Pocket Ledger API

API REST independiente en **Rust, Axum, Tokio y SQLx/SQLite**, creada como backend de ejemplo para [rn-pocket-ledger](https://github.com/KaguilarA/rn-pocket-ledger). Incluye persistencia real, migraciones, validación, pruebas HTTP y CI.

## Ejecutar

Instala Rust con rustup. El archivo `rust-toolchain.toml` selecciona Rust 1.100.1. En Windows se necesitan las herramientas de compilación C++ de Visual Studio para el target MSVC; SQLite se compila con las dependencias de SQLx.

```bash
git clone https://github.com/KaguilarA/rust-pocket-ledger-api.git
cd rust-pocket-ledger-api
cargo run --locked
```

Escucha en `http://127.0.0.1:3102`. Crea `data/app.db` y aplica migraciones automáticamente. No requiere un servidor de base de datos ni servicios externos.

```powershell
Invoke-RestMethod http://localhost:3102/health
Invoke-RestMethod http://localhost:3102/openapi.json
```

## Rutas

| Ruta                    | Función                     |
| ----------------------- | --------------------------- |
| `GET /expenses`         | Listar gastos por mes       |
| `POST /expenses`        | Crear gasto                 |
| `GET /expenses/{id}`    | Consultar gasto             |
| `PUT /expenses/{id}`    | Reemplazar gasto            |
| `DELETE /expenses/{id}` | Eliminar gasto              |
| `GET /summary`          | Resumen por mes y categoría |
| `PUT /budgets/{month}`  | Guardar presupuesto mensual |

Especificación completa: [openapi.json](openapi.json), también disponible mediante HTTP. Ejemplos ejecutables con VS Code REST Client: [requests.http](requests.http).

## Organización MVC por recurso

```text
src/
  main.rs                           Entrada del ejecutable
  lib.rs                            Módulos y API pública del crate
  api/router.rs                        Composición del Router
  api/server.rs                     Arranque y apagado ordenado
  routes/<recurso>/routes.rs         Registro de endpoints
  controllers/<recurso>/controller.rs  Entrada/salida HTTP
  services/<recurso>/service.rs      Casos de uso y reglas
  repositories/<recurso>/repository.rs  Acceso parametrizado a SQLite
  models/<recurso>/model.rs          Entidades y proyecciones del dominio
  views/<recurso>/view.rs            Presentación JSON
  interfaces/<recurso>/             DTOs de entrada y consultas
  config/                           Runtime, base de datos y estado
  middlewares/                      CORS, límites y extractores
  errors/api_error.rs               Conversión central de errores
  db/mod.rs                         Exportación del único módulo de base de datos
migrations/                         Esquema SQLite sin cambios
tests/                              Regresiones HTTP y transporte
```

En esta API, las vistas son serializadores JSON. Las carpetas siguen el patrón de recursos de los otros backends: `routes/<recurso>`, `controllers/<recurso>` y `models/<recurso>`, con servicios y repositorios separados. Consulta [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) para el flujo completo.

## Decisiones para conversar en la entrevista

- Importes y sumas en i64: el JSON exige centavos enteros, no decimales binarios.
- Category es un enum de Rust y un CHECK en SQLite. Fechas reales con Chrono y formato estricto.
- Presupuesto independiente por mes. Un mes sin presupuesto configurado usa 90000 centavos (USD 900).
- El resumen incluye las cinco categorías, incluso cuando no tienen movimientos.
- No se precargan gastos ni se supone una conexión bancaria. Los IDs UUID se asignan en el servidor.

[docs/INTERVIEW.md](docs/INTERVIEW.md) explica cómo defender esas decisiones con referencias al código.

## Probar

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Las pruebas HTTP pasan por el Router real con `tower::ServiceExt::oneshot`, migraciones y archivos SQLite temporales aislados. No sustituyen SQL por mocks. Hay pruebas de validación, persistencia tras reabrir la base y operaciones completas. GitHub Actions repite formato, Clippy y tests en Linux.

## Configuración

| Variable        | Valor predeterminado    |
| --------------- | ----------------------- |
| `BIND_ADDRESS`  | `127.0.0.1:3102`        |
| `DATABASE_PATH` | `data/app.db`           |
| `CORS_ORIGIN`   | `http://localhost:8081` |
| `RUST_LOG`      | `info`                  |

Se leen variables del proceso; no se carga `.env` automáticamente. Los cuerpos JSON tienen un límite de 32 KiB. Los errores de dominio y extractores JSON/query usan `{"error":{"code":"...","message":"..."}}`. No se exponen detalles de SQL en las respuestas.

## React Native

Expense conserva id, title, cents, category y date. La app puede reemplazar sus mutaciones locales por POST/PUT/DELETE y consultar GET /summary?month=YYYY-MM. El backend usa presupuesto por mes; la app de ejemplo utiliza un presupuesto global. Debe adaptarse esa selección en la integración.

Las apps móviles originales no se modifican en este repositorio. Para Android Emulator suele usarse `http://10.0.2.2:3102`. En un teléfono físico usa la IP LAN del equipo y configura `BIND_ADDRESS=0.0.0.0:3102`. Para web, ajusta `CORS_ORIGIN` al origen exacto de Expo.

## Docker

```bash
docker build -t rust-pocket-ledger-api .
docker run --rm -p 3102:3102 -v rust-pocket-ledger-api-data:/app/data rust-pocket-ledger-api
```

El volumen conserva SQLite; el contenedor usa un usuario sin privilegios. El Dockerfile se proporciona como opción de ejecución, sin despliegue remoto.

## Alcance

Demo de un único workspace, sin autenticación ni aislamiento entre usuarios. Usa datos ficticios. Antes de exponerla como servicio compartido harían falta autenticación, autorización y una política de acceso por propietario. Se mantiene el binding local de forma predeterminada.

## Documentación y mantenimiento

- [Índice de documentación](docs/README.md): ejecución, arquitectura, datos, decisiones, integración, pruebas y entrevista.
- [Mapa del código y README por capa](src/readme.md).
- [Contribuir](CONTRIBUTING.md), [seguridad](SECURITY.md) e [historial](CHANGELOG.md).
- [AGENTS.md](AGENTS.md) define las reglas del propietario; [CLAUDE.md](CLAUDE.md) referencia las mismas instrucciones.
