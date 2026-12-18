# Omni API Documentation

Welcome to the Omni API documentation. This directory contains comprehensive reference material for the Omni programming language.

## Available Documentation

| Document | Description | Status |
|----------|-------------|--------|
| [Compiler API Reference](compiler-api.md) | Rust API for the native compiler | Complete |
| [Standard Library](standard-library.md) | Standard library reference | Planned |

## Compiler API

The [Compiler API Reference](compiler-api.md) documents the public Rust API for the Omni native compiler. It covers:

- Token and location types
- Lexical analyzer interface
- Type checker API
- MIR builder API
- Error handling patterns
- Usage examples

This API is suitable for:
- Embedding the compiler in tools
- Building language servers
- Creating IDE integrations
- Running differential tests

## Standard Library (Planned)

The standard library documentation will provide reference material for:

- Built-in functions and types
- Module organization
- Trait implementations
- Performance characteristics

## Additional Resources

- [Language Specification](../spec.md) - Formal language grammar and semantics
- [Compiler Design](../compiler-design.md) - Architecture and implementation details
- [Project Status](../status.md) - Current development status

---

*For questions about using the API, please open an issue on the project repository.*