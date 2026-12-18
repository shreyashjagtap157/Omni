# Omni Programming Language

A general-purpose programming language and toolchain designed for safety-critical applications.

[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Status](https://img.shields.io/badge/status-Stage%20A-yellow.svg)]()

## Overview

Omni is a statically-typed language with a focus on memory safety, type safety, and deterministic execution. It is suitable for:

- Safety-critical systems
- Aerospace and defense applications
- Enterprise software
- General-purpose development

## Project Structure

```
Omni/
├── docs/                    # Documentation
│   ├── omni-perpetual-goal.md   # Project charter
│   ├── spec.md                   # Language specification
│   ├── requirements-register.md  # Requirements traceability
│   ├── compiler-design.md        # Compiler architecture
│   ├── threat-model.md           # Security analysis
│   ├── tcb-inventory.md          # Trusted computing base
│   ├── bootstrap-research.md     # Bootstrap language selection
│   ├── status.md                 # Project status
│   ├── decisions/                # Decision records
│   └── evidence/                 # Verification evidence
├── src/
│   ├── interpret.py              # Reference interpreter
│   └── compiler/                 # Rust compiler
│       ├── src/
│       │   ├── lib.rs            # Lexer, parser, type checker
│       │   └── mir.rs            # Mid-level IR
│       ├── Cargo.toml
│       └── tests/
│           └── conformance.rs    # Conformance tests
└── target/                       # Build artifacts (generated)
```

## Current Status

**Stage A - Working Core** (In Progress)

✅ Language specification (v1.0.0-alpha)
✅ Reference interpreter (Python)
✅ Compiler framework (Rust):
  - Lexer: Complete (29 token types)
  - Parser: Complete
  - Type checker: Complete
  - MIR: Complete
✅ All unit tests passing

## Building

### Requirements

- Python 3.10+ (for reference interpreter)
- Rust 1.70+ (for compiler)
- Cargo package manager

### Reference Interpreter

```bash
cd Omni
python3 src/interpret.py --help
```

### Rust Compiler

```bash
cd Omni/src/compiler
cargo build
cargo test
```

### Running Tests

```bash
# Rust compiler tests
cargo test

# Python interpreter tests
python3 -m pytest tests/  # When tests are added
```

## Language Features

### Basic Syntax

```omni
// Variable declaration with type inference
let x = 42.0;

// Mutable variable
let mut y = 10;

// Function definition
fn add(a: f64, b: f64) -> f64 {
    return a + b;
}

// Control flow
if x < 100 {
    y = y + 1;
} else {
    y = y - 1;
}
```

## Stage Milestones

| Stage | Status | Description |
|-------|--------|-------------|
| Genesis | ✅ | Project initialization |
| A | 🔄 | Working core language |
| B | ⏳ | Production platform |
| C | ⏳ | Self-hosting & compiler trust |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for development guidelines.

## License

MIT License - see [LICENSE](LICENSE) for details.

---

*This project implements the requirements from omni-perpetual-goal.md*