# Resource limits for Python execution 
# 500MB RAM, 2 logical cores, no RAM crowding 
import ctypes 
import ctypes.wintypes 
import os 
 
try: 
    import psutil 
    _HAS_PSUTIL = True 
except ImportError: 
    _HAS_PSUTIL = False 
 
MEMORY_LIMIT_BYTES = 500 * 1024 * 1024 
CPU_CORE_LIMIT = 2 
 
def _enforce_windows_memory_limit(limit_bytes): 
    kernel32 = ctypes.windll.kernel32 
    class _JOBINFO(ctypes.Structure): 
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
    JOBOBJECT_BASIC_LIMIT_INFORMATION = _JOBINFO 
    JOB_OBJECT_LIMIT_WORKINGSET = 0x00000001 
    h_job = kernel32.CreateJobObjectW(None, None) 
    if not h_job: 
        return False 
    info = JOBOBJECT_BASIC_LIMIT_INFORMATION() 
    info.LimitFlags = JOB_OBJECT_LIMIT_WORKINGSET 
    info.MaximumWorkingSetSize = limit_bytes 
    success = kernel32.SetInformationJobObject(h_job, 5, ctypes.byref(info), ctypes.sizeof(info)) 
    if not success: 
        kernel32.CloseHandle(h_job) 
        return False 
    assigned = kernel32.AssignProcessToJobObject(h_job, kernel32.GetCurrentProcess()) 
    if not assigned: 
        kernel32.CloseHandle(h_job) 
        return False 
    return True 
 
def _enforce_cpu_affinity(core_limit): 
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
        result = kernel32.SetProcessAffinityMask(kernel32.GetCurrentProcess(), mask) 
        return result != 0 
    except Exception: 
        return False 
 
def enforce_resource_limits(): 
    _enforce_windows_memory_limit(MEMORY_LIMIT_BYTES) 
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
