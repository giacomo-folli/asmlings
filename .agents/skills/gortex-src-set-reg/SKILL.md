---
name: gortex-src-set-reg
description: "Work in the src · set_reg area — 4 symbols across 1 files (100% cohesion)"
---

# src · set_reg

4 symbols | 1 files | 100% cohesion

## When to Use

Use this skill when working on files in:
- `src/harness.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/harness.rs` | reg, emu, val, set_reg |

## How to Explore

```
analyze(operation:"communities", id:"community-5")
explore(operation:"context", task:"understand src · set_reg", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
