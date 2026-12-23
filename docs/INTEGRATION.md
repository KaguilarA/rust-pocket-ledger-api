# Integración con React Native

La app [rn-pocket-ledger](https://github.com/KaguilarA/rn-pocket-ledger) y esta API son repositorios independientes. La app actual no está conectada automáticamente al backend. Punto de entrada móvil: [src/hooks/ledger/use-ledger-screen.ts](https://github.com/KaguilarA/rn-pocket-ledger/blob/main/src/hooks/ledger/use-ledger-screen.ts).

## Adaptación necesaria

El resumen conserva las cinco categorías incluso con cero movimientos. El presupuesto por mes difiere del presupuesto global de la app móvil.

Crea un adaptador HTTP en src/api/ del frontend y coordina mutaciones desde hooks. No pongas SQL ni llamadas de servidor en componentes; define carga, error y la fuente autoritativa de datos.

## Red de desarrollo

| Cliente                   | Dirección de ejemplo               |
| ------------------------- | ---------------------------------- |
| Web en el mismo equipo    | `http://127.0.0.1:3102`            |
| Android Emulator habitual | `http://10.0.2.2:3102`             |
| Teléfono físico           | IP LAN del ordenador y puerto 3102 |

Para teléfono, el proceso debe escuchar en una interfaz alcanzable y el firewall permitir el puerto. BIND_ADDRESS controla esa escucha; CORS_ORIGIN debe coincidir con el origen web exacto. Estas opciones no crean autenticación. No guardes secretos en variables públicas de Expo.

[Contrato HTTP](API.md) · [Seguridad](../SECURITY.md)
