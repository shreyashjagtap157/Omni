# Standard Library Documentation

*This documentation is planned for a future release. The standard library has not yet been implemented.*

## Status

The Omni standard library is planned for **Stage B** of the compiler development. This document outlines the planned design and will be updated as implementation progresses.

## Current Status

| Component | Status |
|-----------|--------|
| Core Prelude | Planned |
| Math Functions | Planned |
| String Utilities | Planned |
| Collection Types | Planned |
| I/O Operations | Planned |
| Concurrency | Planned |

## Planned Architecture

The standard library will be delivered as:

1. **Built-in Prelude** - Core types and utilities always available
2. **Module System** - Importable collections via `use` statements
3. **Core Library** - Essential functions for the language
4. **Stdio Module** - File and console I/O
5. **Collection Module** - Vec, Map, Set types with methods

## Planned Prelude Elements

### Built-in Functions

| Function | Signature | Description |
|----------|-----------|-------------|
| `print` | `fn print(str) -> ()` | Output to stdout |
| `read` | `fn read() -> str` | Read from stdin |
| `exit` | `fn exit(int) -> !` | Exit program |

### Type Traits

| Trait | Purpose |
|-------|---------|
| `Debug` | Debug formatting |
| `Display` | User-facing formatting |
| `Clone` | Value duplication |
| `Copy` | Bitwise copy (trivial types) |
| `Drop` | Cleanup on scope exit |
| `PartialEq` | Equality comparison |
| `Eq` | Total equality |
| `Hash` | Hashable types |
| `Ord` | Total ordering |

## Planned Modules

### `std::io` - Input/Output

```omni
mod std::io {
    pub fn print(value: str) -> ();
    pub fn println(value: str) -> ();
    pub fn read_line() -> str?;
    pub fn open(path: str) -> File?;
}
```

### `std::math` - Mathematical Functions

```omni
mod std::math {
    pub const PI: f64 = 3.14159...;
    pub const E: f64 = 2.71828...;
    
    pub fn abs(x: f64) -> f64;
    pub fn sqrt(x: f64) -> f64;
    pub fn pow(x: f64, y: f64) -> f64;
    pub fn sin(x: f64) -> f64;
    pub fn cos(x: f64) -> f64;
    pub fn rand() -> f64;
}
```

### `std::collections` - Collection Types

```omni
mod std::collections {
    pub struct Vec<T> { ... }
    pub struct Map<K, V> { ... }
    pub struct Set<T> { ... }
    pub struct String { ... }
    
    impl<T> Vec<T> {
        pub fn new() -> Self;
        pub fn push(&mut self, item: T) -> ();
        pub fn pop(&mut self) -> Option<T>;
        pub fn len(&self) -> usize;
        pub fn is_empty(&self) -> bool;
    }
}
```

## Implementation Plan

### Phase 1: Core Prelude (Stage B)

- Basic types and traits
- Print utilities
- Panicking utilities

### Phase 2: Math and I/O (Stage B)

- Mathematical functions
- Standard input/output
- File operations

### Phase 3: Collections (Stage B)

- Generic Vec, Map, Set
- String manipulation
- Iterator trait

### Phase 4: Extensions (Stage C)

- Concurrency primitives
- Collections extensions
- Serialization format support

## Design Principles

### Safety First

All standard library functions will be memory-safe and panic-free in safe code where possible.

### Zero-Cost Abstractions

High-level APIs will compile to efficient code with no runtime overhead.

### Consistent ergonomics

APIs follow Rust-inspired conventions where applicable.

---

*This page will be updated with actual API documentation as the standard library is implemented.*