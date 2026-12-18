# Omni Language Basics

This guide covers the core concepts and syntax of the Omni programming language. Omni is designed for safety-critical applications with a focus on memory safety and type correctness.

## Table of Contents

1. [Values and Types](#values-and-types)
2. [Variables](#variables)
3. [Operators](#operators)
4. [Control Flow](#control-flow)
5. [Functions](#functions)
6. [Statements vs Expressions](#statements-vs-expressions)
7. [Ownership Model](#ownership-model)

## Values and Types

Omni is statically typed with type inference. Each value has a well-defined type, and the compiler ensures type safety at compile time.

### Literal Values

```omni
// Numbers
42        // Integer literal (f64 in expression context)
3.14      // Floating-point literal
0xFF      // Hexadecimal
0b1010    // Binary
0o77      // Octal

// Booleans
true      // Boolean true
false     // Boolean false

// Characters
'a'       // Character literal (single quotes)
'\n'      // Escape sequences supported

// Strings
"hello"           // Regular string
r"raw\nstring"    // Raw string (no escapes)
```

### Type Names

```omni
i8, i16, i32, i64, i128, isize    // Signed integers
u8, u16, u32, u64, u128, usize    // Unsigned integers
f32, f64                           // Floating-point (IEEE 754)
bool                               // Boolean
char                               // Unicode scalar value
str                                // String slice
()                                 // Unit / void type
```

### Type Annotations

While Omni has type inference, you can provide explicit type annotations:

```omni
let x: i32 = 42;      // Explicit type annotation
let y = 3.14;          // Inferred as f64
```

## Variables

Variables in Omni are immutable by default. Use `mut` to create mutable variables.

### Immutable Variables

```omni
let x = 42;      // x is immutable
// x = 100;      // ERROR: cannot assign to immutable variable
```

### Mutable Variables

```omni
let mut y = 10;     // y is mutable
y = 20;             // OK: reassignment allowed
```

### Variable Shadowing

You can create a new variable with the same name in a nested scope:

```omni
let x = 42;
{
    let x = 100;    // Shadows outer x
    // x is 100 here
}
// x is still 42 here
```

### Variable Scope

Variables are lexically scoped. A variable is accessible from its declaration point to the end of the enclosing block.

```omni
fn example() {
    let x = 1;           // x available in entire function
    
    if true {
        let y = 2;       // y only available in this block
        println(x + y); // OK
    }
    
    // println(y);      // ERROR: y is out of scope
}
```

## Operators

Omni supports standard arithmetic and comparison operators.

### Arithmetic Operators

| Operator | Name | Description | Example |
|----------|------|-------------|---------|
| `+` | Addition | Numerical or string concatenation | `1 + 2` = `3` |
| `-` | Subtraction | Numerical subtraction | `5 - 3` = `2` |
| `*` | Multiplication | Numerical multiplication | `4 * 3` = `12` |
| `/` | Division | Numerical division | `10 / 2` = `5.0` |
| `%` | Remainder | Modulo operation | `10 % 3` = `1` |

### Comparison Operators

| Operator | Name | Description | Returns |
|----------|------|-------------|---------|
| `==` | Equality | Equal to | `bool` |
| `!=` | Inequality | Not equal to | `bool` |
| `<` | Less Than | Strictly less | `bool` |
| `<=` | Less Equal | Less than or equal | `bool` |
| `>` | Greater Than | Strictly greater | `bool` |
| `>=` | Greater Equal | Greater than or equal | `bool` |

### Unary Operators

| Operator | Name | Description |
|----------|------|-------------|
| `-` | Negation | Negate a number |
| `!` | Not | Logical negation |

```omni
let x = 42;
-x;          // -42.0
!true;       // false
```

### Operator Precedence

Omni uses standard mathematical precedence:

```
Highest:   * / %
           + -
Middle:   < <= > >= == !=
Lowest:   =
```

Use parentheses to control evaluation order:

```omni
2 + 3 * 4;          // 14 (multiplication first)
(2 + 3) * 4;        // 20 (addition first)
```

## Control Flow

### If Expressions

In Omni, `if` is an expression that returns a value:

```omni
let x = if 1 < 2 {
    10
} else {
    20
};  // x is 10
```

Both branches must return values of compatible types:

```omni
let result = if x > 0 {
    "positive"
} else if x < 0 {
    "negative"
} else {
    "zero"
};
```

### While Loops

```omni
let mut counter = 0;

while counter < 5 {
    counter = counter + 1;
}
```

### For Loops

```omni
// Range-based iteration
for i in 0..10 {
    print(i);
}

// Iterate over a collection
for item in items {
    process(item);
}
```

### Loop Expressions

For infinite loops, use `break` to exit:

```omni
let mut value = 0;

loop {
    value = value + 1;
    if value >= 10 {
        break;
    }
}
```

Use `continue` to skip to the next iteration:

```omni
for i in 0..10 {
    if i % 2 == 0 {
        continue;  // Skip even numbers
    }
    print(i);    // Prints: 1, 3, 5, 7, 9
}
```

## Functions

Functions are defined using the `fn` keyword.

### Basic Function

```omni
fn add(a: f64, b: f64) -> f64 {
    return a + b;
}
```

### Expression Functions

For single-expression bodies, you can omit the `return` keyword:

```omni
fn square(x: f64) -> f64 {
    x * x
}
```

### Type Inference in Functions

When possible, Omni can infer parameter and return types:

```omni
fn multiply(a, b) {
    a * b
}
```

In expression contexts, `a` and `b` will be inferred as `f64`.

### No Side Effects by Default

Functions in Omni are pure by convention. Use mutable variables and loops for side effects:

```omni
fn process_data(data) {
    let mut sum = 0.0;
    for item in data {
        sum = sum + item;
    }
    return sum;
}
```

## Statements vs Expressions

Omni treats most constructs as expressions, not just statements.

### Expression Blocks

A block of expressions evaluates to the last expression:

```omni
let result = {
    let x = 10;
    let y = 20;
    x + y  // This is the block's value
};
```

### Statements

Statements typically end with a semicolon:

```omni
let x = 42;   // Statement with semicolon
x + 1         // Expression (could be a statement if used alone)
```

### Expression Context

In expression context, literals default to `f64`:

```omni
42      // f64 value (in expression context)
42.0    // Explicit f64 literal
```

## Ownership Model

Omni implements an ownership model inspired by Rust, ensuring memory safety at compile time.

### Ownership Rules

1. **Each value has exactly one owner**
2. **When the owner goes out of scope, the value is dropped**
3. **Values can be borrowed (references) for temporary access**

### Ownership Example

```omni
fn main() {
    let x = 42;          // x owns the value 42
    let y = x;           // y takes ownership (x is moved, not copied)
    // let z = x;        // ERROR: x has been moved
    print(y);            // OK: y still owns the value
}
```

### Copy Types

Simple values like integers, booleans, and characters implement the `Copy` trait, meaning they can be used after assignment:

```omni
fn main() {
    let x = 42;      // i32 implements Copy
    let y = x;       // x is copied to y
    print(x);        // OK: x is still valid
    print(y);        // OK: y has its own copy
}
```

### Mutable References

```omni
fn increment(value: f64) -> f64 {
    let mut x = value;
    let reference = &mut x;    // Mutable borrow
    *reference = *reference + 1;
    x
}
```

### Reference Rules

- You can have multiple immutable references OR one mutable reference
- References must not outlive the data they reference
- No data races are possible in safe code

## Common Patterns

### Error Handling

Omni uses `Result<T, E>` for recoverable errors and panics for unrecoverable errors:

```omni
fn divide(a: f64, b: f64) -> Result<f64, str> {
    if b == 0.0 {
        return Err("Division by zero");
    }
    Ok(a / b)
}
```

### Pattern Matching

Use `match` for exhaustive pattern matching:

```omni
fn describe(value) -> str {
    match value {
        0 => "zero",
        1 => "one",
        n if n > 0 => "positive",
        _ => "negative or complex"
    }
}
```

---

## Next Steps

- Read the [Getting Started tutorial](./getting-started.md)
- Study the [Language Specification](../spec.md)
- Explore the [Compiler API](../api/compiler-api.md)

## Exercises

Try these exercises to reinforce your understanding:

1. Write a function that calculates the factorial of a number
2. Implement a function that checks if a string is a palindrome
3. Create a program that reads numbers and prints their sum