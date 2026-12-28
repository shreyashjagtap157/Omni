param(
    [string]$Category = ""
)

$ErrorActionPreference = "Continue"
$root = Split-Path $PSScriptRoot -Parent
$compiler = Join-Path $root "target\debug\omni-compile.exe"
$validationRoot = Join-Path $root "tests\validation"
$reportsDir = Join-Path $root "docs\reports"
$tmpDir = Join-Path $env:TEMP "omni_validation_run"
New-Item -ItemType Directory -Force -Path $tmpDir | Out-Null
New-Item -ItemType Directory -Force -Path $reportsDir | Out-Null

$testFiles = Get-ChildItem -Path $validationRoot -Recurse -Filter "*.omni" | Sort-Object FullName
if ($Category -ne "") {
    $testFiles = $testFiles | Where-Object { $_.Directory.Name -like "*$Category*" }
}

$results = @()
foreach ($tf in $testFiles) {
    $cat = $tf.Directory.Name
    $base = $tf.BaseName
    $expectedFile = Join-Path $tf.Directory.FullName "$base.expected.txt"
    $skipFile = Join-Path $tf.Directory.FullName "$base.skip.txt"

    if (Test-Path $skipFile) {
        $reason = (Get-Content $skipFile -Raw).Trim()
        $results += [PSCustomObject]@{
            category = $cat
            test = $base
            status = "SKIP"
            reason = $reason
            exit_code = $null
            wall_ms = 0
            peak_rss_kb = 0
            stdout = ""
            stderr = ""
        }
        continue
    }

    $timeoutSec = if ($cat -like "*08_benchmarks*") { 300 } else { 30 }
    $objPath = Join-Path $tmpDir "$base.o"
    $sw = [System.Diagnostics.Stopwatch]::StartNew()

    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $compiler
    $psi.Arguments = "`"$($tf.FullName)`" `"$objPath`" --run"
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true

    $proc = New-Object System.Diagnostics.Process
    $proc.StartInfo = $psi
    $proc.Start() | Out-Null

    $peakRss = 0
    $exited = $proc.WaitForExit($timeoutSec * 1000)
    $sw.Stop()

    if (-not $exited) {
        try { $proc.Kill() } catch {}
        $results += [PSCustomObject]@{
            category = $cat
            test = $base
            status = "TIMEOUT"
            reason = "Exceeded ${timeoutSec}s"
            exit_code = -1
            wall_ms = $sw.ElapsedMilliseconds
            peak_rss_kb = 0
            stdout = ""
            stderr = "TIMEOUT"
        }
        continue
    }

    try { $peakRss = [math]::Round($proc.PeakWorkingSet64 / 1024) } catch { $peakRss = 0 }
    $stdout = $proc.StandardOutput.ReadToEnd().Replace("`r`n", "`n").Trim()
    $stderr = $proc.StandardError.ReadToEnd().Replace("`r`n", "`n").Trim()
    $code = $proc.ExitCode

    $status = "PASS"
    $reason = ""
    if ($code -ne 0) {
        $status = "FAIL"
        $reason = "Exit code $code"
    } elseif (Test-Path $expectedFile) {
        $expected = (Get-Content $expectedFile -Raw).Replace("`r`n", "`n").Trim()
        if ($stdout -ne $expected) {
            $status = "FAIL"
            $reason = "Output mismatch: expected '$expected', got '$stdout'"
        }
    }

    $results += [PSCustomObject]@{
        category = $cat
        test = $base
        status = $status
        reason = $reason
        exit_code = $code
        wall_ms = $sw.ElapsedMilliseconds
        peak_rss_kb = $peakRss
        stdout = $stdout
        stderr = $stderr
    }
}

Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue

$results | ConvertTo-Json -Depth 4 | Set-Content (Join-Path $reportsDir "report.json")

$passCount = ($results | Where-Object { $_.status -eq "PASS" }).Count
$failCount = ($results | Where-Object { $_.status -eq "FAIL" }).Count
$skipCount = ($results | Where-Object { $_.status -eq "SKIP" }).Count
$timeoutCount = ($results | Where-Object { $_.status -eq "TIMEOUT" }).Count

$md = @("# Omni Validation Report", "", "**Total:** $($results.Count) | **PASS:** $passCount | **FAIL:** $failCount | **TIMEOUT:** $timeoutCount | **SKIP:** $skipCount", "", "| Category | Test | Status | Time (ms) | Peak RSS (KB) | Notes |", "|---|---|---|---|---|---|")
foreach ($r in $results) {
    $note = if ($r.reason) { $r.reason } else { "-" }
    $md += "| $($r.category) | $($r.test) | $($r.status) | $($r.wall_ms) | $($r.peak_rss_kb) | $note |"
}
$md -join "`n" | Set-Content (Join-Path $reportsDir "report.md")

Write-Host "Validation complete: PASS=$passCount FAIL=$failCount TIMEOUT=$timeoutCount SKIP=$skipCount"
if ($failCount -gt 0 -or $timeoutCount -gt 0) { exit 1 }
