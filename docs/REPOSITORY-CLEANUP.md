# Repository Cleanup Record

**Baseline:** `implementation/bcc162-aggregate-chemical-effects` at `30a1e120927febfa99215edd86fa7bd80abdb683`  
**Working branch:** `cleanup/repository-simplification`  
**Scope:** structural cleanup only; no scientific contracts or production behavior intentionally changed.

## Pass 1 — Test redundancy and organization

- Extracted the existing test modules from `runtime.rs`, `transformation.rs`, and `organism.rs` into adjacent `*_tests.rs` files using explicit `#[path]` module declarations.
- Moved 102 existing tests (41 runtime, 25 transformation, 36 organism) without rewriting their assertions or changing their module visibility.
- Removed one redundant RunId blank-value test: the remaining `every_persistent_identifier_domain_rejects_blank_values` test already checks both empty and whitespace-only values for RunId and every other persistent identifier type.
- All other tests are retained. The intended change is one fewer test function, not reduced behavioral coverage.

## Pass 2 — Production-code simplification

- Audited the largest Rust modules and their function-name inventory.
- Repeated names such as `new`, `id`, `fmt`, `material`, and `world` are methods on distinct types/traits, not evidence of duplicate implementations.
- No production-code block was deleted on name similarity alone. The runtime and transformation paths encode distinct ownership, revision, atomicity, and resolution invariants; removing them without a call-graph and behavioral proof would be unsafe.
- The test extraction reduces production-module noise and makes the executable implementation easier to inspect. Further production refactoring is gated on compiler/test evidence and explicit call-graph proof.

## Pass 3 — Documentation consolidation

- Replaced the oversized documentation landing page with a compact authority map.
- Added a research archive index covering all research records present at the baseline.
- Updated the root README's stale Step 0.1 status language to point at the current roadmap and adaptive-resolution plan, without claiming M1 completion.
- Historical research records are preserved; no research file was deleted.

## Verification gates

The repository CI workflow runs Rust formatting, Clippy with warnings denied, all workspace tests, and GUI install/build checks. This branch must pass those checks before its cleanup is considered verified or eligible for merge.

A passing result verifies the cleanup against the selected baseline only. It does not certify that the wider project is M1-complete or close any adaptive-resolution/generalization gate not already recorded in the roadmap.
