# Omni Compiler API Reference

This document describes the public API for the Omni native compiler, suitable for embedding, tooling integration, and programmatic access.

## Overview

The compiler is organized as a Rust library crate (`omni-compiler`) that can be embedded in other tools or used directly via the command line.

**Crate Version**: 0.1.0-alpha  
**Minimum Rust Version**: 1.70

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
omni-compiler = { path = "../" }  # Local development
# or
omni-compiler = "0.1.0-alpha"     # From crates.io (when published)
```

## Module Structure

```
omni_compiler::
├── Token            // Token types
├── Location         // Source location tracking
├── TokenWithLoc     // Token with location info
├── Lexer            // Lexical analyzer
├── Expr             // Expression AST nodes
├── Stmt             // Statement AST nodes
├── Type             // Type system
├── TypeError        // Type error representation
├── TypeChecker      // Type inference and checking
└── MirBuilder       // MIR construction
```

## Public Types

### Token

Represents a lexical token in the Omni language.

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Literals
    Number(f64),
    Boolean(bool),
    String(String),
    Char(char),

    // Identifiers and keywords
    Identifier(String),
    Keyword(String),

    // Arithmetic operators
    Plus, Minus, Star, Slashes, Percent,

    // Comparison operators
    Equal, Bang,
    Less, LessEqual, Greater, GreaterEqual,
    EqualEqual, BangEqual,

    // Compound assignment operators
    PlusEqual, MinusEqual, StarEqual, SlashEqual,

    // Delimiters
    LeftParen, RightParen,
    LeftBrace, RightBrace,
    LeftBracket, RightBracket,
    Comma, Semicolon, Colon, Dot,

    // Arrow operators
    Arrow, FatArrow,

    // Special tokens
    Question,
    EOF,
}
```

### Location

Source location information for error reporting and diagnostics.

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Location {
    pub start: usize,  // Start byte offset in source
    pub end: usize,    // End byte offset (exclusive)
    pub line: usize,   // Line number (1-based)
    pub column: usize, // Column number (1-based)
}
```

### TokenWithLoc

A token paired with its source location.

```rust
#[derive(Debug, Clone)]
pub struct TokenWithLoc {
    pub token: Token,
    pub location: Location,
}
```

### Expr

Abstract Syntax Tree node for expressions.

```rust
#[derive(Debug, Clone)]
pub enum Expr {
    // Literals
    Number(f64),
    Boolean(bool),
    String(String),
    Char(char),
    Nil,

    // Variables and references
    Variable(String),
    Unary { op: Token, expr: Box<Expr> },
    Binary { left: Box<Expr>, op: Token, right: Box<Expr> },

    // Control flow
    If { condition: Box<Expr>, then_branch: Box<Expr>, else_branch: Option<Box<Expr>> },
    Loop { body: Box<Expr> },
    Block(Vec<Stmt>),
}
```

### Stmt

Abstract Syntax Tree node for statements.

```rust
#[derive(Debug, Clone)]
pub enum Stmt {
    Let { name: String, ty: Option<Type>, initializer: Option<Expr> },
    Expr(Expr),
    Return(Option<Expr>),
    Block(Vec<Stmt>),
    If { condition: Expr, then_branch: Vec<Stmt>, else_branch: Option<Vec<Stmt>> },
}
```

### Type

Represents the type system of Omni.

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    // Fixed-width integers
    I8, I16, I32, I64, I128, Isize,
    U8, U16, U32, U64, U128, Usize,
    
    // Floating-point (IEEE 754)
    F32, F64,
    
    // Other primitive types
    Bool, Char, String, Nil, Any,
    
    // Generic/nominal types
    Named(String, Vec<Type>),
    
    // Function pointer types
    Function(Vec<Type>, Box<Type>),
    
    // References (Box<Type>, mutable: bool)
    Reference(Box<Type>, bool),
    
    // Never type (diverges)
    Never,
    
    // Unknown (for inference)
    Unknown,
}
```

#### Type Methods

```rust
impl Type {
    /// Returns true if this is a numeric type (integer or float)
    pub fn is_numeric(&self) -> bool;

    /// Returns true if this is an integer type
    pub fn is_integer(&self) -> bool;
}
```

### TypeError

Represents a type checking error.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct TypeError {
    pub message: String,
    pub location: Location,
}
```

### TypeError Methods

```rust
impl TypeError {
    /// Create a new type error with the given message and location
    pub fn new(message: String, location: Location) -> Self;
}
```

## Public Structs

### Lexer

The lexical analyzer that converts source text into a stream of tokens.

```rust
pub struct Lexer {
    // Private fields
}
```

#### Constructor

```rust
impl Lexer {
    /// Create a new lexer for the given source string
    pub fn new(source: String) -> Self;
}
```

#### Methods

```rust
impl Lexer {
    /// Tokenize the entire source and return the token stream
    pub fn lex(&mut self) -> Vec<TokenWithLoc>;
}
```

#### Example

```rust
use omni_compiler::{Lexer, Token};

let source = "42 + 3.14".to_string();
let mut lexer = Lexer::new(source);
let tokens = lexer.lex();

assert_eq!(tokens[0].token, Token::Number(42.0));
assert_eq!(tokens[1].token, Token::Plus);
assert_eq!(tokens[2].token, Token::Number(3.14));
assert_eq!(tokens[3].token, Token::EOF);
```

### TypeChecker

Performs type inference and checking on the AST.

```rust
pub struct TypeChecker {
    // Private fields
}
```

#### Constructor

```rust
impl TypeChecker {
    /// Create a new type checker
    pub fn new() -> Self;
}
```

#### Methods

```rust
impl TypeChecker {
    /// Check a statement and return its type
    pub fn check_statement(&mut self, stmt: &Stmt) -> Option<Type>;

    /// Check an expression and return its type
    pub fn check_expr(&mut self, expr: &Expr) -> Type;

    /// Get the list of type errors encountered
    pub fn errors(&self) -> &[TypeError];

    /// Check if any type errors were encountered
    pub fn has_errors(&self) -> bool;
}
```

#### Example

```rust
use omni_compiler::{TypeChecker, Expr, Type};

let mut tc = TypeChecker::new();
let expr = Expr::Number(42.0);
let ty = tc.check_expr(&expr);

assert_eq!(ty, Type::F64);
assert!(!tc.has_errors());
```

### MirBuilder

Builds MIR (Mid-level IR) from typed AST.

```rust
pub struct MirBuilder {
    // Private fields
}
```

#### Constructor

```rust
impl MirBuilder {
    /// Create a new MIR builder
    pub fn new() -> Self;
}
```

#### Methods

```rust
impl MirBuilder {
    /// Build MIR from a slice of statements
    pub fn build(self, stmts: &[Stmt]) -> Result<MirModule, String>;
}
```

#### Example

```rust
use omni_compiler::{MirBuilder, Stmt, Expr, Type};

let stmts = vec![
    Stmt::Let { 
        name: "x".to_string(), 
        ty: Some(Type::F64), 
        initializer: Some(Expr::Number(42.0)) 
    }
];

let mir = MirBuilder::new().build(&stmts).expect("MIR build failed");
println!("MIR blocks: {:?}", mir.blocks.keys().collect::<Vec<_>>());
```

## MIR Types

### MirModule

Represents a complete MIR program.

```rust
pub struct MirModule {
    /// Basic blocks in the module
    pub blocks: HashMap<String, Block>,
    /// Entry block name
    pub entry: String,
    /// Global variables
    pub globals: Vec<(String, Type)>,
}
```

### Block

A basic block of MIR instructions.

```rust
pub struct Block {
    /// Block identifier
    pub id: String,
    /// Instructions in this block
    pub insts: Vec<Inst>,
    /// Terminator instruction (jump, return, etc.)
    pub terminator: Option<Terminator>,
}
```

### Inst

MIR instruction set.

```rust
pub enum Inst {
    // Arithmetic
    Add { dst: Value, lhs: Value, rhs: Value },
    Sub { dst: Value, lhs: Value, rhs: Value },
    Mul { dst: Value, lhs: Value, rhs: Value },
    Div { dst: Value, lhs: Value, rhs: Value },
    Mod { dst: Value, lhs: Value, rhs: Value },

    // Comparisons
    Eq { dst: Value, lhs: Value, rhs: Value },
    Ne { dst: Value, lhs: Value, rhs: Value },
    Lt { dst: Value, lhs: Value, rhs: Value },
    Le { dst: Value, lhs: Value, rhs: Value },
    Gt { dst: Value, lhs: Value, rhs: Value },
    Ge { dst: Value, lhs: Value, rhs: Value },

    // Unary operations
    Neg { dst: Value, src: Value },
    Not { dst: Value, src: Value },

    // Load/Store
    Load { dst: Value, src: Value, offset: i32 },
    Store { dst: Value, offset: i32, src: Value },

    // Control flow
    Jump { target: Immediate },
    JumpIfFalse { cond: Value, target: Immediate },
    JumpIfTrue { cond: Value, target: Immediate },

    // Function calls
    Call { dst: Value, func: String, args: Vec<Value> },
    Return { value: Option<Value> },

    // Variable handling
    Bind { name: String, src: Value },
    LoadLocal { dst: Value, name: String, offset: i32 },

    // Constants
    Const { dst: Value, imm: Immediate },

    // Phi nodes for SSA
    Phi { dst: Value, sources: Vec<(Value, String)> },
}
```

### Value

Represents a value in MIR.

```rust
pub enum Value {
    /// Immediate constant value
    Immediate(Immediate),
    /// Virtual register
    Register(usize),
    /// Stack location
    Stack(i32),
}
```

### Immediate

Immediate values that can be embedded in instructions.

```rust
pub enum Immediate {
    I64(i64),
    I32(i32),
    F64(f64),
    F32(f32),
    Bool(bool),
    Label(String),
    Offset(i32),
}
```

### Terminator

Block terminator instructions.

```rust
pub enum Terminator {
    Jump { target: String },
    JumpIf { cond: Value, then_target: String, else_target: String },
    Return { value: Option<Value> },
    Unreachable,
}
```

## Error Handling

### Error Types

The compiler uses standard Rust error handling patterns:

```rust
// Lexer errors are not returned (panic on invalid UTF-8)
pub fn lex(&mut self) -> Vec<TokenWithLoc>;

// Parser and MIR builder return Result
pub fn build(self, stmts: &[Stmt]) -> Result<MirModule, String>;
```

### Handling Errors

```rust
// Pattern match on Result
match mir_builder.build(&stmts) {
    Ok(module) => { /* use module */ },
    Err(e) => { eprintln!("Compilation error: {}", e); }
}

// Use expect for panic on error
let module = mir_builder.build(&stmts).expect("Should compile");

// Use unwrap (same as expect, shorter message)
let module = mir_builder.build(&stmts).unwrap();
```

## Usage Examples

### Complete Compilation Pipeline

```rust
use omni_compiler::{Lexer, TypeChecker, MirBuilder};

fn compile(source: &str) -> Result<(), String> {
    // Phase 1: Lexing
    let mut lexer = Lexer::new(source.to_string());
    let tokens = lexer.lex();
    
    debug!("Lexed {} tokens", tokens.len());
    
    // Phase 2: Parsing (not yet implemented)
    // let ast = parse(&tokens)?;
    
    // Phase 3: Type Checking
    let mut type_checker = TypeChecker::new();
    // type_checker.check_ast(&ast)?;
    
    // Phase 4: MIR Building
    let stmts: Vec<_> = vec![];  // From parser
    let mir = MirBuilder::new().build(&stmts)?;
    
    debug!("Generated {} MIR blocks", mir.blocks.len());
    
    Ok(())
}
```

### Command-Line Tool Integration

```rust
use clap::Parser;
use omni_compiler::Lexer;

#[derive(Parser)]
struct Args {
    /// Input file
    input: String,
    /// Output file
    #[arg(short, long)]
    output: Option<String>,
    /// Enable debug output
    #[arg(short, long)]
    debug: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    
    let source = std::fs::read_to_string(&args.input)?;
    let mut lexer = Lexer::new(source);
    let tokens = lexer.lex();
    
    if args.debug {
        eprintln!("Lexed {} tokens", tokens.len());
        for token in &tokens {
            eprintln!("{:?}", token);
        }
    }
    
    // ... rest of compilation
    
    Ok(())
}
```

## Planned API Additions

### Future Features (Stage B)

```rust
// Parser API (not yet implemented)
pub struct Parser {
    pub fn parse(tokens: &[TokenWithLoc]) -> Result<Vec<Stmt>, ParseError>;
}

// Codegen API (not yet implemented)
pub struct CodeGenerator {
    pub fn new(target: TargetSpec) -> Self;
    pub fn compile(&mut self, mir: &MirModule) -> Result<ObjectFile, CodeGenError>;
}
```

## Thread Safety

All public types implement:

- `Send` - Safe to transfer between threads
- `Sync` - Safe to share between threads (for types with interior mutability)

```rust
// Can be used from multiple threads
fn parallel_compile(sources: &[String]) -> Vec<Result<MirModule, String>> {
    use rayon::prelude::*;
    
    sources.par_iter().map(|source| {
        let mut lexer = Lexer::new(source.clone());
        let tokens = lexer.lex();
        // ... continue compilation
        Ok(MirBuilder::new().build(&[]).unwrap())
    }).collect()
}
```

## Performance Considerations

- The lexer allocates `Vec<TokenWithLoc>` - consider streaming for large files
- TypeChecker maintains a vector of bindings - O(n) lookup (can be optimized)
- MIR uses `HashMap` for blocks - O(1) average lookup

---

For more information about the language and its semantics, see the [Language Specification](../spec.md).