@echo off
setlocal
pushd "%~dp0"
set "CARGO_TARGET_DIR=%~dp0..\..\target\round-6"
cargo run --locked
if errorlevel 1 pause
popd
