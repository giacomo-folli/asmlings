---
name: gortex-src-win32-clear-screen
description: "Work in the src · win32_clear_screen area — 39 symbols across 1 files (89% cohesion)"
---

# src · win32_clear_screen

39 symbols | 1 files | 89% cohesion

## When to Use

Use this skill when working on files in:
- `src/utils.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/utils.rs` | nLength, dwCursorPosition, FillConsoleOutputCharacterW, left, y, ... |

## Entry Points

- `src/utils.rs::win32_clear_screen`

## Connected Communities

- **src · enable_ansi_support** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-13")
explore(operation:"context", task:"understand src · win32_clear_screen", format:"gcx")
relations(operation:"usages", target:{symbol:"src/utils.rs::win32_clear_screen"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
