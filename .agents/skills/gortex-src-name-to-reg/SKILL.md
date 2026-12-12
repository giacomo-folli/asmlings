---
name: gortex-src-name-to-reg
description: "Work in the src · name_to_reg area — 4 symbols across 2 files (100% cohesion)"
---

# src · name_to_reg

4 symbols | 2 files | 100% cohesion

## When to Use

Use this skill when working on files in:
- `src/emulator.rs`
- `src/tests.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/emulator.rs` | name_to_reg, name |
| `src/tests.rs` | name_to_reg_unknown_register_errors, name_to_reg_known_registers |

## Entry Points

- `src/tests.rs::name_to_reg_unknown_register_errors`
- `src/tests.rs::name_to_reg_known_registers`

## How to Explore

```
analyze(operation:"communities", id:"community-7")
explore(operation:"context", task:"understand src · name_to_reg", format:"gcx")
relations(operation:"usages", target:{symbol:"src/tests.rs::name_to_reg_unknown_register_errors"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
