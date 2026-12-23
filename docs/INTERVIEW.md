# Entrevista: Pocket Ledger API

Muestra un flujo completo con requests.http y después sigue routes/<recurso>/routes.rs → controllers/<recurso>/controller.rs → services/<recurso>/service.rs → repositories/<recurso>/repository.rs.

## ¿Por qué i64?

El dinero usa una unidad mínima explícita: cents. Las validaciones acotan cada movimiento, y SQL SUM agrega enteros sin convertir a float.

## ¿Cómo expresas reglas con tipos?

La categoría se deserializa a un enum; un valor desconocido se rechaza antes de ejecutar SQL. Los errores de JSON mantienen la envoltura de error común.

## ¿Qué hace Result y el operador ? aquí?

Cada capa devuelve Result<T, ApiError>. Los fallos de SQLx pasan por From<sqlx::Error>; los detalles internos se registran, pero la respuesta no expone sentencias SQL.

## ¿Cómo soportarías varios usuarios?

Añadiría identidad y owner_id en cada consulta y en presupuestos. Este ejemplo no autentica ni separa datos por usuario.

## ¿Dónde se ve Rust?

DTOs con derives de Serde, tipos explícitos, ownership al consumir y validar entradas, referencias prestadas al pool, Result con conversión From, handlers async sobre Tokio y estado clonable. Los tests ejecutan el Router sin abrir un puerto.

## ¿Cómo se aplica MVC en una API Rust?

`models` contiene las entidades del dominio y los datos leídos de SQLite. `controllers` adapta HTTP a casos de uso de `services`; las reglas y validaciones viven en esa capa. `views` transforma el resultado en JSON y conserva los nombres del contrato público. `routes` únicamente registra endpoints. `repositories` encapsula SQL y devuelve modelos, sin construir respuestas JSON.

Los `mod.rs` declaran módulos de Rust. No simulan herencia de clases ni añaden un segundo framework: el servidor sigue siendo el mismo Router de Axum con SQLx/SQLite.
