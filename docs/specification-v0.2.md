# SLOV Language Specification — Draft 0.2

Stage 2 implementation draft. This describes the implemented subset, not the full planned language.

## Compiler model
SLOV is a statically typed, ahead-of-time compiled native language. Its compiler is implemented in Rust, but source parsing, type checking and code generation are SLOV-specific. The prototype emits GNU x86-64 assembly and invokes the system C toolchain for assembling and linking.

## Syntax
```slov
main {
    fixed = 10
    mut counter = fixed * 2
    counter = counter + 1
    print(counter)
    print(counter >= 20)
    print("hello")
}
```
Newlines or semicolons separate statements. `name = expression` declares an immutable binding. `mut name = expression` declares a mutable binding. Reassignment is permitted only for mutable bindings.

## Types
- `i64`: signed 64-bit integer.
- `String`: string literals stored in executable read-only data.
- `bool`: `true` or `false`.
Types are inferred from initializers. Bindings cannot be redeclared in the same scope. Assignments must preserve the original type.

## Expressions
Integer, string and boolean literals; variable references; parentheses; unary minus; integer arithmetic; integer comparisons; boolean equality and inequality.

## Arithmetic
Integer literals must fit signed 64-bit range. Addition, subtraction, multiplication and negation trap on overflow. Division/remainder detect zero divisors and signed-minimum divided by negative one overflow.

## Limitations
No floats, explicit annotations, functions, control flow, arrays, heap strings, ownership/borrowing, concurrency, standard library or ARM64 yet. Do not claim the current subset is fully memory-safe.
