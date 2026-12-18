# Omni Native Compiler Design
Version: 1.0.0-alpha
Status: Draft
Last Updated: 2026-12-18

## Design Goals

1. **Correctness** - Faithful implementation of language specification
2. **Reproducibility** - Deterministic output, reproducible builds
3. **Safety** - Generate memory-safe code, preserve type safety
4. **Performance** - Efficient code generation for production use
5. **Maintainability** - Clean passes, separate concerns

## Architecture

### Overview

```
Source → Lexer → Parser → AST → 
  Type Checker → Typed AST → 
    MIR (Mid-level IR) → 
      LIR (Low-level IR) → 
        Code Generator → Machine Code
```

### Pass Structure

| Pass | Input | Output | Purpose |
|------|-------|--------|---------|
| Lexer | Source text | Token stream | Tokenization |
| Parser | Tokens | AST | Syntax → Tree |
| Type Checker | AST | Typed AST + Env | Semantic analysis |
| MIR Builder | Typed AST | MIR | High-level IR |
| MIR Optimizations | MIR | MIR | Global optimizations |
| LIR Lowering | MIR | LIR | Target-specific IR |
| LIR Optimizations | LIR | LIR | Local optimizations |
| Codegen | LIR | Object | Machine code |

## Frontend

### Lexer
- UTF-8 input with normalization
- Token stream with location info
- Error recovery for diagnostics

### Parser
- LALR(1) or Pratt parser for expressions
- Recursive descent for statements
- Error recovery with synchronization

### Type System
- Hindley-Milner style unification
- Ownership and borrowing
- Lifetime analysis
- Effect tracking

## Middle-end IR

### MIR (Mid-level IR)
Three-address code format:
```
t1 = &x
t2 = t1.field
call t3 = Foo::bar(t2, t4)
```

Optimizations:
- Dead code elimination
- Constant folding
- Copy propagation
- Common subexpression elimination

### LIR (Low-level IR)
Register-based code:
```
load r1, [frame + offset]
store [r2 + 8], r1
call r3 = malloc(r4)
```

Optimizations:
- Register allocation
- Instruction selection
- Peephole optimization

## Backend

### Target: x86-64-unknown-windows-msvc

Assembly generation via:
1. Cranelift codegen (preferred for simplicity)
2. Direct assembly output (alternative)

### Code Layout
- Function prologue/epilogue
- Stack frame management
- Register save/restore

## Bootstrap Strategy

### Phase 1: Bootstrapping from Python
- Compiler written in Python initially
- Python interpreter provides portability

### Phase 2: Self-hosting
- Compiler written in Omni
- Requires Stage 0 bootstrap compiler (Rust)

## Implementation Plan

### Week 1-2: Core Infrastructure
- [x] Language specification
- [x] Reference interpreter
- [ ] Compiler framework (parser → IR)
- [ ] Basic code generation

### Week 3-4: Type System & IR
- [ ] Type checker implementation
- [ ] MIR construction
- [ ] Ownership analysis

### Week 5-6: Code Generation
- [ ] Cranelift integration
- [ ] Windows MSVC target
- [ ] Object file emission

### Week 7-8: Testing & Validation
- [ ] Conformance tests
- [ ] Differential testing
- [ ] Performance benchmarks

## Dependencies

### Required
- Rust 1.70+ (for self-hosting Stage 2)
- Cranelift codegen library
- LLVM (optional, for comparison)

### Bootstrap (Stage 0)
- Python 3.10+ (current implementation)
- Will be replaced by Rust-based bootstrap

## Verification Strategy

### Conformance
- Test corpus against specification
- Each feature has positive/negative tests

### Differential Testing
- Compare interpreter output with compiler output
- Property-based testing with quickcheck-style generators

### Reproducibility
- Pin all toolchain versions
- Record build environment
- Verification scripts in CI

## Risk Assessment

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| Type system complexity | High | Delays | Incremental implementation |
| Ownership analysis bugs | Medium | Memory safety | Extensive testing |
| Codegen correctness | Medium | Semantic errors | Differential testing |
| Bootstrap chain | Low | Project delay | Keep Python implementation |