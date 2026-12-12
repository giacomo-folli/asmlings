---
name: gortex-src-enable-ansi-support
description: "Work in the src · enable_ansi_support area — 12 symbols across 1 files (73% cohesion)"
---

# src · enable_ansi_support

12 symbols | 1 files | 73% cohesion

## When to Use

Use this skill when working on files in:
- `src/utils.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/utils.rs` | GetConsoleMode, nStdHandle, SetConsoleMode, GetStdHandle, hConsoleHandle, ... |

## Entry Points

- `src/utils.rs::enable_ansi_support`

## How to Explore

```
analyze(operation:"communities", id:"community-11")
explore(operation:"context", task:"understand src · enable_ansi_support", format:"gcx")
relations(operation:"usages", target:{symbol:"src/utils.rs::enable_ansi_support"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
