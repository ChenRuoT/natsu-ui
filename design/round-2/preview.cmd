@echo off
setlocal
python "%~dp0study.py"
if errorlevel 1 pause
