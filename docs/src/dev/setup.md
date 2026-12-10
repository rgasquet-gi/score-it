# Environnement de développement

## Prérequis

- Rust stable (`rustup`) et la cible WebAssembly :
  `rustup target add wasm32-unknown-unknown`
- [cargo-leptos](https://github.com/leptos-rs/cargo-leptos) :
  `cargo install cargo-leptos --locked`
- PostgreSQL 14+ (local, ou `podman run -d -p 5432:5432 -e POSTGRES_PASSWORD=scoreit -e POSTGRES_USER=scoreit postgres:17`)

## Lancer

```sh
export DATABASE_URL=postgres://scoreit:scoreit@localhost:5432/scoreit
cargo leptos watch
```

Ouvrez <http://127.0.0.1:3000>. Le serveur et le navigateur se recompilent à
chaque modification, et la page se recharge.

## Vérifier comme la CI

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check -p frontend --target wasm32-unknown-unknown
```

## Construire l'image

```sh
podman build -t score-it .
```

## La documentation

```sh
cargo install mdbook --locked
mdbook serve docs --open
```
