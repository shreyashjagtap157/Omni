# Differential corpus check: Stage-1 and Stage-2 compilers must produce
# byte-identical IR for the same inputs (goal v2.3.0 §6 criterion 4/5:
# observational equivalence of the self-hosted compiler on a declared corpus).
param(
    [string]$ChainDir = "target/bootstrap-chain",
    [string]$CorpusDir = "tests/validation"
)
$ErrorActionPreference = "Continue"
$repo = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$work = Join-Path $repo "target/chain-corpus"
$s1 = Join-Path $repo "$ChainDir/run1/s1.exe"
$s2 = Join-Path $repo "$ChainDir/run2/s2.exe"
if (-not (Test-Path $s1)) { throw "s1.exe missing: $s1" }
if (-not (Test-Path $s2)) { throw "s2.exe missing: $s2" }

$files = Get-ChildItem -Recurse -Filter *.omni (Join-Path $repo $CorpusDir) |
    Sort-Object FullName
Write-Output ("corpus files: " + $files.Count)

function Invoke-Parse($exe, $tag, $sourcePath) {
    $d = Join-Path $work $tag
    New-Item -ItemType Directory -Force -Path $d | Out-Null
    Copy-Item $exe (Join-Path $d "probe.exe") -Force
    Copy-Item $sourcePath (Join-Path $d "self.omni") -Force
    Push-Location $d
    try {
        $p = Start-Process -FilePath ".\probe.exe" -NoNewWindow -Wait -PassThru `
            -RedirectStandardOutput "stdout.txt" -RedirectStandardError "stderr.txt"
        if (Test-Path "out_ir.txt") {
            return [System.IO.File]::ReadAllText((Join-Path $d "out_ir.txt"))
        }
        return "<NO IR exit=$($p.ExitCode)>"
    } finally { Pop-Location }
}

$pass = 0; $fail = 0
foreach ($f in $files) {
    $a = Invoke-Parse $s1 "c1" $f.FullName
    $b = Invoke-Parse $s2 "c2" $f.FullName
    $na = ($a -replace "`r`n", "`n").Trim()
    $nb = ($b -replace "`r`n", "`n").Trim()
    if ($na -eq $nb) {
        $pass++
        Write-Output ("PASS " + $f.FullName.Replace($repo, ""))
    } else {
        $fail++
        Write-Output ("FAIL " + $f.FullName.Replace($repo, ""))
    }
}
Write-Output ("RESULT: $pass identical, $fail differ")
if ($fail -gt 0) { exit 1 } else { exit 0 }
