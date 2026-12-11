# BCC208 — M1 Founder MreB Profile Integration Audit

**Date:** 2026-12-11  
**Status:** Audit complete; production integration target absent; no biological values selected.  
**Audited baseline:** PR #114 head `dfd6a2cd4b83655da124091fec4dc15e2758c337`.  
**Related work:** PRs #110–#114; BCC206–207; Issue #96.

## Finding

The repository does not currently contain a production M1 founder initializer. The existing founder module defines and validates a `FounderSeedEnvelope`, composes organism-owned state, and includes fixture construction inside tests. It does not provide a production constructor that selects the membrane, PG sacculus, MreB scaffold constituent, finite T0 quantities, or the complete approved physical structure bundle.

The MReB profile reference is therefore not merely disconnected from an existing initializer: the production initializer that should own the connection has not yet been implemented.

## Current code boundaries

1. `m1_catalog::mreb_reference` defines the E. coli K-12 slow-growth reference, explicit unresolved scaffold-incorporation and filament-organization states, and `MrebProfileBinding`. The binding resolves only an exact profile ID/version.
2. `ProfileDefinition` in `profile.rs` now owns an optional `MrebProfileBinding`. Its builder rejects a binding whose profile ID or version differs from the exact profile definition.
3. `validate_founder_profile` resolves the exact selected profile version and checks genome/profile binding, capabilities, structures, and machinery. It now also requires and resolves the exact MReB binding whenever the selected profile declares the MReB-like cortical network.
4. `FounderSeedEnvelope` and `OrganismStateAggregate` carry the actual founder state. No production M1 constructor currently assembles them from an evidence-backed profile.
5. PR #110 adds a separate structural-readiness gate on its own branch. It is not in the ancestry of PR #114, so the MReB integration work must preserve the existing PR dependency structure rather than silently treating #110 as merged.

## Required integration contract

The appropriate owner for the biological reference is the immutable, exact-version `ProfileDefinition`, not the founder's finite material inventory and not the renderer.

The next implementation should:

- Add an optional profile-owned `MrebProfileBinding` to `ProfileDefinition`, with a builder that rejects any binding whose profile ID or version differs from that exact definition.
- Expose a read-only accessor and make `validate_founder_profile` require the binding whenever the exact profile declares `MreBLikeCorticalFilamentNetwork`.
- Resolve the binding against the exact profile ID/version already selected by the run. Do not introduce latest-version fallback or a second profile-selection mechanism.
- Keep the evidence reference separate from the finite founder inventory. The approximately 17,000-molecule slow-growth estimate describes the total cellular pool; it is not the scaffold-incorporated amount and must not be used to seed a finite scaffold stock.
- Keep scaffold fraction and metric filament organization unresolved. A coarse architecture family is approved, but exact filament count, locations, lengths, cross-section, coverage, resistance and load share are not.
- Make mechanical readiness fail closed unless the scaffold fraction and required metric geometry are both resolved with provenance and uncertainty.
- Ensure the future production initializer cannot create positive constituent quantities, regional allocations, or renderer geometry from unresolved reference inputs. It must accept explicit, separately evidenced finite T0 inventory and profile geometry inputs or remain blocked.
- [x] Add profile-level tests for exact ID/version match, ID mismatch and version mismatch.\n- [ ] Add founder-validation integration tests for missing binding and exact binding resolution; add explicit tests proving unresolved scaffold inputs cannot enter a mechanical-ready path.

## Structural-readiness interaction

PR #110's structural gate requires positive composition for the MReB-like internal assembly. Because no evidence-backed scaffold-incorporated quantity or finite T0 stock has been selected, a production founder cannot honestly satisfy that positive-composition requirement yet. The correct result is a blocked/not-ready founder, not a fabricated placeholder quantity.

The profile-reference integration can be completed independently of the finite inventory decision. It will make the unresolved biological inputs explicit at the selected profile boundary, but it will not make the founder structurally ready or M1 executable.

## Recommended implementation order

1. Integrate `MrebProfileBinding` into `ProfileDefinition` and exact founder-profile validation.
2. Add a dedicated M1 founder-construction contract that consumes the already-selected exact profile and explicit seed inventory; initially it should report unresolved requirements rather than synthesize missing values.
3. Reconcile PR #110's structural-readiness gate with the #111–#114 MReB branch ancestry before opening a combined production-integration PR. Do not merge any PR without explicit approval.
4. Resolve scaffold incorporation and metric geometry through targeted evidence review; only then derive scaffold mass, topology, regional placement and mechanical resistance.
5. Complete finite T0 inventory and renderer snapshot/event integration after the authoritative engine state exists.

## Verification and scope

This checkpoint records the audit and the first code integration in PR #115. Exact-head CI passed the Rust engine and GUI typecheck/build jobs. It still does not provide a production initializer, founder-validation integration tests, finite founder inventory, scaffold geometry, mechanical resistance, or renderer proof.

**M1 remains NOT DEMONSTRATED.**
