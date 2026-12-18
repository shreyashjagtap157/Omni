# Compiler Development Guide

This guide provides detailed information for developers who want to contribute to or extend the Omni compiler. It covers the compiler architecture, implementation details, and development workflow.

## Table of Contents

1. [Architecture Overview](#architecture-overview)
2. [Compiler Passes](#compiler-passes)
3. [Component Reference](#component-reference)
4. [Adding a New Feature](#adding-a-new-feature)
5. [Testing Your Changes](#testing-your-changes)
6. [Code Style Guidelines](#code-style-guidelines)

## Architecture Overview

The Omni compiler follows a multi-pass architecture, transforming source code through several intermediate representations before producing machine code.

### Compilation Pipeline

```
Source Code
    ↓
[Lexer] → Token Stream
    ↓
[Parser] → Abstract Syntax Tree (AST)
    ↓
[Type Checker] → Typed AST + Type Environment
    ↓
[MIR Builder] → Mid-level IR (SSA form)
    ↓
[MIR Optimizations] → Optimized MIR
    ↓
[LIR Lowering] → Low-level IR (register-based)
    ↓
[Instruction Selection] → Target-specific instructions
    ↓
[Code Generation] → Machine code
    ↓
Object File / Executable
```

### Key Design Principles

1. **Correctness First**: The compiler is designed to faithfully implement the language specification
2. **Separation of Concerns**: Each pass handles a distinct phase of compilation
3. **Diagnostic Quality**: Clear error messages with source locations
4. **Differential Testing**: Compare interpreter output with compiler output
5. **Reproducibility**: Deterministic builds with pinned tool versions

## Compiler Passes

### Pass 1: Lexical Analysis

The lexer converts source text into a stream of tokens with location information.

**Implementation**: `src/compiler/src/lib.rs` → `Lexer` struct

**Key Types**:

```rust
pub enum Token {
    // Literals
    Number(f64),
    Boolean(bool),
    String(String),
    Char(char),
    
    // Identifiers and keywords
    Identifier(String),
    Keyword(String),
    
    // Operators...
}

pub struct TokenWithLoc {
    pub token: Token,
    pub location: Location,
}

pub struct Location {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}
```

**Adding New Tokens**:
1. Add to the `Token` enum
2. Add keyword mapping in `keyword_or_identifier`
3. Update scanner in `scan_token` if needed

### Pass 2: Parsing

(To be implemented - parser skeleton defined in lib.rs)

The parser builds an AST from the token stream using recursive descent parsing.

**AST Types**:

```rust
pub enum Expr {
    Number(f64),
    Boolean(bool),
    String(String),
    Char(char),
    Nil,
    Variable(String),
    Unary { op: Token, expr: Box<Expr> },
    Binary { left: Box<Expr>, op: Token, right: Box<Expr> },
    If { condition: Box<Expr>, then_branch: Box<Expr>, else_branch: Option<Box<Expr>> },
    Loop { body: Box<Expr> },
    Block(Vec<Stmt>),
}

pub enum Stmt {
    Let { name: String, ty: Option<Type>, initializer: Option<Expr> },
    Expr(Expr),
    Return(Option<Expr>),
    Block(Vec<Stmt>),
    If { condition: Expr, then_branch: Vec<Stmt>, else_branch: Option<Vec<Stmt>> },
}
```

### Pass 3: Type Checking

The type checker performs Hindley-Milner style type inference and checking.

**Implementation**: `src/compiler/src/lib.rs` → `TypeChecker` struct

```rust
pub struct TypeChecker {
    types: Vec<(String, Type)>,  // Variable bindings
    errors: Vec<TypeError>,
}

pub enum Type {
    // Numeric types
    I8, I16, I32, I64, I128, Isize,
    U8, U16, U32, U64, U128, Usize,
    F32, F64,
    // Other types
    Bool, Char, String, Nil, Any,
    // Generic types
    Named(String, Vec<Type>),
    // Function pointer
    Function(Vec<Type>, Box<Type>),
    // Pointer/Reference
    Reference(Box<Type>, bool), // bool = mutable
    // Never type
    Never,
    // Unknown type (for inference)
    Unknown,
}
```

**Type Checking Algorithm**:
1. Type expressions and collect constraints
2. Unify types using Hindley-Milner unification
3. Report errors with precise locations

### Pass 4: MIR Construction

The MIR builder translates typed AST into three-address code.

**Implementation**: `src/compiler/src/mir.rs` → `MirBuilder` struct

**Key Types**:

```rust
pub enum Inst {
    // Arithmetic
    Add { dst: Value, lhs: Value, rhs: Value },
    Sub { dst: Value, lhs: Value, rhs: Value },
    Mul { dst: Value, lhs: Value, rhs: Value },
    Div { dst: Value, lhs: Value, rhs: Value },
    
    // Comparisons
    Eq { dst: Value, lhs: Value, rhs: Value },
    Lt { dst: Value, lhs: Value, rhs: Value },
    // ...
}

pub enum Value {
    Immediate(Immediate),
    Register(usize),
    Stack(i32),
}

pub struct MirModule {
    pub blocks: HashMap<String, Block>,
    pub entry: String,
    pub globals: Vec<(String, Type)>,
}
```

**MIR Invariants**:
- Each instruction has at most three operands
- Uses SSA form for registers
- Basic blocks have single predecessors (initially)

### Pass 5: MIR Optimization

(Placeholder for Stage B implementation)

Planned optimizations:
- Dead code elimination
- Constant folding
- Copy propagation
- Common subexpression elimination

### Pass 6: LIR Lowering

(To be implemented)

Lower MIR to low-level IR:
- Register allocation
- Instruction selection
- Spill code insertion

### Pass 7: Code Generation

(To be implemented)

Generate machine code via Cranelift:
- Function prologue/epilogue
- Stack frame management
- Register save/restore

## Component Reference

### Module Structure

```
src/compiler/
├── Cargo.toml              # Package manifest and dependencies
└── src/
    ├── lib.rs              # Main compiler library
    │   ├── Token definitions
    │   ├── Lexer implementation
    │   ├── AST types
    │   └── Type checker
    └── mir.rs              # MIR representation and builder
```

### Library API

The compiler exposes a public API for embedding and tooling:

```rust
// Lexer
pub struct Lexer {
    pub fn new(source: String) -> Self
    pub fn lex(&mut self) -> Vec<TokenWithLoc>
}

// Type Checker
pub struct TypeChecker {
    pub fn new() -> Self
    pub fn check_statement(&mut self, stmt: &Stmt) -> Option<Type>
    pub fn check_expr(&mut self, expr: &Expr) -> Type
    pub fn errors(&self) -> &[TypeError]
    pub fn has_errors(&self) -> bool
}

// MIR Builder
pub struct MirBuilder {
    pub fn new() -> Self
    pub fn build(self, stmts: &[Stmt]) -> Result<MirModule, String>
}
```

### Error Handling

The compiler uses a structured error approach:

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct TypeError {
    pub message: String,
    pub location: Location,
}
```

All errors include:
- A descriptive message
- Source location (line and column)
- Context for the error

### Diagnostic Format

Compile-time errors are formatted as:

```
error: <message>
  ┌─ <file>:<line>:<column>
  │
<lline> │ <source line>
  │      <pointer to error location>
```

## Adding a New Feature

### Step 1: Update the Specification

Update `docs/spec.md` with the formal language change:

```markdown
## X.X New Feature

### Syntax

```
Feature       ::= ...
```

### Semantics

Description of how the feature should behave.
```

### Step 2: Implement in the Interpreter

The reference interpreter (`src/interpreter/interpret.py`) serves as the semantic specification:

1. Add token types if needed
2. Add parsing logic
3. Implement semantics
4. Verify behavior matches specification

### Step 3: Add Conformance Tests

Add tests to `src/compiler/tests/conformance.rs`:

```rust
#[test]
fn test_new_feature() {
    // Test the expected behavior
    assert_eq!(expected, actual);
}
```

### Step 4: Implement in the Compiler

1. Add AST node types if needed (`lib.rs`)
2. Implement parsing logic
3. Add type checking rules
4. Update MIR builder if needed

### Step 5: Verify Equivalence

Run differential testing to ensure the compiler produces equivalent results to the interpreter.

## Testing Your Changes

### Running Tests

```bash
# Run all tests
cargo test

# Run with verbose output
cargo test -- --nocapture

# Run specific test
cargo test test_arithmetic_add

# Run tests in parallel (default)
cargo test -- --test-threads=4

# Run tests sequentially
cargo test -- --test-threads=1
```

### Running the Interpreter

```bash
# Run a single program
python3 src/interpreter/interpret.py path/to/file.omni

# Example test file
echo 'fn main() { return 1 + 2 + 3; }' > test.omni
python3 src/interpreter/interpret.py test.omni
```

### Differential Testing

Compare interpreter and compiler output:

```python
# interpreter output
interpreter_result = run_interpreter("test.omni")

# compiler output (after implementation)
compiler_result = run_compiler("test.omni")

assert interpreter_result == compiler_result
```

### Test Coverage Goals

For each feature, ensure you have:
- Positive tests (valid code that should compile)
- Negative tests (invalid code that should error)
- Edge case tests (boundary conditions)
- Error message quality tests

## Code Style Guidelines

### Rust Style

Follow Rust conventions:

1. **Naming**:
   - Types: `CamelCase` (e.g., `TypeChecker`, `MirModule`)
   - Functions and variables: `snake_case` (e.g., `check_expr`, `entry_block`)
   - Constants: `SCREAMING_SNAKE_CASE`

2. **Documentation**:
   ```rust
   /// Brief description of what this does.
   ///
   /// Longer description if needed, explaining
   /// parameters, returns, and side effects.
   pub fn example(arg: String) -> bool {
       // Implementation
   }
   ```

3. **Error Handling**:
   Use `Result<T, E>` for recoverable errors:
   ```rust
   pub fn build(self, stmts: &[Stmt]) -> Result<MirModule, String> {
       // ...
       if error_condition {
           return Err("Error message".to_string());
       }
       // ...
   }
   ```

4. **Comments**:
   Use `//` for implementation comments
   Use `///` for item documentation
   Avoid redundant comments

### Python Style (Interpreter)

Follow PEP 8 for the reference interpreter:

```python
class Interpreter:
    """Evaluates expressions in the Omni language."""

    def interpret(self, expr: Expr) -> Value:
        """Interpret the AST and return a value."""
        return self.evaluate(expr)
```

### Git Workflow

1. Create a feature branch:
   ```bash
   git checkout -b feature/new-operator
   ```

2. Make atomic commits with descriptive messages:
   ```
   Add support for exponentiation operator

   Implements the ** operator for floating-point exponentiation.
   Updates lexer, parser, and type checker.
   Adds conformance tests.
   ```

3. Include `Co-Authored-By: Claude Code <noreply@anthropic.com>` if applicable

4. Push and create a PR:
   ```bash
   git push origin feature/new-operator
   ```

## Development Environment

### Recommended IDE Setup

- **VS Code**: Rust analyzer extension, Python extension
- **IntelliJ IDEA**: Rust plugin, Python plugin
- **Neovim**: `:help rust-analyzer`, Python LSP

### Useful Commands

```bash
# Check for compilation errors
cargo check

# Run clippy linter
cargo clippy

# Format code
cargo fmt

# Generate documentation
cargo doc --open

# Run benchmarks (when available)
cargo bench
```

## Debugging

### Compiler Debugging

```bash
# Run with debug symbols
cargo test -- --nocapture

# Enable debug output
RUST_LOG=debug cargo build

# Print MIR output
# (Add debug printing to MirBuilder)
```

### Interpreter Debugging

```bash
# Run with detailed error messages
python3 -u src/interpreter/interpret.py file.omni

# Add debug prints
# (Use print() statements in the interpreter)
```

## Build Configuration

### Cargo.toml Structure

```toml
[package]
name = "omni-compiler"
version = "0.1.0-alpha"
edition = "2021"
license = "MIT"
description = "Omni programming language compiler"
repository = "https://github.com/shreyashjagtap157/Omni"

[dependencies]
# Runtime dependencies (e.g., cranelift)

[dev-dependencies]
pretty_assertions = "1.4"

[features]
default = ["std"]
std = []

[profile.dev]
opt-level = 0
debug = true

[profile.release]
opt-level = 3
lto = true
```

### Feature Flags

- `std` (default): Enable standard library features
- Used for conditional compilation in platform-specific code

## Release Process

When ready for a release:

1. Update version in `Cargo.toml`
2. Update `docs/status.md`
3. Create a git tag: `git tag v0.1.0-alpha`
4. Push to GitHub: `git push origin v0.1.0-alpha`
5. Create a GitHub release with changelog

---

*For questions about compiler development, open an issue on GitHub or consult the language specification for semantic details.*