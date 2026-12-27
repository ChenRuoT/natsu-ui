@echo off
setlocal
python -B "%~dp0explore.py"
if errorlevel 1 pause
