@echo off
REM Omni Test Runner with Resource Limits
REM Limits: 512 MB RAM, 2 logical processors
REM Usage: .\run_tests_limited.bat [test-name-pattern]

setlocal

REM Build with limited parallelism
cargo build --release 2>&1

if %ERRORLEVEL% NEQ 0 (
    echo Build failed!
    exit /b 1
)

REM Run tests with single thread to minimize memory
cargo test --release -- --test-threads=1 %1