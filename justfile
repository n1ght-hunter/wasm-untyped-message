default:
    @just --list

build-plugin:
    cargo build -p plugin  --target wasm32-wasip2

run-host:
    cargo run

run: build-plugin run-host