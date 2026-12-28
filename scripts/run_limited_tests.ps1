# Omni Test Runner with enforced resource limits:
#   - 512 MB RAM per process (Windows Job Object)
#   - 2 logical cores (affinity mask 0x3)
# Limits are applied to this process and inherited by cargo, rustc, the test
# harness, the Omni compiler, linkers, and Python subprocesses.
# Usage: powershell -ExecutionPolicy Bypass -File scripts\run_limited_tests.ps1

$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..\src\compiler')

Add-Type @"
using System;
using System.Runtime.InteropServices;

public static class OmniJobLimits {
    [StructLayout(LayoutKind.Sequential)]
    struct IO_COUNTERS {
        public ulong ReadOperationCount, WriteOperationCount, OtherOperationCount;
        public ulong ReadTransferCount, WriteTransferCount, OtherTransferCount;
    }
    [StructLayout(LayoutKind.Sequential)]
    struct BASIC_LIMIT {
        public long PerProcessUserTimeLimit;
        public long PerJobUserTimeLimit;
        public uint LimitFlags;
        public UIntPtr MinimumWorkingSetSize;
        public UIntPtr MaximumWorkingSetSize;
        public uint ActiveProcessLimit;
        public UIntPtr Affinity;
        public uint PriorityClass;
        public uint SchedulingClass;
    }
    [StructLayout(LayoutKind.Sequential)]
    struct EXTENDED_LIMIT {
        public BASIC_LIMIT BasicLimitInformation;
        public IO_COUNTERS IoInfo;
        public UIntPtr ProcessMemoryLimit;
        public UIntPtr JobMemoryLimit;
        public UIntPtr PeakProcessMemoryUsed;
        public UIntPtr PeakJobMemoryUsed;
    }
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr CreateJobObjectW(IntPtr attrs, string name);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool SetInformationJobObject(IntPtr job, int infoClass, ref EXTENDED_LIMIT info, uint size);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool AssignProcessToJobObject(IntPtr job, IntPtr proc);
    [DllImport("kernel32.dll")]
    static extern IntPtr GetCurrentProcess();

    const uint JOB_OBJECT_LIMIT_AFFINITY = 0x10;
    const uint JOB_OBJECT_LIMIT_PROCESS_MEMORY = 0x100;

    public static bool Apply(ulong memoryBytes, ulong affinityMask) {
        IntPtr job = CreateJobObjectW(IntPtr.Zero, null);
        if (job == IntPtr.Zero) return false;
        var info = new EXTENDED_LIMIT();
        info.BasicLimitInformation.LimitFlags =
            JOB_OBJECT_LIMIT_AFFINITY | JOB_OBJECT_LIMIT_PROCESS_MEMORY;
        info.BasicLimitInformation.Affinity = (UIntPtr)affinityMask;
        info.ProcessMemoryLimit = (UIntPtr)memoryBytes;
        if (!SetInformationJobObject(job, 9, ref info,
                (uint)Marshal.SizeOf(typeof(EXTENDED_LIMIT)))) return false;
        return AssignProcessToJobObject(job, GetCurrentProcess());
    }
}
"@

$memBytes = [uint64]512 * 1024 * 1024
$affinity = [uint64]0x3
if (-not [OmniJobLimits]::Apply($memBytes, $affinity)) {
    Write-Warning "Job Object limits unavailable; falling back to process affinity."
    [System.Diagnostics.Process]::GetCurrentProcess().ProcessorAffinity = [IntPtr]3
}

$env:RUST_TEST_THREADS = '2'

Write-Host "Limits: 512 MB RAM per process, 2 logical cores (affinity 0b11)" -ForegroundColor Green

Write-Host "Building..." -ForegroundColor Yellow
cargo build --jobs 2
if ($LASTEXITCODE -ne 0) { Write-Error "Build failed"; exit 1 }

Write-Host "Running full test suite..." -ForegroundColor Yellow
cargo test --jobs 2 -- --test-threads=2
if ($LASTEXITCODE -ne 0) { Write-Error "Tests failed"; exit 1 }

Write-Host "All test suites completed within limits." -ForegroundColor Green
