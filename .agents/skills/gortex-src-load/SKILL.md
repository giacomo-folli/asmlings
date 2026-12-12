---
name: gortex-src-load
description: "Work in the src · load area — 28 symbols across 5 files (82% cohesion)"
---

# src · load

28 symbols | 5 files | 82% cohesion

## When to Use

Use this skill when working on files in:
- `src/assembler.rs`
- `src/commands.rs`
- `src/emulator.rs`
- `src/exercise.rs`
- `src/tests.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/assembler.rs` | AssembleOutput, code, asm_path, labels, assemble |
| `src/commands.rs` | get_current_exercise, debug_exercise |
| `src/emulator.rs` | new_emu, ex, code, ex, suite, ... |
| `src/exercise.rs` | name, load, Exercise, path, path |
| `src/tests.rs` | content, dir, integration_programmatic_32_abs_val_passes_correct, integration_nasm_syntax_error_returns_err, name, ... |

## Entry Points

- `src/tests.rs::integration_programmatic_32_abs_val_fails_cheat`
- `src/tests.rs::integration_programmatic_01_bare_metal_passes`
- `src/tests.rs::integration_programmatic_32_abs_val_passes_correct`
- `src/tests.rs::exercise_load_name_derived_from_filename`
- `src/tests.rs::integration_nasm_syntax_error_returns_err`

## Connected Communities

- **src · watch_mode** (2 cross-edges)
- **src · read_current_index** (2 cross-edges)
- **src · write_map** (1 cross-edges)
- **src · get_test_suite** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-2")
explore(operation:"context", task:"understand src · load", format:"gcx")
relations(operation:"usages", target:{symbol:"src/tests.rs::integration_programmatic_32_abs_val_fails_cheat"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
