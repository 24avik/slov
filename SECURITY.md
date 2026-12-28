# Security Policy

## Project status

SLOV is an experimental compiler prototype. It is not suitable for compiling
untrusted programs or for security-critical production workloads. Its current
language subset does not implement ownership, borrowing, lifetime checking,
or a complete memory-safety model.

## Reporting a vulnerability

Please do not publish exploitable details in a public issue. Use GitHub's
private vulnerability reporting for this repository:

https://github.com/24avik/slov/security/advisories/new

Include the affected commit or version, reproduction steps, expected impact,
and any proof-of-concept that can be shared safely.

## Scope

Security reports are welcome for the compiler, generated native output,
build process, CI workflow, and repository configuration. Reports about
unsupported language features should clearly distinguish intended future
behaviour from the current implementation.
