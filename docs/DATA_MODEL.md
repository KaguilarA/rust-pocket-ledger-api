# Modelo de datos de Pocket Ledger API

Gastos con cents enteros i64, categoría restringida y fecha real YYYY-MM-DD. Los presupuestos se guardan por mes; sin configuración se usan 90000 centavos. No se precargan gastos.

El resumen conserva las cinco categorías incluso con cero movimientos. El presupuesto por mes difiere del presupuesto global de la app móvil.

## Fuentes de verdad

- [Migraciones](../migrations/readme.md): tablas, restricciones, índices y datos iniciales.
- [Modelos](../src/models/readme.md): entidades y proyecciones internas.
- [Interfaces](../src/interfaces/readme.md): entradas JSON/query.
- [Repositorios](../src/repositories/readme.md): SQL parametrizado y transacciones.
- [Vistas](../src/views/readme.md): forma de salida HTTP.

SQLite se abre con claves foráneas, journal WAL, pool máximo de cuatro conexiones y busy timeout de cinco segundos; ver [database.rs](../src/config/database.rs). Las migraciones se aplican antes de escuchar. Añade migraciones nuevas; no cambies archivos aplicados ni sus checksums.

El workspace es único: no existe separación por usuario. [OPERATIONS.md](OPERATIONS.md) describe cómo preservar la base sin copiar un archivo WAL activo de forma incompleta.
