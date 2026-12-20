# Arquitectura

## Decisiones

- **Tauri 2 + Rust.** Toda la lógica (parser, consultas, red, rate limit, caché
  y configuración) va en Rust. El frontend (Svelte) solo pinta datos y su CSP
  no le deja hacer peticiones de red (`connect-src ipc:`).
- **Cliente del juego en inglés.** El parser y la resolución de stats asumen
  textos en inglés. El idioma es/en de la app solo afecta a la interfaz.
- **Workspace de Cargo:**
  - `crates/poe-core`: lógica pura, sin APIs de Windows. Se testea en
    cualquier sistema.
  - `src-tauri` (fases 3 y 4): atajo, portapapeles, `SendInput` y ventanas.

## Flujo de datos

```
Ctrl+D (RegisterHotKey)
  └─► ¿ventana activa = "Path of Exile 2"? (solo el título, sin leer memoria)
        └─► guardar portapapeles → SendInput Ctrl+Alt+C → leer texto → restaurar
              └─► parser::parse → Item
                    └─► trade::query::build(Item, Config) → filtros
                          ├─► trade::client (cola + rate limit) → net → www.pathofexile.com
                          └─► ninja (divisa, únicos, tasas)       → net → poe.ninja
                                └─► overlay (Svelte) ⇄ comandos IPC mínimos
```

## Red

Un único módulo `net` sale a Internet. Lista blanca fija (`https` +
`www.pathofexile.com` | `poe.ninja`), sin redirecciones fuera de la lista,
sin proxy del sistema y sin cookies. Cada petición queda registrada en
`%APPDATA%\mi-precios-poe2\logs\red.log`.

## Estado por fases

| Fase | Contenido | Estado |
|---|---|---|
| 1 | Parser + tests | ✅ |
| 2 | Cliente del trade, rate limit, poe.ninja | pendiente |
| 3 | Atajo + portapapeles | pendiente |
| 4 | Overlay | pendiente |
| 5 | Configuración | pendiente |
| 6 | Empaquetado (.exe) | pendiente |
