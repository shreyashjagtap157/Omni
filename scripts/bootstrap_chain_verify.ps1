# Bootstrap chain verifier for Omni Stage C (goal v2.3.0 §6).
#
# Builds the Omni-in-Omni Stage 1 compiler and runs the real bootstrap chain
# against the compiler's own source:
#
#   Stage 0 (Rust omni-compile)
#     -> s1.exe  (compiles src/bootstrap/omni_stage1.omni directly)
#     -> ir1.txt (s1 parses its own source)
#   Stage 0 --ir ir1.txt -> s2.exe
#     -> ir2.txt (s2 parses the same source)
#   Stage 0 --ir ir2.txt -> s3.exe
#     -> ir3.txt (s3 parses the same source)
#
# The compiler source's final driver line is reconfigured to relative paths
# (self.omni -> out_ir.txt); this is build configuration, not a change to the
# compiler logic. The identical self.omni is copied into every run directory.
#
# Pass criteria (goal §6.3, reproducible-build payload):
#   * ir1.txt, ir2.txt, ir3.txt are byte-identical (deterministic self-parse)
#   * the Stage-2 and Stage-3 object payloads are byte-identical
# Executables are linked separately and may differ in PE timestamp / debug
# GUID metadata; object identity is the reproducible compiler payload.
#
# Usage:  powershell -ExecutionPolicy Bypass -File scripts/bootstrap_chain_verify.ps1
#         [-WorkDir target/bootstrap-chain] [-SkipBuild]
param(
    [string]$WorkDir = "target/bootstrap-chain",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$repo = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $repo
$enc = New-Object System.Text.UTF8Encoding($false)

if (-not $SkipBuild) {
    Write-Host "[build] omni-compile (Stage 0)"
    Push-Location (Join-Path $repo "src/compiler")
    cargo build --quiet
    Pop-Location
}
$omni = Join-Path $repo "target/debug/omni-compile.exe"
if (-not (Test-Path $omni)) { throw "omni-compile not found at $omni" }

$srcPath = Join-Path $repo "src/bootstrap/omni_stage1.omni"
$canonical = [System.IO.File]::ReadAllText($srcPath)
# Reconfigure the trailing driver call to chain-relative paths.
$pattern = 'let count = compile_file\([^\r\n]*\);'
if (-not [regex]::IsMatch($canonical, $pattern)) {
    throw "could not find trailing compile_file driver line"
}
$chainSource = [regex]::Replace(
    $canonical, $pattern,
    'let count = compile_file("self.omni", "out_ir.txt");')

$work = Join-Path $repo $WorkDir
$runs = @("run1", "run2", "run3")
foreach ($r in $runs) {
    $d = Join-Path $work $r
    New-Item -ItemType Directory -Force -Path $d | Out-Null
    [System.IO.File]::WriteAllText((Join-Path $d "self.omni"), $chainSource, $enc)
}

function Invoke-StageParse($exe, $runDir, $irName) {
    Push-Location $runDir
    try {
        $sw = [Diagnostics.Stopwatch]::StartNew()
        & $exe | Out-Null
        $code = $LASTEXITCODE
        $sw.Stop()
        if ($code -ne 0) { throw "$exe exited $code in $runDir" }
        $ir = Join-Path $runDir "out_ir.txt"
        if (-not (Test-Path $ir)) { throw "missing $ir" }
        Move-Item $ir (Join-Path $runDir $irName) -Force
        return [pscustomobject]@{
            Hash = (Get-FileHash (Join-Path $runDir $irName) -Algorithm SHA256).Hash
            Bytes = (Get-Item (Join-Path $runDir $irName)).Length
            Ms = $sw.ElapsedMilliseconds
        }
    } finally { Pop-Location }
}

# Stage 1: Stage 0 compiles the Omni source directly.
Write-Host "[stage1] Stage0 compile -> s1.exe"
& $omni (Join-Path $work "run1/self.omni") (Join-Path $work "run1/s1.exe") | Out-Host
$i1 = Invoke-StageParse (Join-Path $work "run1/s1.exe") (Join-Path $work "run1") "ir1.txt"
Write-Host ("[stage1] ir1 {0} bytes {1} ms sha256 {2}" -f $i1.Bytes, $i1.Ms, $i1.Hash)

# Stage 2: Stage 0 compiles Stage 1 IR.
Write-Host "[stage2] Stage0 --ir ir1 -> s2.exe + s2.o"
& $omni --ir (Join-Path $work "run1/ir1.txt") (Join-Path $work "run2/s2.o") | Out-Host
& $omni --ir (Join-Path $work "run1/ir1.txt") (Join-Path $work "run2/s2.exe") | Out-Host
$i2 = Invoke-StageParse (Join-Path $work "run2/s2.exe") (Join-Path $work "run2") "ir2.txt"
Write-Host ("[stage2] ir2 {0} bytes {1} ms sha256 {2}" -f $i2.Bytes, $i2.Ms, $i2.Hash)

# Stage 3: Stage 0 compiles Stage 2 IR.
Write-Host "[stage3] Stage0 --ir ir2 -> s3.exe + s3.o"
& $omni --ir (Join-Path $work "run2/ir2.txt") (Join-Path $work "run3/s3.o") | Out-Host
& $omni --ir (Join-Path $work "run2/ir2.txt") (Join-Path $work "run3/s3.exe") | Out-Host
$i3 = Invoke-StageParse (Join-Path $work "run3/s3.exe") (Join-Path $work "run3") "ir3.txt"
Write-Host ("[stage3] ir3 {0} bytes {1} ms sha256 {2}" -f $i3.Bytes, $i3.Ms, $i3.Hash)

$h2o = (Get-FileHash (Join-Path $work "run2/s2.o") -Algorithm SHA256).Hash
$h3o = (Get-FileHash (Join-Path $work "run3/s3.o") -Algorithm SHA256).Hash

Write-Host ""
Write-Host "================ Stage C chain result ================"
Write-Host ("ir1 == ir2 : " + ($i1.Hash -eq $i2.Hash))
Write-Host ("ir2 == ir3 : " + ($i2.Hash -eq $i3.Hash))
Write-Host ("s2.o == s3.o : " + ($h2o -eq $h3o))
Write-Host ("ir1 sha256: " + $i1.Hash)
Write-Host ("ir2 sha256: " + $i2.Hash)
Write-Host ("ir3 sha256: " + $i3.Hash)
Write-Host ("s2.o sha256: " + $h2o)
Write-Host ("s3.o sha256: " + $h3o)

$pass = ($i1.Hash -eq $i2.Hash) -and ($i2.Hash -eq $i3.Hash) -and ($h2o -eq $h3o)
if ($pass) {
    Write-Host "PASS: Stage 1/2/3 self-parse IR and Stage2/3 object payloads are bit-identical."
    exit 0
} else {
    Write-Host "FAIL: bootstrap chain outputs differ."
    exit 1
}
