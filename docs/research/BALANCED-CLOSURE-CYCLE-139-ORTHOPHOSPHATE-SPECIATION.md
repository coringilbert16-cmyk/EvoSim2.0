# BCC139 — Evidence-gated orthophosphate aqueous speciation

**Date:** 2026-12-07  
**Status:** Shared chemistry helper implemented and CI verified; not yet wired to environmental source inventories or D4 uptake.

## Implemented model

Added `crates/evosim-core/src/orthophosphate.rs` with a profile-scoped, snapshot- and patch-bound orthophosphate speciation state. The caller supplies:
- total finite orthophosphate amount in the local aqueous patch;
- that patch's pH at the pinned snapshot;
- three profile-scoped, approved/derived conditional dissociation constants (pKa1, pKa2, pKa3).

The helper computes the four aqueous forms H3PO4, H2PO4-, HPO4²- and PO4³- from the triprotic acid equilibrium and returns a quantity for each. The pKa values are never hardcoded in the runtime module. They must be supplied as evidence and match the exact profile. The resulting distribution is pinned to the profile, snapshot and patch.

## Tests and verification

Tests verify the pH 7 distribution, acid/base limiting behaviour, conservation of the total phosphate amount, zero-total behaviour, invalid pKa ordering, unresolved evidence rejection and profile-scope mismatch. CI #47953486343 passed formatting, Clippy, all 358 workspace tests and GUI typecheck/build.

The test pKa values (2.15, 7.20, 12.35) are illustrative conditional inputs, not selected M1 constants.

## Boundaries

- The calculation does not infer local pH or phosphate total, replenish the finite pool, or create environmental material inventory entries.
- The model uses conditional pKa values supplied by the selected profile. Activity/ionic-strength and temperature effects must be reflected in those evidence-backed conditional constants; the helper does not invent correction factors.
- The helper does not select H2PO4-/HPO4²- transporter specificity, transporter identity, ATP-per-extent cost, kinetics or source stock.
- Exact material-definition IDs/versions for each species and integration with D4 environmental debit/acquired-material credit remain open.

This implements the speciation calculation needed for the approved orthophosphate strategy without silently choosing environmental conditions or uptake chemistry.


## Proton-equivalent boundary

The speciation state also reports the phosphate-bound proton equivalents relative to fully deprotonated PO4³-. This makes the protonation burden explicit for downstream environmental accounting. The helper does not silently debit or replenish a buffer/proton pool; the finite local buffer inventory and pH response must be reconciled by the environment model before claiming closed phosphate chemistry.


## CI verification

The initial speciation helper and proton-equivalent reporting passed CI run #47953783142: formatting, Clippy, all 358 workspace tests and GUI typecheck/build. Tests cover pH-dependent species distribution, total-phosphate conservation, bound-proton reporting, unresolved evidence, profile mismatch, invalid pKa ordering and zero total.
