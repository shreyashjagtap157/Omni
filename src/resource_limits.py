# Resource limits for native execution: 512 MB RAM, 2 logical cores.
import ctypes
import ctypes.wintypes
import os
import sys

try:
    import psutil
    _HAS_PSUTIL = True
except ImportError:
    _HAS_PSUTIL = False

MEMORY_LIMIT_BYTES = 512 * 1024 * 1024
CPU_CORE_LIMIT = 2
AFFINITY_MASK = (1 << CPU_CORE_LIMIT) - 1


class _IO_COUNTERS(ctypes.Structure):
    _fields_ = [
        ('ReadOperationCount', ctypes.c_ulonglong),
        ('WriteOperationCount', ctypes.c_ulonglong),
        ('OtherOperationCount', ctypes.c_ulonglong),
        ('ReadTransferCount', ctypes.c_ulonglong),
        ('WriteTransferCount', ctypes.c_ulonglong),
        ('OtherTransferCount', ctypes.c_ulonglong),
    ]


class _JOBOBJECT_BASIC_LIMIT_INFORMATION(ctypes.Structure):
    _fields_ = [
        ('PerProcessUserTimeLimit', ctypes.wintypes.LARGE_INTEGER),
        ('PerJobUserTimeLimit', ctypes.wintypes.LARGE_INTEGER),
        ('LimitFlags', ctypes.wintypes.DWORD),
        ('MinimumWorkingSetSize', ctypes.c_size_t),
        ('MaximumWorkingSetSize', ctypes.c_size_t),
        ('ActiveProcessLimit', ctypes.wintypes.DWORD),
        ('Affinity', ctypes.c_size_t),
        ('PriorityClass', ctypes.wintypes.DWORD),
        ('SchedulingClass', ctypes.wintypes.DWORD),
    ]


class _JOBOBJECT_EXTENDED_LIMIT_INFORMATION(ctypes.Structure):
    _fields_ = [
        ('BasicLimitInformation', _JOBOBJECT_BASIC_LIMIT_INFORMATION),
        ('IoInfo', _IO_COUNTERS),
        ('ProcessMemoryLimit', ctypes.c_size_t),
        ('JobMemoryLimit', ctypes.c_size_t),
        ('PeakProcessMemoryUsed', ctypes.c_size_t),
        ('PeakJobMemoryUsed', ctypes.c_size_t),
    ]


JOB_OBJECT_LIMIT_AFFINITY = 0x00000010
JOB_OBJECT_LIMIT_PROCESS_MEMORY = 0x00000100
JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS = 9
_JOB_HANDLE = None  # keep the job object alive for the process lifetime


def _enforce_windows_memory_limit(limit_bytes):
    global _JOB_HANDLE
    kernel32 = ctypes.windll.kernel32
    h_job = kernel32.CreateJobObjectW(None, None)
    if not h_job:
        return False
    info = _JOBOBJECT_EXTENDED_LIMIT_INFORMATION()
    info.BasicLimitInformation.LimitFlags = (
        JOB_OBJECT_LIMIT_PROCESS_MEMORY | JOB_OBJECT_LIMIT_AFFINITY
    )
    info.BasicLimitInformation.Affinity = AFFINITY_MASK
    info.ProcessMemoryLimit = limit_bytes
    ok = kernel32.SetInformationJobObject(
        h_job,
        JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS,
        ctypes.byref(info),
        ctypes.sizeof(info),
    )
    if not ok:
        kernel32.CloseHandle(h_job)
        return False
    assigned = kernel32.AssignProcessToJobObject(
        h_job, kernel32.GetCurrentProcess()
    )
    if not assigned:
        kernel32.CloseHandle(h_job)
        return False
    _JOB_HANDLE = h_job
    return True


def _enforce_cpu_affinity(core_limit):
    mask = (1 << core_limit) - 1
    if _HAS_PSUTIL:
        try:
            p = psutil.Process(os.getpid())
            available = list(range(min(core_limit, len(p.cpu_affinity()))))
            p.cpu_affinity(available)
            return True
        except Exception:
            pass
    try:
        kernel32 = ctypes.windll.kernel32
        result = kernel32.SetProcessAffinityMask(
            kernel32.GetCurrentProcess(), mask
        )
        return result != 0
    except Exception:
        return False


def enforce_resource_limits():
    if sys.platform == 'win32':
        _enforce_windows_memory_limit(MEMORY_LIMIT_BYTES)
    else:
        # Linux/macOS: enforce address-space limit via resource module if
        # available; degrade gracefully otherwise (no crash).
        try:
            import resource
            resource.setrlimit(resource.RLIMIT_AS, (MEMORY_LIMIT_BYTES, MEMORY_LIMIT_BYTES))
        except (ImportError, OSError, ValueError):
            pass
    _enforce_cpu_affinity(CPU_CORE_LIMIT)


def check_memory_budget():
    if _HAS_PSUTIL:
        try:
            p = psutil.Process(os.getpid())
            mem = p.memory_info().rss
            if mem > MEMORY_LIMIT_BYTES * 0.95:
                raise MemoryError('Memory budget exceeded')
        except MemoryError:
            raise
        except Exception:
            pass
