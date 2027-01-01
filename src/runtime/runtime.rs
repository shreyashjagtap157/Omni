//! Omni standard library runtime.
//!
//! These functions implement the builtin runtime operations that compiled
//! Omni programs call via `Inst::Call` to symbols like `omni_print`,
//! `omni_len`, etc.
//!
//! Calling convention: every argument is i64 and the return value is i64.
//! Numbers are f64 bit patterns passed through i64 registers; booleans are
//! 0/1.
//!
//! NOTE: The compiler emits object files only -- there is no linker step in
//! the current pipeline, so these symbols are unresolved in the emitted .o
//! files. These stubs exist so that when a runtime is linked, the symbols
//! resolve to real implementations instead of silently returning `Const 0`.
//! Until then, compiled builtin calls behave as link-time stubs.

/// Tag constants (must match the compiler's NaN-boxing scheme in codegen.rs).
///
/// Layout of a NaN-boxed i64 value (little-endian bytes):
///   bytes 0-5: tag / payload
///   bytes 6-7: 0x7FF0 NaN tag (preserved for all tagged values)
///
/// Packed string: low byte 0x03, length in bits 8-15 (actual, uncapped),
/// up to 4 ASCII chars big-endian in bits 16-47 (bytes 2-5). Bytes 6-7 keep
/// the 0x7FF0 tag so `is_packed_string` never collides with character data.
/// 6-char type names ("number", "string") exceed the 4-char pack limit and
/// use dedicated sentinel tags instead.
const TAG_NAN_PAYLOAD: u64 = 0x7FF8_0000_0000_0000;
const TAG_BOOL_TRUE: u64 = TAG_NAN_PAYLOAD | 1;
const TAG_BOOL_FALSE: u64 = TAG_NAN_PAYLOAD | 0x10;
const TAG_NIL: u64 = TAG_NAN_PAYLOAD | 2;
const TAG_STRING: u64 = TAG_NAN_PAYLOAD | 3;
/// Sentinel for the type name `"number"` (6 chars, exceeds pack limit).
const TAG_TYPE_NUMBER: u64 = TAG_NAN_PAYLOAD | 4;
/// Sentinel for the type name `"string"` (6 chars, exceeds pack limit).
const TAG_TYPE_STRING: u64 = TAG_NAN_PAYLOAD | 5;
/// Heap-allocated array tag (index in lower 48 bits).
const TAG_ARRAY_PREFIX: u64 = 0x7FF1_0000_0000_0000;
/// Heap-allocated arbitrary-length string tag (index in lower 48 bits).
const TAG_HEAP_STRING: u64 = 0x7FF2_0000_0000_0000;
/// Maximum number of ASCII characters that fit in a packed string value.
const MAX_PACKED_CHARS: usize = 4;

static HEAP_STRINGS: OnceLock<Mutex<Vec<String>>> = OnceLock::new();

fn strings_lock() -> MutexGuard<'static, Vec<String>> {
    HEAP_STRINGS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("heap strings lock poisoned")
}

fn is_heap_string(bits: u64) -> bool {
    (bits & 0xFFFF_0000_0000_0000) == TAG_HEAP_STRING
}

fn get_heap_string(bits: u64) -> String {
    let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
    strings_lock()
        .get(idx)
        .cloned()
        .unwrap_or_default()
}

fn alloc_heap_string(s: String) -> i64 {
    let mut strs = strings_lock();
    let idx = strs.len() as u64;
    strs.push(s);
    (TAG_HEAP_STRING | idx) as i64
}

#[no_mangle]
pub extern "C" fn omni_str_concat(a: i64, b: i64) -> i64 {
    let sa = value_to_string(a as u64);
    let sb = value_to_string(b as u64);
    alloc_heap_string(format!("{sa}{sb}"))
}

#[no_mangle]
pub extern "C" fn omni_str_trim(s: i64) -> i64 {
    let text = value_to_string(s as u64);
    alloc_heap_string(text.trim().to_string())
}

#[no_mangle]
pub extern "C" fn omni_str_contains(haystack: i64, needle: i64) -> i64 {
    let h = value_to_string(haystack as u64);
    let n = value_to_string(needle as u64);
    let result = if h.contains(&n) {
        TAG_BOOL_TRUE as i64
    } else {
        TAG_BOOL_FALSE as i64
    };
    result
}

#[no_mangle]
pub extern "C" fn omni_str_slice(s: i64, start: i64, end: i64) -> i64 {
    let bits = s as u64;
    let st = f64::from_bits(start as u64) as usize;
    let en = f64::from_bits(end as u64) as usize;
    let sliced: String;
    if is_heap_string(bits) {
        let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
        let strs = strings_lock();
        let text = strs.get(idx).map(String::as_str).unwrap_or("");
        let st = st.min(text.len());
        let en = en.min(text.len());
        sliced = text.chars().skip(st).take(en.saturating_sub(st)).collect();
    } else {
        let text = value_to_string(bits);
        let st = st.min(text.len());
        let en = en.min(text.len());
        sliced = text.chars().skip(st).take(en.saturating_sub(st)).collect();
    }
    alloc_heap_string(sliced)
}

const TAG_MAP_PREFIX: u64 = 0x7FF3_0000_0000_0000;
static HEAP_MAPS: OnceLock<Mutex<Vec<HashMap<String, i64>>>> = OnceLock::new();

fn maps_lock() -> MutexGuard<'static, Vec<HashMap<String, i64>>> {
    HEAP_MAPS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("heap maps lock poisoned")
}

#[no_mangle]
pub extern "C" fn omni_map_new() -> i64 {
    let mut maps = maps_lock();
    let idx = maps.len() as u64;
    maps.push(HashMap::new());
    (TAG_MAP_PREFIX | idx) as i64
}

#[no_mangle]
pub extern "C" fn omni_map_set(m: i64, k: i64, v: i64) -> i64 {
    let bits = m as u64;
    if (bits & 0xFFFF_0000_0000_0000) == TAG_MAP_PREFIX {
        let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
        let key = value_to_string(k as u64);
        let mut maps = maps_lock();
        if let Some(map) = maps.get_mut(idx) {
            map.insert(key, v);
            return (map.len() as f64).to_bits() as i64;
        }
    }
    0
}

#[no_mangle]
pub extern "C" fn omni_map_get(m: i64, k: i64) -> i64 {
    let bits = m as u64;
    if (bits & 0xFFFF_0000_0000_0000) == TAG_MAP_PREFIX {
        let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
        let key = value_to_string(k as u64);
        let maps = maps_lock();
        if let Some(map) = maps.get(idx) {
            if let Some(&val) = map.get(&key) {
                return val;
            }
        }
    }
    TAG_NIL as i64
}

#[no_mangle]
pub extern "C" fn omni_file_write(path: i64, content: i64) -> i64 {
    let p = value_to_string(path as u64);
    let c = value_to_string(content as u64);
    if std::fs::write(&p, &c).is_ok() {
        TAG_BOOL_TRUE as i64
    } else {
        TAG_BOOL_FALSE as i64
    }
}

#[no_mangle]
pub extern "C" fn omni_file_read(path: i64) -> i64 {
    let p = value_to_string(path as u64);
    match std::fs::read_to_string(&p) {
        Ok(s) => alloc_heap_string(s),
        Err(_) => TAG_NIL as i64,
    }
}

#[no_mangle]
pub extern "C" fn omni_env_get(key: i64) -> i64 {
    let k = value_to_string(key as u64);
    match std::env::var(&k) {
        Ok(v) => alloc_heap_string(v),
        Err(_) => TAG_NIL as i64,
    }
}

#[no_mangle]
pub extern "C" fn omni_time_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0);
    ms.to_bits() as i64
}

#[no_mangle]
pub extern "C" fn omni_dir_list(path: i64) -> i64 {
    let p = value_to_string(path as u64);
    match std::fs::read_dir(&p) {
        Ok(entries) => {
            let names: Vec<String> = entries
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect();
            alloc_heap_string(names.join("\n"))
        }
        Err(_) => TAG_NIL as i64,
    }
}

#[no_mangle]
pub extern "C" fn omni_proc_run(cmd: i64) -> i64 {
    let c = value_to_string(cmd as u64);
    let mut parts = c.split_whitespace();
    let Some(prog) = parts.next() else {
        return TAG_NIL as i64;
    };
    match std::process::Command::new(prog).args(parts).status() {
        Ok(status) => (status.code().unwrap_or(-1) as f64).to_bits() as i64,
        Err(_) => TAG_NIL as i64,
    }
}

#[no_mangle]
pub extern "C" fn omni_env_args() -> i64 {
    let args: Vec<String> = std::env::args().collect();
    alloc_heap_string(args.join("\n"))
}

const TAG_SET_PREFIX: u64 = 0x7FF4_0000_0000_0000;
static HEAP_SETS: OnceLock<Mutex<Vec<std::collections::HashSet<String>>>> = OnceLock::new();

fn sets_lock() -> MutexGuard<'static, Vec<std::collections::HashSet<String>>> {
    HEAP_SETS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("heap sets lock poisoned")
}

#[no_mangle]
pub extern "C" fn omni_set_new() -> i64 {
    let mut sets = sets_lock();
    let idx = sets.len() as u64;
    sets.push(std::collections::HashSet::new());
    (TAG_SET_PREFIX | idx) as i64
}

#[no_mangle]
pub extern "C" fn omni_set_insert(s: i64, val: i64) -> i64 {
    let bits = s as u64;
    if (bits & 0xFFFF_0000_0000_0000) == TAG_SET_PREFIX {
        let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
        let item = value_to_string(val as u64);
        let mut sets = sets_lock();
        if let Some(set) = sets.get_mut(idx) {
            return if set.insert(item) {
                TAG_BOOL_TRUE as i64
            } else {
                TAG_BOOL_FALSE as i64
            };
        }
    }
    TAG_BOOL_FALSE as i64
}


#[no_mangle]
pub extern "C" fn omni_set_contains(s: i64, val: i64) -> i64 {
    let bits = s as u64;
    if (bits & 0xFFFF_0000_0000_0000) == TAG_SET_PREFIX {
        let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
        let item = value_to_string(val as u64);
        let sets = sets_lock();
        if let Some(set) = sets.get(idx) {
            return if set.contains(&item) {
                TAG_BOOL_TRUE as i64
            } else {
                TAG_BOOL_FALSE as i64
            };
        }
    }
    TAG_BOOL_FALSE as i64
}


static ATOMICS: OnceLock<Mutex<Vec<std::sync::atomic::AtomicI64>>> = OnceLock::new();

fn atomics_lock() -> MutexGuard<'static, Vec<std::sync::atomic::AtomicI64>> {
    ATOMICS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("atomics lock poisoned")
}

#[no_mangle]
pub extern "C" fn omni_atomic_new(init: i64) -> i64 {
    let mut atomics = atomics_lock();
    let idx = atomics.len() as f64;
    atomics.push(std::sync::atomic::AtomicI64::new(init));
    idx.to_bits() as i64
}

#[no_mangle]
pub extern "C" fn omni_atomic_load(handle: i64) -> i64 {
    let idx = f64::from_bits(handle as u64) as usize;
    let atomics = atomics_lock();
    atomics
        .get(idx)
        .map(|a| a.load(std::sync::atomic::Ordering::SeqCst))
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn omni_atomic_add(handle: i64, delta: i64) -> i64 {
    let idx = f64::from_bits(handle as u64) as usize;
    let atomics = atomics_lock();
    atomics
        .get(idx)
        .map(|a| a.fetch_add(delta, std::sync::atomic::Ordering::SeqCst))
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn omni_sleep_ms(ms: i64) -> i64 {
    let dur = f64::from_bits(ms as u64).max(0.0) as u64;
    std::thread::sleep(std::time::Duration::from_millis(dur));
    0
}

static TCP_STREAMS: OnceLock<Mutex<Vec<std::net::TcpStream>>> = OnceLock::new();

fn tcp_lock() -> MutexGuard<'static, Vec<std::net::TcpStream>> {
    TCP_STREAMS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("tcp streams lock poisoned")
}

#[no_mangle]
pub extern "C" fn omni_tcp_connect(host: i64, port: i64) -> i64 {
    let h = value_to_string(host as u64);
    let p = f64::from_bits(port as u64) as u16;
    match std::net::TcpStream::connect((h.as_str(), p)) {
        Ok(stream) => {
            let mut streams = tcp_lock();
            let id = streams.len() as f64;
            streams.push(stream);
            id.to_bits() as i64
        }
        Err(_) => TAG_NIL as i64,
    }
}

#[no_mangle]
pub extern "C" fn omni_tcp_send(sock: i64, data: i64) -> i64 {
    use std::io::Write;
    let idx = f64::from_bits(sock as u64) as usize;
    let payload = value_to_string(data as u64);
    let mut streams = tcp_lock();
    if let Some(s) = streams.get_mut(idx) {
        if s.write_all(payload.as_bytes()).is_ok() {
            return (payload.len() as f64).to_bits() as i64;
        }
    }
    TAG_NIL as i64
}

#[no_mangle]
pub extern "C" fn omni_tcp_recv(sock: i64) -> i64 {
    use std::io::Read;
    let idx = f64::from_bits(sock as u64) as usize;
    let mut buf = [0u8; 4096];
    let mut streams = tcp_lock();
    if let Some(s) = streams.get_mut(idx) {
        if let Ok(n) = s.read(&mut buf) {
            return alloc_heap_string(String::from_utf8_lossy(&buf[..n]).to_string());
        }
    }
    TAG_NIL as i64
}

fn value_to_string(bits: u64) -> String {
    if is_heap_string(bits) {
        get_heap_string(bits)
    } else if is_packed_string(bits) {
        string_chars(bits)
    } else if bits == TAG_BOOL_TRUE {
        "true".to_string()
    } else if bits == TAG_BOOL_FALSE {
        "false".to_string()
    } else if bits == TAG_NIL {
        "nil".to_string()
    } else {
        format_f64(f64::from_bits(bits))
    }
}

static HEAP_ARRAYS: OnceLock<Mutex<Vec<Vec<i64>>>> = OnceLock::new();

fn arrays_lock() -> MutexGuard<'static, Vec<Vec<i64>>> {
    HEAP_ARRAYS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("heap arrays lock poisoned")
}

#[no_mangle]
pub extern "C" fn omni_arr_new() -> i64 {
    let mut arrays = arrays_lock();
    let idx = arrays.len() as u64;
    arrays.push(Vec::new());
    (TAG_ARRAY_PREFIX | idx) as i64
}

#[no_mangle]
pub extern "C" fn omni_arr_push(arr: i64, val: i64) -> i64 {
    let bits = arr as u64;
    if is_heap_string(bits) {
        return (get_heap_string(bits).len() as f64).to_bits() as i64;
    }
    if (bits & 0xFFFF_0000_0000_0000) == TAG_ARRAY_PREFIX {
        let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
        let mut arrays = arrays_lock();
        if let Some(v) = arrays.get_mut(idx) {
            v.push(val);
            return (v.len() as f64).to_bits() as i64;
        }
    }
    0
}

#[no_mangle]
pub extern "C" fn omni_str_join(arr: i64, sep: i64) -> i64 {
    let bits = arr as u64;
    let separator = value_to_string(sep as u64);
    if (bits & 0xFFFF_0000_0000_0000) == TAG_ARRAY_PREFIX {
        let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
        let arrays = arrays_lock();
        if let Some(v) = arrays.get(idx) {
            let mut out = String::new();
            for (i, &val) in v.iter().enumerate() {
                if i > 0 {
                    out.push_str(&separator);
                }
                out.push_str(&value_to_string(val as u64));
            }
            drop(arrays);
            return alloc_heap_string(out);
        }
    }
    TAG_NIL as i64
}

#[no_mangle]
pub extern "C" fn omni_arr_get(arr: i64, index: i64) -> i64 {
    let bits = arr as u64;
    if is_heap_string(bits) {
        return (get_heap_string(bits).len() as f64).to_bits() as i64;
    }
    if (bits & 0xFFFF_0000_0000_0000) == TAG_ARRAY_PREFIX {
        let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
        let i = f64::from_bits(index as u64) as usize;
        let arrays = arrays_lock();
        if let Some(v) = arrays.get(idx) {
            if let Some(&val) = v.get(i) {
                return val;
            }
        }
    }
    TAG_NIL as i64
}

/// Print values to stdout, followed by a newline.
///
/// The argument is an i64 tag/bit pattern per the Omni calling convention:
/// booleans print as `true`/`false`, nil prints as `"nil"`, packed strings
/// print their text, and numbers print as their decimal representation
/// matching Python's `str(float)`.
#[no_mangle]
pub extern "C" fn omni_print(a: i64) -> i64 {
    let bits = a as u64;
    if bits == TAG_BOOL_TRUE {
        println!("true");
    } else if bits == TAG_BOOL_FALSE {
        println!("false");
    } else if bits == TAG_NIL {
        println!("nil");
    } else if bits == TAG_TYPE_NUMBER {
        println!("number");
    } else if bits == TAG_TYPE_STRING {
        println!("string");
    } else if is_heap_string(bits) {
        println!("{}", get_heap_string(bits));
    } else if is_packed_string(bits) {
        println!("{}", string_chars(bits));
    } else {
        let f = f64::from_bits(bits);
        println!("{}", format_f64(f));
    }
    0
}

/// Format an f64 like Python's `str(float)`: whole numbers show `.0`.
fn format_f64(f: f64) -> String {
    if f.is_finite() && f == f.trunc() {
        format!("{}.0", f.trunc())
    } else {
        format!("{}", f)
    }
}

/// Check whether `bits` encodes a packed string value.
fn is_packed_string(bits: u64) -> bool {
    (bits & 0x7FF8_0000_0000_00FF) == TAG_STRING
}

/// Extract the character count of a packed string value. Returns 0 if `bits`
/// is not a packed string.
fn string_len(bits: u64) -> usize {
    if !is_packed_string(bits) {
        return 0;
    }
    ((bits >> 8) & 0xFF) as usize
}

/// Unpack the ASCII characters of a packed string value. Returns an empty
/// string if `bits` is not a packed string.
fn string_chars(bits: u64) -> String {
    if !is_packed_string(bits) {
        return String::new();
    }
    let len = string_len(bits);
    let mut result = String::new();
    for i in 0..len.min(MAX_PACKED_CHARS) {
        let shift = 16 + 8 * i;
        let b = ((bits >> shift) & 0xFF) as u8;
        if b == 0 {
            break;
        }
        result.push(b as char);
    }
    result
}

/// Pack a short string into a NaN-boxed i64 value (runtime-side mirror of
/// the compiler's `pack_string`). Stores the *actual* character count in bits
/// 8-15 (uncapped) so `len` reports the true length even for strings longer
/// than `MAX_PACKED_CHARS`; only the first `MAX_PACKED_CHARS` ASCII chars are
/// packed into bits 16-47. Bytes 6-7 keep the `0x7FF0` tag intact.
fn pack_string_rust(text: &str) -> i64 {
    let bytes = text.as_bytes();
    let len = bytes.len() as u64; // actual length, uncapped (stored in bits 8-15)
    let mut data: u64 = 0;
    for (i, &b) in bytes.iter().take(MAX_PACKED_CHARS).enumerate() {
        data |= (b as u64) << (16 + 8 * i);
    }
    (TAG_STRING | (len << 8) | data) as i64
}

/// Return the length of a string as f64. Accepts packed-string values
/// per the NaN-boxed calling convention; returns 0 for non-strings.
#[no_mangle]
pub extern "C" fn omni_len(s: i64) -> i64 {
    let bits = s as u64;
    if is_heap_string(bits) {
        return (get_heap_string(bits).len() as f64).to_bits() as i64;
    }
    if (bits & 0xFFFF_0000_0000_0000) == TAG_ARRAY_PREFIX {
        let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
        let arrays = arrays_lock();
        let len = arrays.get(idx).map(|v| v.len()).unwrap_or(0);
        return (len as f64).to_bits() as i64;
    }
    (string_len(bits) as f64).to_bits() as i64
}

/// Return the type name of a value as a packed-string value carrying
/// `"number"`, `"bool"`, `"string"`, or `"nil"` (matching the interpreter's
/// `type` return values). `"number"` (6 chars) and `"string"` (6 chars)
/// exceed the 4-char pack limit, so they are returned as dedicated sentinel
/// tags that `print` recognizes. `print` recognizes both packed strings and
/// these sentinels.
#[no_mangle]
pub extern "C" fn omni_type(v: i64) -> i64 {
    let bits = v as u64;
    if bits == TAG_BOOL_TRUE || bits == TAG_BOOL_FALSE {
        pack_string_rust("bool")
    } else if bits == TAG_NIL {
        pack_string_rust("nil")
    } else if is_packed_string(bits) || is_heap_string(bits) {
        TAG_TYPE_STRING as i64
    } else {
        let f = f64::from_bits(bits);
        if f.is_finite() {
            TAG_TYPE_NUMBER as i64
        } else {
            TAG_TYPE_NUMBER as i64
        }
    }
}

/// Convert a value to an i64 number.
///
/// The argument is an f64 bit pattern passed as i64 (Omni calling convention).
/// Truncates toward zero to i64, then re-encodes as f64 bits, matching the
/// interpreter's `int`. Identity is wrong here: an f64 bit pattern is not an
/// i64 value.
#[no_mangle]
pub extern "C" fn omni_int(v: i64) -> i64 {
    let f = f64::from_bits(v as u64);
    (f.trunc() as i64 as f64).to_bits() as i64
}

/// Convert a value to an f64 number.
///
/// Non-literal arguments already hold f64 bit patterns (all Omni numbers are
/// f64), so this is the identity. Integer/boolean inputs would need type tags
/// to distinguish; they are deferred (see capability matrix). Literal args are
/// lowered inline by codegen and never reach this stub.
#[no_mangle]
pub extern "C" fn omni_float(v: i64) -> i64 {
    v
}

/// Convert a value to its string representation (matching the interpreter's
/// `str`). Returns a packed-string value carrying the text.
#[no_mangle]
pub extern "C" fn omni_str(v: i64) -> i64 {
    let bits = v as u64;
    let text: String = if is_packed_string(bits) {
        string_chars(bits)
    } else if bits == TAG_BOOL_TRUE {
        "true".to_string()
    } else if bits == TAG_BOOL_FALSE {
        "false".to_string()
    } else if bits == TAG_NIL {
        "nil".to_string()
    } else {
        let f = f64::from_bits(bits);
        format_f64(f)
    };
    if text.len() > MAX_PACKED_CHARS {
        alloc_heap_string(text)
    } else {
        pack_string_rust(&text)
    }
}

/// Convert a value to a boolean (0 or 1).
#[no_mangle]
pub extern "C" fn omni_bool(v: i64) -> i64 {
    if v != 0 { 1 } else { 0 }
}

/// Profiling runtime: per-basic-block execution counter.
///
/// `__omni_profile_block(block_hash)` is called at the entry of every
/// instrumented basic block (compiled with `--profile`). It increments a
/// per-block counter backed by a static hash map. `omni_profile_dump` prints
/// all counts to stdout and is intended to be called from a wrapper at program
/// exit. Zero overhead when `--profile` is not used (the call is never
/// emitted).
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

static PROFILE_COUNTS: OnceLock<Mutex<HashMap<u64, u64>>> = OnceLock::new();

fn profile_lock() -> MutexGuard<'static, HashMap<u64, u64>> {
    PROFILE_COUNTS
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .expect("profile counter lock poisoned")
}

/// Increment the execution counter for `block_hash`.
#[no_mangle]
pub extern "C" fn __omni_profile_block(block_hash: i64) -> i64 {
    let mut counts = profile_lock();
    *counts.entry(block_hash as u64).or_insert(0) += 1;
    0
}

/// Print all block execution counts as `hash: count` lines, one per block.
#[no_mangle]
pub extern "C" fn omni_profile_dump() -> i64 {
    let counts = profile_lock();
    let mut keys: Vec<u64> = counts.keys().copied().collect();
    keys.sort_unstable();
    for k in keys {
        println!("{k}: {}", counts[&k]);
    }
    0
}

/// Return the absolute value of a number (f64 bit pattern as i64).
#[no_mangle]
pub extern "C" fn omni_abs(v: i64) -> i64 {
    let f = f64::from_bits(v as u64);
    f.abs().to_bits() as i64
}

/// Return the minimum of two numbers.
#[no_mangle]
pub extern "C" fn omni_min(a: i64, b: i64) -> i64 {
    let fa = f64::from_bits(a as u64);
    let fb = f64::from_bits(b as u64);
    fa.min(fb).to_bits() as i64
}

/// Return the maximum of two numbers.
#[no_mangle]
pub extern "C" fn omni_max(a: i64, b: i64) -> i64 {
    let fa = f64::from_bits(a as u64);
    let fb = f64::from_bits(b as u64);
    fa.max(fb).to_bits() as i64
}

static MUTEXES: OnceLock<Mutex<Vec<std::sync::Arc<Mutex<i64>>>>> = OnceLock::new();

#[no_mangle]
pub extern "C" fn omni_mutex_new(initial: i64) -> i64 {
    let mut list = MUTEXES
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("mutex pool poisoned");
    let id = list.len() as f64;
    list.push(std::sync::Arc::new(Mutex::new(initial)));
    id.to_bits() as i64
}

#[no_mangle]
pub extern "C" fn omni_mutex_get(handle: i64) -> i64 {
    let idx = f64::from_bits(handle as u64) as usize;
    let list = MUTEXES
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("mutex pool poisoned");
    list.get(idx)
        .and_then(|m| m.lock().ok().map(|g| *g))
        .unwrap_or(TAG_NIL as i64)
}

#[no_mangle]
pub extern "C" fn omni_mutex_set(handle: i64, val: i64) -> i64 {
    let idx = f64::from_bits(handle as u64) as usize;
    let list = MUTEXES
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("mutex pool poisoned");
    if let Some(m) = list.get(idx) {
        if let Ok(mut g) = m.lock() {
            *g = val;
            return TAG_BOOL_TRUE as i64;
        }
    }
    TAG_BOOL_FALSE as i64
}


static UDP_SOCKETS: OnceLock<Mutex<Vec<std::net::UdpSocket>>> = OnceLock::new();

#[no_mangle]
pub extern "C" fn omni_udp_bind(addr: i64) -> i64 {
    let a = value_to_string(addr as u64);
    match std::net::UdpSocket::bind(&a) {
        Ok(sock) => {
            let mut list = UDP_SOCKETS
                .get_or_init(|| Mutex::new(Vec::new()))
                .lock()
                .expect("udp pool poisoned");
            let id = list.len() as f64;
            list.push(sock);
            id.to_bits() as i64
        }
        Err(_) => TAG_NIL as i64,
    }
}

static THREADS: OnceLock<Mutex<Vec<Option<std::thread::JoinHandle<i64>>>>> = OnceLock::new();

#[no_mangle]
pub extern "C" fn omni_thread_spawn(val: i64) -> i64 {
    let mut list = THREADS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("thread pool poisoned");
    let handle = std::thread::spawn(move || val);
    let id = list.len() as f64;
    list.push(Some(handle));
    id.to_bits() as i64
}

#[no_mangle]
pub extern "C" fn omni_thread_join(handle: i64) -> i64 {
    let idx = f64::from_bits(handle as u64) as usize;
    let join_handle = {
        let mut list = THREADS
            .get_or_init(|| Mutex::new(Vec::new()))
            .lock()
            .expect("thread pool poisoned");
        list.get_mut(idx).and_then(|slot| slot.take())
    };
    match join_handle {
        Some(h) => h.join().unwrap_or(TAG_NIL as i64),
        None => TAG_NIL as i64,
    }
}

#[no_mangle]
pub extern "C" fn omni_drop_array(arr: i64) -> i64 {
    let bits = arr as u64;
    if (bits & 0xFFFF_0000_0000_0000) == TAG_ARRAY_PREFIX {
        let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
        let mut arrays = arrays_lock();
        if let Some(v) = arrays.get_mut(idx) {
            v.clear();
            v.shrink_to_fit();
            return TAG_BOOL_TRUE as i64;
        }
    }
    TAG_BOOL_FALSE as i64
}


#[no_mangle]
pub extern "C" fn omni_drop_string(s: i64) -> i64 {
    let bits = s as u64;
    if is_heap_string(bits) {
        let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
        let mut strs = strings_lock();
        if let Some(st) = strs.get_mut(idx) {
            st.clear();
            st.shrink_to_fit();
            return TAG_BOOL_TRUE as i64;
        }
    }
    TAG_BOOL_FALSE as i64
}


const TAG_RESULT_OK: u64 = 0x7FF3_0000_0000_0000;
const TAG_RESULT_ERR: u64 = 0x7FF4_0000_0000_0000;

static RESULT_VALS: OnceLock<Mutex<Vec<i64>>> = OnceLock::new();

#[no_mangle]
pub extern "C" fn omni_ok(val: i64) -> i64 {
    let mut list = RESULT_VALS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("result pool poisoned");
    let idx = list.len() as u64;
    list.push(val);
    (TAG_RESULT_OK | idx) as i64
}

#[no_mangle]
pub extern "C" fn omni_err(val: i64) -> i64 {
    let mut list = RESULT_VALS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("result pool poisoned");
    let idx = list.len() as u64;
    list.push(val);
    (TAG_RESULT_ERR | idx) as i64
}

#[no_mangle]
pub extern "C" fn omni_is_ok(res: i64) -> i64 {
    if ((res as u64) & 0xFFFF_0000_0000_0000) == TAG_RESULT_OK {
        TAG_BOOL_TRUE as i64
    } else {
        TAG_BOOL_FALSE as i64
    }
}

#[no_mangle]
pub extern "C" fn omni_unwrap(res: i64) -> i64 {
    let bits = res as u64;
    let tag = bits & 0xFFFF_0000_0000_0000;
    if tag == TAG_RESULT_OK || tag == TAG_RESULT_ERR {
        let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
        let list = RESULT_VALS
            .get_or_init(|| Mutex::new(Vec::new()))
            .lock()
            .expect("result pool poisoned");
        return list.get(idx).copied().unwrap_or(TAG_NIL as i64);
    }
    TAG_NIL as i64
}

type ChannelPair = (
    std::sync::mpsc::Sender<i64>,
    Mutex<std::sync::mpsc::Receiver<i64>>,
);
static CHANNELS: OnceLock<Mutex<Vec<ChannelPair>>> = OnceLock::new();

#[no_mangle]
pub extern "C" fn omni_channel_new() -> i64 {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut list = CHANNELS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("channel pool poisoned");
    let id = list.len() as f64;
    list.push((tx, Mutex::new(rx)));
    id.to_bits() as i64
}

#[no_mangle]
pub extern "C" fn omni_channel_send(handle: i64, val: i64) -> i64 {
    let idx = f64::from_bits(handle as u64) as usize;
    let list = CHANNELS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("channel pool poisoned");
    if let Some((tx, _)) = list.get(idx) {
        if tx.send(val).is_ok() {
            return TAG_BOOL_TRUE as i64;
        }
    }
    TAG_BOOL_FALSE as i64
}

#[no_mangle]
pub extern "C" fn omni_channel_recv(handle: i64) -> i64 {
    let idx = f64::from_bits(handle as u64) as usize;
    let list = CHANNELS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("channel pool poisoned");
    if let Some((_, rx)) = list.get(idx) {
        if let Ok(guard) = rx.lock() {
            if let Ok(v) = guard.recv() {
                return v;
            }
        }
    }
    TAG_NIL as i64
}

/// Tag for StringBuilder heap objects.
const TAG_STRING_BUILDER: u64 = 0x7FF4_0000_0000_0000;

/// StringBuilder heap storage: each entry is a String being built.
static STRING_BUILDERS: OnceLock<Mutex<Vec<String>>> = OnceLock::new();

fn string_builders_lock() -> MutexGuard<'static, Vec<String>> {
    STRING_BUILDERS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("string builders lock poisoned")
}

/// Check if a value is a StringBuilder.
fn is_string_builder(bits: u64) -> bool {
    (bits & 0xFFFF_0000_0000_0000) == TAG_STRING_BUILDER
}

/// Get the StringBuilder's inner String.
fn get_string_builder(bits: u64) -> String {
    let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
    string_builders_lock()
        .get(idx)
        .cloned()
        .unwrap_or_default()
}

/// Get a mutable reference to a StringBuilder's inner String.
fn get_string_builder_mut(bits: u64) -> Option<String> {
    let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
    string_builders_lock().get_mut(idx).cloned()
}

/// Create a new empty StringBuilder.
#[no_mangle]
pub extern "C" fn omni_string_builder_new() -> i64 {
    let mut builders = string_builders_lock();
    let idx = builders.len() as u64;
    builders.push(String::new());
    (TAG_STRING_BUILDER | idx) as i64
}

/// Append a string value to a StringBuilder.
#[no_mangle]
pub extern "C" fn omni_string_builder_append(builder: i64, value: i64) -> i64 {
    let bits = value as u64;
    let text = value_to_string(bits);
    let mut builders = string_builders_lock();
    let idx = (builder as u64 & 0x0000_FFFF_FFFF_FFFF) as usize;
    if let Some(builder_str) = builders.get_mut(idx as usize) {
        builder_str.push_str(&text);
    }
    builder
}

/// Finalize a StringBuilder and return the resulting string as a heap string.
#[no_mangle]
pub extern "C" fn omni_string_builder_to_string(builder: i64) -> i64 {
    let idx = (builder as u64 & 0x0000_FFFF_FFFF_FFFF) as usize;
    let mut builders = string_builders_lock();
    if let Some(s) = builders.get_mut(idx) {
        let text = std::mem::take(s);
        return alloc_heap_string(text);
    }
    alloc_heap_string(String::new())
}

static ITERATORS: OnceLock<Mutex<Vec<(Vec<i64>, usize)>>> = OnceLock::new();

#[no_mangle]
pub extern "C" fn omni_iter_new(arr: i64) -> i64 {
    let bits = arr as u64;
    let items = if (bits & 0xFFFF_0000_0000_0000) == TAG_ARRAY_PREFIX {
        let idx = (bits & 0x0000_FFFF_FFFF_FFFF) as usize;
        arrays_lock().get(idx).cloned().unwrap_or_default()
    } else {
        Vec::new()
    };
    let mut iters = ITERATORS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("iterator pool poisoned");
    let id = iters.len() as f64;
    iters.push((items, 0));
    id.to_bits() as i64
}

#[no_mangle]
pub extern "C" fn omni_iter_next(handle: i64) -> i64 {
    let idx = f64::from_bits(handle as u64) as usize;
    let mut iters = ITERATORS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("iterator pool poisoned");
    if let Some((items, pos)) = iters.get_mut(idx) {
        if *pos < items.len() {
            let v = items[*pos];
            *pos += 1;
            return v;
        }
    }
    TAG_NIL as i64
}
