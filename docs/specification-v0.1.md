# SLOV Language Specification — Draft 0.1

Status: design draft. The implemented compiler subset is smaller than this design.

## Identity
SLOV is a general-purpose, ahead-of-time compiled native language. Its goals are simple syntax, memory efficiency, native performance, and memory safety by default.

## Final design decisions
- Compiler implementation language: Rust.
- Custom code-generation backend.
- Initial target: Linux x86-64.
- Planned targets: x86-64 and ARM64 on Linux, Windows and macOS.
- Static typing with type inference.
- Ownership and borrowing.
- No mandatory garbage collector.
- Checked integer arithmetic by default.
- Automatic stack/heap placement where provably safe and beneficial.
- Unsafe operations only in explicit `unsafe` blocks.
- C ABI interoperability.

## Initial implemented grammar

```ebnf
program     = "main", block ;
block       = "{", { statement }, "}" ;
statement   = print_stmt, [ ";" ] ;
print_stmt  = "print", "(", string_literal, ")" ;
string_literal = '"', { character | escape }, '"' ;
escape      = '\\n' | '\\r' | '\\t' | '\\"' | '\\\\' ;
```

Newlines and other whitespace separate tokens. Semicolons are optional.

## Initial implementation limits
The current prototype supports only:
- One `main` block.
- `print("string literal")` statements.
- String escapes: newline, carriage return, tab, quote and backslash.
- Linux x86-64 native executable generation through GNU-compatible assembly and the system `cc` driver.

Variables, expressions, types, ownership, borrowing, unsafe blocks and the full multi-platform backend are design targets, not implemented features yet.

## Safety semantics to formalize before expanding the language
- A value has one owner unless it is a copyable scalar.
- Moving a value invalidates the previous binding.
- Shared borrows may coexist.
- A mutable borrow is exclusive over its borrowed region.
- References may not outlive their referents.
- Safe code may not dereference raw pointers.
- Integer overflow is checked; wrapping and saturating arithmetic are explicit operations.
- Resource destruction is deterministic.

These rules require detailed type, lifetime, aliasing and drop semantics before the language can claim memory safety.
