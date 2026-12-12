---
name: gortex-src-write-map
description: "Work in the src · write_map area — 11 symbols across 2 files (97% cohesion)"
---

# src · write_map

11 symbols | 2 files | 97% cohesion

## When to Use

Use this skill when working on files in:
- `src/assembler.rs`
- `src/tests.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/assembler.rs` | map_path, parse_labels |
| `src/tests.rs` | parse_labels_typical_map, parse_labels_duplicate_labels, dir, parse_labels_ignores_malformed_lines, parse_labels_empty_file, ... |

## Entry Points

- `src/tests.rs::parse_labels_ignores_malformed_lines`
- `src/tests.rs::parse_labels_typical_map`
- `src/tests.rs::parse_labels_duplicate_labels`
- `src/tests.rs::parse_labels_empty_file`
- `src/tests.rs::parse_labels_extra_columns`

## How to Explore

```
analyze(operation:"communities", id:"community-9")
explore(operation:"context", task:"understand src · write_map", format:"gcx")
relations(operation:"usages", target:{symbol:"src/tests.rs::parse_labels_ignores_malformed_lines"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
