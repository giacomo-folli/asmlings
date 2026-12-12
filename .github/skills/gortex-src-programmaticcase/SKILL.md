---
name: gortex-src-programmaticcase
description: "Work in the src · ProgrammaticCase area — 4 symbols across 1 files (100% cohesion)"
---

# src · ProgrammaticCase

4 symbols | 1 files | 100% cohesion

## When to Use

Use this skill when working on files in:
- `src/harness.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/harness.rs` | verify, setup, ProgrammaticCase, name |

## How to Explore

```
analyze(operation:"communities", id:"community-3")
explore(operation:"context", task:"understand src · ProgrammaticCase", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
