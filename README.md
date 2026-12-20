# mi-precios-poe2

Comprobador de precios para Path of Exile 2, hecho para entenderlo y auditarlo
de punta a punta. Pulsas un atajo sobre un objeto del juego y una ventana
pequeña te muestra los precios del trade oficial.

> Estado: **fase 1 de 6** (parser). Todavía no es una app usable. Consulta
> [docs/ARQUITECTURA.md](docs/ARQUITECTURA.md).

## Compromisos de seguridad

- Nunca pide, guarda ni usa tu POESESSID, tu contraseña ni tokens de la cuenta.
- Solo habla con `www.pathofexile.com` y `poe.ninja`. Cualquier otro dominio
  está bloqueado en el código.
- Sin telemetría, sin analíticas, sin autoactualizador y sin descargar código.
- No lee la memoria del juego ni inyecta nada en él. Solo copia el objeto
  cuando tú pulsas el atajo.

## Desarrollo

Requisitos: [Rust](https://rustup.rs). La versión exacta la fija
`rust-toolchain.toml` y rustup la instala sola.

```sh
cargo test      # tests del parser
cargo clippy --all-targets -- -D warnings
```

## Estructura

```
crates/poe-core/          lógica pura (sin Windows): parser, más adelante trade y red
  src/parser/             texto del objeto → Item
  tests/parser.rs         tests con textos de objetos
  tests/fixtures/items/   textos de objetos (ver su README)
docs/ARQUITECTURA.md
```
