# SLOV Stage 3 Design — Functions, Scopes and Control Flow

**Status:** design baseline; not yet implemented in the compiler.

This document defines the Stage 3 language contract. It deliberately separates accepted syntax and semantics from implementation status. The compiler must not accept a feature until parsing, type checking, code generation and tests support it.

## Goals

- Add user-defined functions with typed parameters and return values.
- Add lexical block scopes with predictable name visibility.
- Add conditional execution with `if` / `else`.
- Add loops with `while`.
- Preserve static typing, deterministic execution and the existing simple syntax.
- Keep the current Linux x86-64 backend working while the language front end grows.

## Proposed syntax

### Functions

```slov
fn add(a: i64, b: i64) -> i64 {
    return a + b
}

main {
    result = add(20, 22)
    print(result)
}
```

Functions are declared at module level, before or after `main`. A function has a name, zero or more typed parameters and one explicit return type. The first Stage 3 implementation supports `i64` and `bool` parameters/returns. String parameters and returns remain unsupported until the backend has a defined string ABI and ownership rules.

### Conditional execution

```slov
main {
    score = 75
    if score >= 50 {
        print("pass")
    } else {
        print("retry")
    }
}
```

The condition must have type `bool`. Each branch introduces a child lexical scope.

### Loops

```slov
main {
    mut count = 0
    while count < 3 {
        print(count)
        count = count + 1
    }
}
```

The condition is evaluated before every iteration. The body introduces a child scope. `break` and `continue` are deferred until loop-control semantics and code generation are implemented together.

### Blocks and shadowing

A block creates a lexical scope. Names declared inside a block are not visible after the block ends. The initial implementation rejects shadowing of a name already visible in an enclosing scope; this conservative rule avoids ambiguous assignments while the language is young.

```slov
main {
    outer = 10
    if outer > 0 {
        inner = 5
        print(inner)
    }
    print(outer)
    // print(inner) is a compile-time error
}
```

## Semantic rules

1. Function names are unique at module scope.
2. Parameters are immutable bindings in the function's outermost scope.
3. Local bindings follow Stage 2 rules: `name = value` declares immutable; `mut name = value` declares mutable; `name = value` after declaration is assignment only when the existing binding is mutable.
4. A function call must resolve to a declared function and match its parameter count and types exactly.
5. A function's returned expression must match its declared return type.
6. Every reachable path in a non-void function must return a value. The first implementation avoids implicit returns.
7. `if` and `while` conditions must be `bool`; integers are not implicitly truthy.
8. A return statement is valid only inside a function. Returning from `main` is not supported in the first iteration.
9. Variables declared in a nested block are inaccessible outside that block.
10. A function body has its own scope; local variables do not leak between calls.

## Initial implementation boundaries

- Function parameters and return values: `i64` and `bool`.
- No recursion until call-frame correctness and stack-depth behaviour are tested.
- No closures, nested functions, function pointers or indirect calls.
- No global mutable variables.
- No `break`, `continue`, `for`, `match` or exceptions.
- No implicit conversions.
- No claim of Rust-like memory safety: ownership and borrowing are still future work.

## Compiler pipeline requirements

The implementation must preserve a distinct phase boundary:

1. Lexer: keywords and punctuation for functions, types, blocks, conditionals, loops and return.
2. Parser: module declarations, function declarations, statements and expression calls.
3. Semantic analysis: symbol tables, lexical scope stack, function signatures, return checking and control-flow validation.
4. Code generation: function prologues/epilogues, parameter/local slots, calls, conditional branches, loop labels and return paths.
5. Tests: parser acceptance/rejection, scope visibility, type errors, return-path checks, function calls, nested control flow and executable output.

The compiler should reject unsupported syntax with a source-located diagnostic. It must never silently ignore a statement or emit a placeholder value for an unresolved symbol.

## Required acceptance tests

- A function with two parameters returns the correct arithmetic result.
- Zero-parameter functions parse and call correctly.
- Wrong argument count and argument types are rejected.
- Duplicate function names and duplicate parameters are rejected.
- A function cannot access a local variable from another function.
- A nested block cannot leak a local binding.
- Assignment to an outer mutable binding from a nested block resolves to that binding.
- An immutable outer binding cannot be reassigned from a nested block.
- Non-boolean `if` and `while` conditions are rejected.
- A function with a missing return path is rejected.
- Nested `if` and `while` code executes correctly.
- Generated programs preserve stack alignment across calls and runtime print calls.

## Compatibility

Existing Stage 2 programs must continue to compile and produce the same output. The Stage 3 implementation must update the README and versioned specification only after the corresponding features pass CI.
