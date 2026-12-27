@echo off
setlocal
python -B "%~dp0glacier.py"
if errorlevel 1 pause
