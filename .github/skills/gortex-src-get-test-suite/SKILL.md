---
name: gortex-src-get-test-suite
description: "Work in the src · get_test_suite area — 8 symbols across 2 files (88% cohesion)"
---

# src · get_test_suite

8 symbols | 2 files | 88% cohesion

## When to Use

Use this skill when working on files in:
- `src/harness.rs`
- `src/tests.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/harness.rs` | target_label, get_test_suite, name, cases, ProgrammaticSuite, ... |
| `src/tests.rs` | harness_get_test_suite_known_exercises, harness_get_test_suite_unknown_exercise |

## Entry Points

- `src/tests.rs::harness_get_test_suite_known_exercises`
- `src/tests.rs::harness_get_test_suite_unknown_exercise`

## How to Explore

```
analyze(operation:"communities", id:"community-1")
explore(operation:"context", task:"understand src · get_test_suite", format:"gcx")
relations(operation:"usages", target:{symbol:"src/tests.rs::harness_get_test_suite_known_exercises"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
