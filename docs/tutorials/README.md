# Omni Tutorials

A collection of tutorials to help you learn and contribute to Omni.

## Available Tutorials

| Tutorial | Description | Difficulty |
|----------|-------------|------------|
| [Getting Started](getting-started.md) | Installation, setup, and first steps | Beginner |
| [Language Basics](language-basics.md) | Core language concepts and syntax | Beginner |
| [Compiler Development](compiler-development.md) | Contributing to the compiler | Intermediate/Advanced |

## Getting Started

### 1. Install Prerequisites

- Python 3.10+ for running the interpreter
- Rust 1.70+ for building the compiler

### 2. Clone the Repository

```bash
git clone https://github.com/shreyashjagtap157/Omni
cd Omni
```

### 3. Run Your First Program

```bash
echo '42 + 14' > test.omni
python3 src/interpreter/interpret.py test.omni
# Output: 56.0
```

### 4. Build the Compiler

```bash
cargo build --release
```

## Learning Path

```
┌─────────────────────┐
│  Getting Started    │
│ (Installation)      │
└──────────┬──────────┘
           │
           v
┌─────────────────────┐
│ Language Basics     │
│ (Syntax & Semantics)│
└──────────┬──────────┘
           │
           v
┌─────────────────────┐
│ Compiler Development│
│ (Contributing)      │
└─────────────────────┘
```

## Tutorial Content

### Getting Started

- Setting up your development environment
- Running the reference interpreter
- Building the native compiler
- Understanding the project layout

### Language Basics

- Values, types, and literals
- Variables and mutability
- Operators and expressions
- Control flow constructs
- Functions and scope
- Ownership model

### Compiler Development

- Architecture overview
- Compilation pipeline
- Adding new features
- Testing strategies
- Code style guidelines
- Debugging techniques

## Next Steps

After completing tutorials:

1. Read the [Language Specification](../spec.md)
2. Explore the [Compiler API](../api/compiler-api.md)
3. Review [Project Status](../status.md) for current work
4. Check [GitHub Issues](https://github.com/shreyashjagtap157/Omni/issues) for contribution opportunities

---

*Questions? Open an issue on GitHub or consult the language specification for detailed semantics.*