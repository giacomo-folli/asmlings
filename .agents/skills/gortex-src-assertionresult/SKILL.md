---
name: gortex-src-assertionresult
description: "Work in the src · AssertionResult area — 22 symbols across 2 files (95% cohesion)"
---

# src · AssertionResult

22 symbols | 2 files | 95% cohesion

## When to Use

Use this skill when working on files in:
- `src/exercise.rs`
- `src/harness.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/exercise.rs` | name_str, expected_str, Debug, actual_str, passed, ... |
| `src/harness.rs` | check_mem, labels, emu, emu, check_flag, ... |

## Entry Points

- `src/harness.rs::check_mem`
- `src/harness.rs::check_flag`

## How to Explore

```
analyze(operation:"communities", id:"community-4")
explore(operation:"context", task:"understand src · AssertionResult", format:"gcx")
relations(operation:"usages", target:{symbol:"src/harness.rs::check_mem"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
