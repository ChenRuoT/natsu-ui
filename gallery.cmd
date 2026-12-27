@echo off
setlocal
cd /d "%~dp0"
if exist "dist\Natsu UI Gallery.exe" (
    start "" "%~dp0dist\Natsu UI Gallery.exe"
    exit /b 0
)
cargo run --locked --release --example gallery --features liquid
if errorlevel 1 pause
