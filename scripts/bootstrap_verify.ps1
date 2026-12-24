$ErrorActionPreference = "Stop"

cargo run --bin omni-compile -- src/bootstrap/omni_stage1.omni target/stage1_a.o
cargo run --bin omni-compile -- src/bootstrap/omni_stage1.omni target/stage1_b.o

$h1 = (Get-FileHash target/stage1_a.o -Algorithm SHA256).Hash
$h2 = (Get-FileHash target/stage1_b.o -Algorithm SHA256).Hash

if ($h1 -ne $h2) {
    Write-Error "Stage 1 builds are NOT bit-identical: $h1 != $h2"
    exit 1
}

Write-Host "PASS: Stage 1 builds are bit-identical (SHA256: $h1)"
cargo run --bin omni-compile -- src/bootstrap/omni_stage1.omni target/stage1.o --run
