# Migraciones SQLite

Gastos con cents enteros i64, categoría restringida y fecha real YYYY-MM-DD. Los presupuestos se guardan por mes; sin configuración se usan 90000 centavos. No se precargan gastos.

## Archivos aplicados en orden

- [0001_ledger.sql](0001_ledger.sql)

SQLx registra y valida las migraciones al arrancar. No edites las ya aplicadas: añade un archivo nuevo para la siguiente evolución. Las pruebas usan los mismos archivos con bases temporales.

[Modelo de datos](../docs/DATA_MODEL.md) · [Preservar y recuperar datos](../docs/OPERATIONS.md)
