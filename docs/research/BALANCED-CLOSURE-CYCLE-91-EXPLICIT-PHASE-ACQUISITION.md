# Balanced Closure Cycle 91 — Explicit phase for acquired-material source debits

**Record:** BCC91-D4-ACQUISITION-PHASE-01  
**Date:** 2026-12-07  
**Scope:** Ensure the generic environmental-to-acquired-material transfer primitive names the environmental phase from which its material is acquired.

## Change

The public generic environment-to-acquired transformation regression previously declared its source at the unqualified `EnvironmentalMaterial` location. The definition now uses `EnvironmentalMaterialInPhase(Aqueous)`. This makes the phase part of the versioned input-port contract rather than inferring it from aggregate environmental stock.

The existing public integration test verifies the source material aggregate inventory and the matching aqueous phase allocation are both debited, while the organism's single acquired-material inventory receives the identity-preserving credit. The insufficient-source regression continues to exercise failure through the same declared phase-specific source path.

CI run **#2255** passed on commit `052e5a6ff545999f69787001d3328c391fd3e9d2`:
- Rust engine checks — passed
- GUI typecheck and build — passed

## Scope boundary

This is a generic, synthetic transfer regression, not a completed biological D4 route. The fixture uses the test lactate-equivalent material; it does not select N/P/S source forms, transport machinery, environmental bioavailability, provenance policy, kinetic response, or energy coupling. It demonstrates phase-explicit source accounting and identity-preserving acquired-inventory credit only.

D4 still needs profile-specific source repertoire and acquisition-capability/evaluator contracts. The existing matrix requirements remain binding: preserve full represented source composition, debit all represented co-constituents with the source material, do not process or selectively cleave material during acquisition, retain one authoritative acquired-material inventory, and commit source debit plus destination credit atomically.

No new biological parameters or source-form assumptions were introduced.
