# Omni Language Specification
Version: 1.0.0-alpha
Status: Draft
Last Updated: 2026-12-18

## 1. Introduction

Omni is a general-purpose programming language designed for safety-critical applications. This document specifies the semantics of the core language subset for Stage A.

## 2. Lexical Structure

### 2.1 Characters and Encoding
- Source encoding: UTF-8
- Unicode normalization: NFC

### 2.2 Keywords
```
fn struct enum match if else while for in let mut
const pub use mod As dyn Type where impl
trait unsafe super async await
```

### 2.3 Identifiers
- Begin with letter or underscore
- Followed by letters, digits, or underscores
- Unicode identifiers permitted

### 2.4 Literals
- Integers: decimal, hex (0x), octal (0o), binary (0b)
- Floats: decimal notation with optional exponent
- Strings: double-quoted, raw strings
- Characters: single-quoted
- Booleans: `true`, `false`

## 3. Syntax (BNF Form)

### 3.1 Programs
```
Program        ::= Item*
Item           ::= UseItem | StructItem | EnumItem | FnItem | ModItem | ConstItem
UseItem        ::= "use" Path ";"
StructItem     ::= "struct" Identifier Generics? "{" Field* "}"
EnumItem       ::= "enum" Identifier Generics? "{" Variant ("," Variant)* "}"
FnItem         ::= "fn" Identifier "(" Binding* ")" ("->" Type)? Block
ConstItem      ::= "const" Identifier ":" Type "=" Expr ";"
ModItem        ::= "mod" Identifier "{" Item* "}"
```

### 3.2 Expressions
```
Expr           ::= ExprWithoutFinal ";"
ExprNoSemicolon  ::= Block | MatchExpr | IfExpr | WhileExpr | ForExpr | Literal | Path | CallExpr | StructExpr | FieldAccess | MethodCall
Block          ::= "{" Stmt* Expr? "}"
Stmt           ::= LetStmt | ExprStmt | Item | ReturnStmt
LetStmt        ::= "let" Binding ";"
Binding        ::= Identifier (":" Type)? ("=" Expr)?
ReturnStmt     ::= "return" Expr? ";"
ExprStmt       ::= Expr ";"
CallExpr       ::= Identifier "(" Expr* ")"
```

### 3.3 Types
```
Type           ::= BasicType | ReferenceType | PointerType | ArrayType | SliceType | TupleType | FunctionType | StructType | GenericType | DynamicType
BasicType      ::= "i8" | "i16" | "i32" | "i64" | "i128" | "isize"
               | "u8" | "u16" | "u32" | "u64" | "u128" | "usize"
               | "f32" | "f64" | "bool" | "char" | "str" | "()"
ReferenceType  ::= "&" Type | "&mut" Type
StructType     ::= Identifier ("<" Type ("," Type)* ">")?
```

## 4. Semantics

### 4.1 Module System
- Items are lexically scoped within their enclosing module.
- `pub` makes an item visible outside its defining module; items are private by default.
- `use` creates a name binding in the current scope pointing to an item path; paths are `::`-separated.
- `mod name { ... }` declares an inline module whose items are scoped under `name`.
- Items may be referenced across modules via `path::to::item`; only `pub` items are visible externally.
- Circular module dependencies are forbidden and rejected at compile time.
- Module resolution happens entirely at compile time; no dynamic code loading.

### 4.2 Ownership and Borrowing
- Each value has exactly one owner
- Values can be borrowed with `&` (immutable) or `&mut` (mutable)
- Borrow checker enforces no data races at compile time

### 4.3 Type System
- Statically typed with type inference
- Nominal types for structs and enums
- Generic types supported with trait bounds
- No subtyping (nominal, not structural)

### 4.4 Memory Model
- Stack-allocated for primitives and small values
- Heap-allocated for Box<T>, Vec<T>, String
- Drop trait for resource cleanup
- No garbage collection

### 4.5 Control Flow
- `if`/`else` for conditional branching
- `match` for exhaustive pattern matching
- `loop`, `while`, `for` for iteration
- `break` and `continue` for loop control

### 4.6 Error Handling
- `Result<T, E>` for recoverable errors
- `panic!` for unrecoverable errors
- `?` operator for error propagation

## 5. Safety Properties

### 5.1 Memory Safety
- No null pointers
- No use-after-free
- No buffer overflows
- No data races

### 5.2 Type Safety
- All expressions have well-defined types
- No undefined behavior from type errors
- Exhaustive pattern matching

### 5.3 Numerical Behavior
- Defined overflow behavior (wrapping in release, panic in debug)
- IEEE 754 compliance for floating-point

## 6. Implementation Status

| Feature | Implementation | Specification | Test Coverage |
|---------|---------------|---------------|---------------|
| Lexer | Implemented | Complete | 950 exhaustive + conformance + fuzz |
| Parser | Implemented | Complete | 950 exhaustive + conformance + fuzz |
| AST | Implemented | Complete | 950 exhaustive + conformance |
| Type Checker | Implemented | Complete | 33 conformance + exhaustive |
| Reference Interpreter | Implemented | Complete | `src/interpret.py`, differential vs native |
| Native Compiler | Implemented | Complete | Cranelift backend, object + DWARF emission |
| Standard Library | Implemented | Complete | 10 builtins, differential vs interpreter |
| Structs / Enums / Traits | Parsed + formatted | Specified | Not lowered to runtime (Stage B deferred) |
| Modules / `use` / `pub` | Implemented | Complete | Parser + formatter + type checker |

## 6. Standard Library

The standard library provides builtin functions available in every Omni program
without an explicit import. Builtins are resolved by name during type checking
and lowering; they have no user-visible source definition.

### 6.1 Builtin: print

| Signature | Semantics |
|-----------|-----------|
| `print(value: any)` | Writes the string representation of `value` to stdout followed by a newline. Returns `nil`. Accepts any type; booleans print as `true`/`false`, numbers as their decimal representation, strings verbatim. |

### 6.2 Builtin: len

| Signature | Semantics |
|-----------|-----------|
| `len(value: any)` | Returns the number of characters in `value` as a number. Requires a string; raises a runtime error for any other type. |

### 6.3 Builtin: type

| Signature | Semantics |
|-----------|-----------|
| `type(value: any)` | Returns a string naming the runtime type of `value`: `"number"`, `"bool"`, `"string"`, or `"nil"`. |

### 6.4 Builtin: int

| Signature | Semantics |
|-----------|-----------|
| `int(value: any)` | Converts `value` to an integer (truncates toward zero). Booleans become `0`/`1`, strings are parsed as numbers, `nil` becomes `0`. |

### 6.5 Builtin: float

| Signature | Semantics |
|-----------|-----------|
| `float(value: any)` | Converts `value` to a floating-point number. Booleans become `0.0`/`1.0`, strings are parsed as numbers, `nil` becomes `0.0`. |

### 6.6 Builtin: str

| Signature | Semantics |
|-----------|-----------|
| `str(value: any)` | Returns the string representation of `value`. Numbers as their decimal representation, booleans as `true`/`false`, strings verbatim, `nil` as `"nil"`. |

### 6.7 Builtin: bool

| Signature | Semantics |
|-----------|-----------|
| `bool(value: any)` | Converts `value` to a boolean. `0`/`0.0`/empty string/`nil`/`false` become `false`; everything else becomes `true`. |

### 6.8 Builtin: abs

| Signature | Semantics |
|-----------|-----------|
| `abs(value: any)` | Returns the absolute value of a number. Requires a number; raises a runtime error for any other type. |

### 6.9 Builtin: min

| Signature | Semantics |
|-----------|-----------|
| `min(a: any, b: any)` | Returns the smaller of two values. Requires two numbers or two strings; raises a runtime error for mismatched types. |

### 6.10 Builtin: max

| Signature | Semantics |
|-----------|-----------|
| `max(a: any, b: any)` | Returns the larger of two values. Requires two numbers or two strings; raises a runtime error for mismatched types. |

## 7. Conformance Requirements

The implementation must:
1. Accept all well-formed programs per §3
2. Reject all ill-formed programs with appropriate diagnostics
3. Produce semantically correct executables
4. Generate precise, stable diagnostics

---
*This specification is version 1.0.0-alpha. Changes require documented rationale and approval.*