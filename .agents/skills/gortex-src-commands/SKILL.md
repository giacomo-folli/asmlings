---
name: gortex-src-commands
description: "Work in the src · Commands area — 13 symbols across 2 files (83% cohesion)"
---

# src · Commands

13 symbols | 2 files | 83% cohesion

## When to Use

Use this skill when working on files in:
- `src/commands.rs`
- `src/main.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/commands.rs` | init_mode, force |
| `src/main.rs` | force, main, Cli, Commands, Start, ... |

## Entry Points

- `src/main.rs::main`

## Connected Communities

- **src · watch_mode** (2 cross-edges)
- **src · read_current_index** (1 cross-edges)
- **src · load** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-6")
explore(operation:"context", task:"understand src · Commands", format:"gcx")
relations(operation:"usages", target:{symbol:"src/main.rs::main"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
