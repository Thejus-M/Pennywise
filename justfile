# penniwise tasks. Run `just` to list them.
set shell := ["bash", "-cu"]

default:
    @just --list

# Copy the widget's Model.js into the web app (same maths as the widget).
model:
    bun scripts/sync-model.mjs

# Build the web app into web/build (embedded into the server binary).
web:
    cd web && bun run build

# Type-check the web app.
check:
    cd web && bun run check

# Build everything for release.
build: web
    cd server && cargo build --release

# Run the Rust and web tests.
test:
    cd server && cargo test
    cd web && bun run test

# Run the server (uses ~/.config/penniwise/config.toml).
serve:
    cd server && cargo run --release

# Web dev server with hot reload; proxies /api to the running server.
dev:
    cd web && bun run dev
