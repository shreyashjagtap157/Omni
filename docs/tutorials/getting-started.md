# Getting Started with Omni

This tutorial will guide you through setting up your development environment and writing your first Omni programs.

## Prerequisites

Before you begin, ensure you have the following installed:

| Tool | Version | Purpose |
|------|---------|---------|
| Python 3.10+ | 3.10 or later | Running the reference interpreter |
| Rust 1.70+ | 1.70 or later | Building the native compiler |
| Cargo | 1.70+ | Rust package manager |

### Installing Python

```bash
# macOS (with Homebrew)
brew install python@3.10

# Ubuntu/Debian
sudo apt-get install python3.10

# Windows
# Download from https://www.python.org/downloads/
```

### Installing Rust

```bash
# All platforms
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Then follow the on-screen instructions
source $HOME/.cargo/env
```

Verify your installation:

```bash
python3 --version
rustc --version
cargo --version
```

## Setting Up the Project

### Method 1: Clone from GitHub

```bash
git clone https://github.com/shreyashjagtap157/Omni
cd Omni
```

### Method 2: Download Archive

Download and extract the latest release, then navigate into the directory.

## Running the Reference Interpreter

The reference interpreter provides specification-compliant semantics and is ideal for learning the language.

### Basic Usage

```bash
# Run a single source file
python3 src/interpreter/interpret.py path/to/file.omni

# Example: Create a simple program
echo '1 + 2 + 3' > hello.omni
python3 src/interpreter/interpret.py hello.omni
# Output: 6.0
```

### Interpreter Options

The interpreter currently accepts a single positional argument - the path to an Omni source file.

```bash
# Run a program
python3 src/interpreter/interpret.py example.omni

# Error handling
python3 src/interpreter/interpret.py nonexistent.omni
# Prints error message and exits with code 1
```

## Building the Native Compiler

The native compiler is written in Rust and uses Cranelift for code generation.

### Building

```bash
# Debug build (includes debug symbols, slower)
cargo build

# Release build (optimized, faster)
cargo build --release
```

### Running Tests

```bash
# Run all tests
cargo test

# Run with verbose output
cargo test -- --nocapture

# Run specific test module
cargo test --lib
```

### Compiler Output

When you compile an Omni program, the compiler produces an executable:

```bash
# Compile a program (future feature)
cargo run -- compile hello.omni -o hello
./hello
```

## Your First Omni Program

Create a file named `hello.omni` with the following content:

```omni
// Print a greeting
print("Hello, Omni!");
```

Run it with the interpreter:

```bash
python3 src/interpreter/interpret.py hello.omni
```

## Understanding the Project Layout

```
Omni/
├── README.md              # Project overview and quick start
├── src/
│   ├── interpreter/       # Reference interpreter (Python)
│   │   └── interpret.py
│   └── compiler/          # Native compiler (Rust)
│       ├── src/
│       │   ├── lib.rs     # Lexer, AST, type system
│       │   └── mir.rs     # Mid-level IR
│       └── tests/
│           └── conformance.rs
├── docs/
│   ├── spec.md            # Language specification
│   ├── status.md          # Current project status
│   ├── compiler-design.md # Compiler architecture
│   └── tutorials/
│       └── getting-started.md
└── Cargo.toml             # Rust package manifest
```

## Next Steps

After completing this tutorial:

1. Read the [Language Basics tutorial](./language-basics.md)
2. Study the [Language Specification](../spec.md)
3. Explore the [Compiler API](../api/compiler-api.md)

## Troubleshooting

### Common Issues

**Problem**: `python3: command not found`
**Solution**: Install Python 3.10+ or use `python` instead of `python3`

**Problem**: `rustc: command not found`
**Solution**: Install Rust using rustup or update your PATH

**Problem**: `ModuleNotFoundError: No module named 'tests'`
**Solution**: Run the interpreter from the project root directory

## Getting Help

- **Specification**: See `docs/spec.md` for formal language details
- **Compiler Design**: See `docs/compiler-design.md` for architecture
- **Examples**: Check the `examples/` directory for sample programs
- **Issues**: Report bugs at https://github.com/shreyashjagtap157/Omni/issues

---

*Welcome to the Omni programming language!