# BCC112 — Profile-time seed-stock quantity sufficiency

**Date:** 2026-12-07  
**Status:** IMPLEMENTED; CI verification pending.  
**Authority:** BCC109 finite T0 stock allocation, BCC110 constituent-specific required quantities.

## Change

Moved the seed-stock allocation-vs-required-quantity check into the profile contract itself. A `TargetDemandSeedStockBinding` is now rejected unless:
- the exact constituent identity is declared and execution-ready;
- the matching `ConstituentRequiredAmount` parameter exists, is execution-ready and its exact domain/subject slot is independently required;
- the allocated quantity is at least the required quantity on the same quantity basis.

Under-allocation and incompatible basis both fail closed. Founder preflight retains its independent candidate-level checks for exact acquired-material inventory, provenance and total reserved stock.

## Regression

The BCC109 founder fixture now verifies:
- a synthetic allocation above the required constituent amount is accepted by the profile contract;
- an underfunded allocation is rejected during profile construction;
- an allocation on a different quantity basis is rejected during profile construction;
- an allocation exceeding the candidate's acquired stock remains rejected by founder preflight.

Synthetic values are used only for contract tests; they are not M1 biological amounts.

## Boundary

This prevents invalid seed-stock supply bindings from entering an otherwise valid profile. It does not adjudicate external scientific evidence, chemical usability or accessibility, nor does it close transformation-output quantity sufficiency, runtime cumulative target fulfillment, D4–D7 routes or founder viability.

**Verification:** CI #2449 / run ID 47882919864 passed formatting, Clippy with warnings denied, all **309 workspace tests**, and GUI typecheck/build.
