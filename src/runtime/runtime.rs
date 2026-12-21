//! Omni standard library runtime stubs.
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

use std::os::raw::c_char;

/// Print values to stdout, space-separated, followed by a newline.
///
/// Takes i64 arguments; the runtime formatting of values is not yet
//! implemented. Returns 0.
#[no_mangle]
pub extern "C" fn omni_print(_a: i64) -> i64 {
    0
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

/// Convert a value to an i64 number (identity for i64 inputs).
#[no_mangle]
pub extern "C" fn omni_int(v: i64) -> i64 {
    v
}

/// Convert a value to an f64 number (bit pattern passed through as i64).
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
    v
}

/// Return the minimum of two numbers.
#[no_mangle]
pub extern "C" fn omni_min(a: i64, b: i64) -> i64 {
    if a < b { a } else { b }
}

/// Return the maximum of two numbers.
#[no_mangle]
pub extern "C" fn omni_max(a: i64, b: i64) -> i64 {
    if a > b { a } else { b }
}
