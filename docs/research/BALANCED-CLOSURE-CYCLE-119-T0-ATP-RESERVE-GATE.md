# BCC119 — Explicit positive T0 ATP reserve gate

**Date:** 2026-12-07  
**Status:** Implemented; CI verification pending.

## Finding

The approved M1 founder baseline requires a finite ATP reserve at T0. The state model already retained ATP as an explicit quantity, but `M1BaselineRequirements` did not reject a zero reserve. This allowed a candidate with no initial ATP to pass that part of qualitative founder readiness despite ATP being a required bootstrap resource.

## Change

Added `FounderRequirementBlocker::AtpReserveNotPositive` and `FounderStateDomain::EnergyReserve`. M1 founder readiness now blocks a non-positive explicit ATP reserve. Regression tests verify zero is blocked and a positive explicit reserve clears this particular gate.

## Scientific boundary

This is a presence/positivity gate only. It does not select an ATP quantity, assert that any positive quantity is sufficient, or prove that the founder can bootstrap ATP-generating metabolism. Quantitative sufficiency still requires a complete bootstrap dependency graph, operation costs, time/rate assumptions and evidence-backed ATP demand. Unknown costs remain unresolved, not zero. ATP remains separately accounted from material inventories.
