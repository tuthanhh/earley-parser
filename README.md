# Better Earley Parser

A simple implementation of the Earley parsing algorithm in Rust for parsing arithmetic expressions with proper operator precedence.

## What It Does

This parser can parse mathematical expressions like `10 + 5 * 2` and build a parse tree respecting operator precedence (multiplication before addition). It supports:
- Numbers (0-9, multi-digit)
- Addition (+) and subtraction (-)
- Multiplication (*) and division (/)
- Exponentiation (^)
- Parentheses for grouping

## How to Run

You can parse any arithmetic expression by passing it as a command-line argument. For example:

```bash
cargo run "3 + 4 * 2"
cargo run "(1 + 2) * 3"
```
