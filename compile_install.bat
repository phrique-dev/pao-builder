@echo off

cargo build
cargo build -r
cargo install --path .