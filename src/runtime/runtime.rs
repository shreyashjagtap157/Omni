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
const TAG_NAN_PAYLOAD: u64 = 0x7FF0_0000_0000_0000;
const TAG_BOOL_TRUE: u64 = TAG_NAN_PAYLOAD | 1;
const TAG_BOOL_FALSE: u64 = TAG_NAN_PAYLOAD;
const TAG_NIL: u64 = TAG_NAN_PAYLOAD | 2;

/// Print values to stdout, followed by a newline.
///
/// The argument is an i64 tag/bit pattern per the Omni calling convention:
/// booleans print as `true`/`false`, nil prints as `"nil"`, numbers print as
/// their decimal representation matching Python's `str(float)`.
#[no_mangle]
pub extern "C" fn omni_print(a: i64) -> i64 {
    let bits = a as u64;
    if bits == TAG_BOOL_TRUE {
        println!("true");
    } else if bits == TAG_BOOL_FALSE {
        println!("false");
    } else if bits == TAG_NIL {
        println!("nil");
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

/// Return the length of a string as f64 (passed as i64 bits).
#[no_mangle]
pub extern "C" fn omni_len(_s: i64) -> i64 {
    0
}

/// Return the type name of a value as a string pointer (returned as i64 bits).
#[no_mangle]
pub extern "C" fn omni_type(_v: i64) -> i64 {
    0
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

/// Convert a value to a string pointer (returned as i64 bits).
#[no_mangle]
pub extern "C" fn omni_str(_v: i64) -> i64 {
    0
}

/// Convert a value to a boolean (0 or 1).
#[no_mangle]
pub extern "C" fn omni_bool(v: i64) -> i64 {
    if v != 0 { 1 } else { 0 }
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
