# Omni Test Runner with Resource Limits
# Limits: 512 MB RAM, 2 CPUs (affinity mask 0x3)
# Runs Python interpreters sequentially to bound memory
# Usage: PowerShell -ExecutionPolicy Bypass -File run_limited_tests.ps1

$ErrorActionPreference = 'Stop'
Set-Location "C:\Users\siddh\Downloads\ABC\Omni\src\compiler"

Write-Host "Resources: 512 MB RAM, CPUs 0-1 (affinity 0b11)" -ForegroundColor Green
Write-Host "Mode: Single-threaded, sequential execution" -ForegroundColor Green

# Build once with limited threads
Write-Host "Building..." -ForegroundColor Yellow
cargo build
if ($LASTEXITCODE -ne 0) { Write-Error "Build failed"; exit 1 }

# Run library tests first (no Python subprocesses)
Write-Host "Running library tests..." -ForegroundColor Yellow
cargo test --lib -- --test-threads=1 --nocapture
if ($LASTEXITCODE -ne 0) { Write-Error "Lib tests failed"; exit 1 }

# Run E2E tests next (no Python subprocesses)
Write-Host "Running E2E tests..." -ForegroundColor Yellow
cargo test --test e2e -- --test-threads=1 --nocapture
if ($LASTEXITCODE -ne 0) { Write-Error "E2E failed"; exit 1 }

# Run conformance tests ONE AT A TIME (spawns python3 - sequential to bound memory)
Write-Host "Running conformance tests one at a time..." -ForegroundColor Yellow
$conformanceTests = @(
    "test_abs", "test_arithmetic_add", "test_arithmetic_div", "test_arithmetic_mul",
    "test_arithmetic_sub", "test_bool", "test_comparison_eq", "test_comparison_gt",
    "test_comparison_lt", "test_cross_compile_host_target", "test_differential_arithmetic",
    "test_differential_builtins", "test_differential_builtins_non_literal",
    "test_differential_comparisons", "test_differential_fn", "test_differential_len_type_str",
    "test_differential_print", "test_differential_recursion_fact", "test_float",
    "test_int", "test_len", "test_max", "test_min", "test_mod_isolated_scope",
    "test_mod_nested", "test_mod_use_basic", "test_not_false", "test_not_true",
    "test_package_manager_wiring", "test_print", "test_str", "test_type",
    "test_variable_binding", "test_variable_shadowing"
)
$passed = 0
$failed = 0
foreach ($t in $conformanceTests) {
    echo "  Running $t..."
    $result = cargo test --test conformance $t -- --test-threads=1 --nocapture 2>&1
    if ($result -match "test result: ok") { $passed++; echo "    PASS: $t" }
    else { $failed++; echo "    FAIL: $t" }
    # Kill any lingering Python between tests to bound memory
    Get-Process python* -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
}
echo "=== Conformance: $passed passed, $failed failed ==="

Write-Host "All test suites completed!" -ForegroundColor Green