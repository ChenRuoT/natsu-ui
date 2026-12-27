@echo off
setlocal
pushd "%~dp0"
cargo run --locked --example gallery --features glass
if errorlevel 1 pause
popd
