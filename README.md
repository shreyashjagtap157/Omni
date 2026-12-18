# Omni Programming Language

A general-purpose programming language designed for safety-critical applications.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Status: Alpha](https://img.shields.io/badge/Stage-A--In%20Progress-blue)]()

## Overview

Omni is a statically-typed programming language with a focus on **safety**, **correctness**, and **reproducibility**. It is designed for use in safety-critical contexts where memory safety, type safety, and deterministic behavior are paramount.

### Key Features

- **Memory Safety**: No null pointers, no use-after-free, no buffer overflows, no data races
- **Modern Type System**: Statically typed with type inference, generics, and trait bounds
- **Ownership Model**: Inspired by Rust's ownership system for compile-time memory safety
- **Safety-Critical Design**: Defined overflow behavior, IEEE 754 compliance, panic-on-error semantics
- **Reproducible Builds**: Deterministic output, pinned toolchain versions

## Project Structure

```
Omni/
├── README.md                 # This file
├── LICENSE                   # MIT License (pending confirmation)
├── Cargo.toml                # Rust workspace configuration
├── src/
│   ├── interpreter/          # Reference interpreter (Python)
│   │   └── interpret.py
│   └── compiler/             # Native compiler (Rust)
│       ├── src/
│       │   ├── lib.rs        # Lexer, AST, Type Checker
│       │   └── mir.rs        # Mid-level IR
│       └── tests/
│           └── conformance.rs
├── docs/
│   ├── spec.md               # Language specification
│   ├── status.md             # Project status and milestones
│   ├── compiler-design.md    # Compiler architecture
│   ├── requirements-register.md
│   ├── threat-model.md
│   ├── tcb-inventory.md
│   └── decisions/            # Decision records
└── docs/tutorials/           # Tutorials (this directory)
    ├── getting-started.md
    └── language-basics.md
└── docs/api/                 # API reference (this directory)
    ├── compiler-api.md
    └── standard-library.md   # Planned
```

## Current Status

**Stage**: Project Genesis - In Progress  
**Version**: 1.0.0-alpha  
**Last Updated**: 2026-12-18

### Milestone Progress

| Milestone | Status | Completion |
|-----------|--------|------------|
| Language Specification | Complete | Language spec finalized (docs/spec.md) |
| Reference Interpreter | Complete | Python implementation passes conformance tests |
| Compiler Framework | Complete | Rust implementation with lexer, parser, type checker |
| MIR Implementation | Complete | Mid-level IR for code generation pipeline |
| Code Generation | Pending | Cranelift integration in progress |
| Standard Library | Planned | Not yet implemented |

### Completed Features

- Lexer with full token support
- Parser for expression statements and control flow
- AST representation with typed nodes
- Type checker with error reporting
- MIR (Mid-level IR) with three-address code
- Conformance test suite
- Cross-platform compatibility

## Building the Interpreter

The reference interpreter is written in Python and provides specification-compliant semantics.

### Prerequisites

- Python 3.10 or later
- No external dependencies required

### Running the Interpreter

```bash
# Run a single source file
python3 src/interpreter/interpret.py path/to/file.omni

# Example
python3 src/interpreter/interpret.py examples/hello.omni
```

### Interpreter Components

The interpreter consists of four main phases:

1. **Lexical Analysis** (`Lexer`): Tokenizes source code
2. **Parsing** (`Parser`): Builds AST from tokens
3. **Evaluation** (`Interpreter`): Evaluates AST to produce values

## Building the Compiler

The native compiler is written in Rust and uses Cranelift for code generation.

### Prerequisites

- Rust 1.70+ (use `rustup` for installation)
- Cargo package manager
- Cranelift codegen library (dependency)

### Building from Source

```bash
# Clone the repository
git clone https://github.com/shreyashjagtap157/Omni
cd Omni

# Build the compiler
cargo build --release

# For development (with debug symbols)
cargo build

# Run tests
cargo test

# Run specific tests
cargo test --test conformance
```

### Compiler Architecture

The compiler follows a multi-pass architecture:

```
Source → Lexer → Parser → AST → 
  Type Checker → Typed AST → 
    MIR (Mid-level IR) → 
      LIR (Low-level IR) → 
        Code Generator → Machine Code
```

### Compiler Components

| Component | File | Purpose |
|-----------|------|---------|
| `Token` | `lib.rs` | Token definitions |
| `Lexer` | `lib.rs` | Source-to-token translation |
| `Expr` | `lib.rs` | Expression AST nodes |
| `Stmt` | `lib.rs` | Statement AST nodes |
| `Type` | `lib.rs` | Type representation |
| `TypeChecker` | `lib.rs` | Type inference and checking |
| `MirBuilder` | `mir.rs` | AST-to-MIR translation |
| `Inst` | `mir.rs` | MIR instruction set |

### Build Profiles

```bash
# Development build (debug, slower, includes debug info)
cargo build

# Release build (optimized, LTO enabled)
cargo build --release

# Run with debug symbols
cargo test -- --nocapture

# Generate documentation
cargo doc --open
```

## Language Quick Reference

### Basic Syntax

```omni
// Variable declaration with type inference
let x = 42.0;

// Explicit typing
let y: i32 = 100;

// Functions
fn add(a: f64, b: f64) -> f64 {
    return a + b;
}

// Control flow
if x > 0 {
    return x;
} else {
    return -x;
}

// Loops
loop {
    // infinite loop, use break to exit
    break;
}

while x < 100 {
    x = x + 1;
}

for i in 0..10 {
    print(i);
}
```

### Types

| Type | Size | Description |
|------|------|-------------|
| `i8`, `i16`, `i32`, `i64`, `i128`, `isize` | Platform-dependent | Signed integers |
| `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | Platform-dependent | Unsigned integers |
| `f32`, `f64` | IEEE 754 | Floating-point |
| `bool` | 1 byte | Boolean (`true`/`false`) |
| `char` | 4 bytes | Unicode scalar value |
| `str` | Dynamic | String slice |
| `()` | 0 bytes | Unit / void type |

## Development Setup

### Running Tests

```bash
# Interpreter tests (Python)
python3 -m pytest src/interpreter/

# Compiler tests (Rust)
cargo test

# Run all tests in parallel
cargo test --workspace
```

### Code Structure

The compiler is organized as a crate with clear separation:

- **Lexer** (`src/compiler/src/lib.rs`): Token definitions and scanning
- **Parser**: (to be implemented) AST construction
- **Type Checker** (`src/compiler/src/lib.rs`): Type inference and checking
- **MIR** (`src/compiler/src/mir.rs`): Mid-level IR for optimization and codegen

### Adding New Features

1. Update `docs/spec.md` with language changes
2. Implement in `src/interpreter/interpret.py` first
3. Add conformance tests to `src/compiler/tests/conformance.rs`
4. Implement in Rust compiler
5. Add decision record to `docs/decisions/`

## Contributing

We welcome contributions! Please read our contributing guidelines:

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests for new functionality
5. Ensure all tests pass
6. Submit a pull request

### Development Guidelines

- Follow the existing code style
- Add documentation for new public items
- Update the specification when adding features
- Run the full test suite before submitting

## Roadmap

### Stage A (Current) - Working Core

- [x] Language specification
- [x] Reference interpreter
- [x] Compiler framework
- [x] Type checker implementation
- [x] MIR implementation
- [ ] Cranelift backend integration
- [ ] Object file emission

### Stage B - Production Platform

- [ ] Full standard library
- [ ] Optimized code generation
- [ ] Debug information (DWARF)
- [ ] Profiling support
- [ ] Package manager integration

### Stage C - Self-hosting

- [ ] Compiler written in Omni
- [ ] Cross-compilation support
- [ ] Bootstrap verification
- [ ] Compiler-as-library API
- [ ] IDE tooling (LSP)

## Documentation

- [Language Specification](docs/spec.md) - Formal language grammar and semantics
- [Compiler Design](docs/compiler-design.md) - Architecture and implementation plan
- [Project Status](docs/status.md) - Current milestones and progress
- [Getting Started Tutorial](docs/tutorials/getting-started.md) - Learn Omni
- [Language Basics](docs/tutorials/language-basics.md) - Core concepts

## Security

Omni is designed with security in mind:

- No undefined behavior from type errors
- Memory safety guaranteed at compile time
- Exhaustive pattern matching prevents runtime errors
- Defined behavior for all edge cases

See `docs/threat-model.md` for our security analysis.

## License

MIT License (pending owner confirmation - see docs/status.md for current license status).

## Contact

- GitHub: https://github.com/shreyashjagtap157/Omni
- Maintainer: Project owner

---

*This project is in alpha state. APIs and language features may change without notice.*