---
name: gortex-src-parse-u64
description: "Work in the src · parse_u64 area — 9 symbols across 2 files (100% cohesion)"
---

# src · parse_u64

9 symbols | 2 files | 100% cohesion

## When to Use

Use this skill when working on files in:
- `src/tests.rs`
- `src/utils.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/tests.rs` | parse_u64_invalid_returns_none, parse_u64_trims_whitespace, parse_u64_decimal, parse_u64_hex_lowercase_prefix, parse_u64_hex_uppercase_prefix, ... |
| `src/utils.rs` | s, parse_u64 |

## Entry Points

- `src/tests.rs::parse_u64_invalid_returns_none`
- `src/tests.rs::parse_u64_invalid_prefixes`
- `src/tests.rs::parse_u64_decimal`
- `src/tests.rs::parse_u64_hex_lowercase_prefix`
- `src/tests.rs::parse_u64_hex_uppercase_prefix`

## How to Explore

```
analyze(operation:"communities", id:"community-12")
explore(operation:"context", task:"understand src · parse_u64", format:"gcx")
relations(operation:"usages", target:{symbol:"src/tests.rs::parse_u64_invalid_returns_none"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
