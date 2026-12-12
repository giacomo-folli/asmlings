---
name: gortex-src-read-current-index
description: "Work in the src · read_current_index area — 21 symbols across 3 files (90% cohesion)"
---

# src · read_current_index

21 symbols | 3 files | 90% cohesion

## When to Use

Use this skill when working on files in:
- `src/commands.rs`
- `src/state.rs`
- `src/tests.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/commands.rs` | force, dir, RustEmbed, TemplateExercises, init_mode_in_path |
| `src/state.rs` | state_path, write_current_index, index, read_current_index, state_path |
| `src/tests.rs` | test_init_updates_existing_dir, state_zero_roundtrip, dir, state_write_overwrites_previous, test_init_force_overwrites, ... |

## Entry Points

- `src/tests.rs::test_init_updates_existing_dir`
- `src/tests.rs::test_init_creates_new_dir`
- `src/tests.rs::test_init_force_overwrites`
- `src/tests.rs::test_navigation_boundaries`
- `src/tests.rs::state_write_overwrites_previous`

## How to Explore

```
analyze(operation:"communities", id:"community-8")
explore(operation:"context", task:"understand src · read_current_index", format:"gcx")
relations(operation:"usages", target:{symbol:"src/tests.rs::test_init_updates_existing_dir"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
