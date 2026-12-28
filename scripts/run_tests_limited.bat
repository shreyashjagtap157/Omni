@echo off
REM Omni Test Runner with enforced resource limits: 512 MB RAM, 2 logical cores.
REM Delegates to run_limited_tests.ps1, which applies a Windows Job Object.
REM Usage: scripts\run_tests_limited.bat
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0run_limited_tests.ps1" %*
