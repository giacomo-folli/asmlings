---
name: gortex-src-watch-mode
description: "Work in the src · watch_mode area — 30 symbols across 4 files (81% cohesion)"
---

# src · watch_mode

30 symbols | 4 files | 81% cohesion

## When to Use

Use this skill when working on files in:
- `src/commands.rs`
- `src/hints.rs`
- `src/ui.rs`
- `src/utils.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/commands.rs` | auto_advance, read_single_char, drop, WatchEvent, File, ... |
| `src/hints.rs` | get_hint, exercise_name |
| `src/ui.rs` | banner, version, total, term_width, progress_bar, ... |
| `src/utils.rs` | ansi_clear_screen, clear_screen |

## Entry Points

- `src/commands.rs::watch_mode`
- `src/hints.rs::get_hint`
- `src/commands.rs::run_workflow`
- `src/ui.rs::banner`
- `src/ui.rs::progress_bar`

## Connected Communities

- **src · read_current_index** (6 cross-edges)
- **src · load** (4 cross-edges)
- **src · win32_clear_screen** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-0")
explore(operation:"context", task:"understand src · watch_mode", format:"gcx")
relations(operation:"usages", target:{symbol:"src/commands.rs::watch_mode"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
