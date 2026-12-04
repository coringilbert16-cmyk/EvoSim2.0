# Coarse-Grained Implementation Refinement — 2026-12-04

**Status: APPROVED AND RECORDED**

## Governing rule

Research may be molecularly and enzymatically detailed where needed to establish biological plausibility. The simulator represents only the least detailed functional, material, energetic and spatial state sufficient to preserve consequential behavior and evolutionary flexibility. Supporting research detail is not automatically runtime state.

## Binding invariants

- Preserve matter and constituent conservation, chemical compatibility, explicit inputs/outputs/coproducts, finite resources, energy effects, dependencies and single authoritative ownership.
- Preserve AUD-089 atomic commits, provenance, failure behavior and transaction traceability.
- Unknown required effects remain unresolved, never silently zero.
- Do not create duplicate state for derived quantities or metadata.
- Keep heritable alternatives and compatible evolutionary transitions available; do not hard-code one biochemical route without evidence and approval.
- Refine resolution only when a concrete modeled outcome cannot be represented at the current level. Record the outcome, insufficiency, minimum added state, accounting/dependency impact, cost and validation.

## PG resolution

AUD-126's approved Lactococcus lactis-like PG chemotype remains a coarse-grained chemical/structural descriptor. The simulation retains one aggregate structure-owned sacculus, typed aggregate precursor classes, aggregate functional machinery and explicit conservation/energy/ownership effects.

AUD-129 carrier representation is simplified: retain one conserved aggregate carrier-equivalent quantity partitioned only into the minimum accounting states required to distinguish available, engaged and recovery/recycling carrier. Do not model individual carrier molecules, polymer repeats, strands, stems, cross-links, or each named lipid intermediate as agents or default state. Named UDP-linked precursors and detailed pathway intermediates remain research descriptors unless a concrete outcome requires separate state. Carrier scaffold is reusable and must not be consumed per PG repeat; cargo and carrier ownership must never be double-counted.

## Membrane resolution

Named FASII enzymes and candidate phospholipid-synthesis components remain supporting research evidence, not individual simulation entities. The simulation-facing abstraction is an aggregate lipid-production/renewal capability with compatible aggregate input classes, output lipid material, coproduct disposition, energy and redox requirements, machinery capability, dependencies and lifecycle effects. Alternative supported routes remain evolvable. No exact route, enzyme inventory, kinetic law, stoichiometry, coefficient or M1 viability claim is approved here.

## Mathematical boundary

Use operation-level state-effect and material/energy balances sufficient to enforce conservation and feasibility. Do not introduce enzyme kinetics, molecular populations or pathway intermediates solely because literature names them. Numerical coefficients are required only when supported and needed for a modeled outcome; unresolved values remain explicitly unresolved.

## Status reconciliation

- AUD-126: approved reference chemotype; earlier proposal wording is superseded.
- AUD-127 and AUD-128: approved governing coarse-graining and state-ownership rules; unchanged.
- AUD-129: approved aggregate PG model; carrier-state detail simplified by this refinement.
- AUD-130: approved cross-subsystem reconciliation; unchanged.
- Membrane Cycle 7 enzyme inventory remains research-only; proposed route family is not newly approved by this refinement.

The live planning board contains the authoritative AUD-126–130 cards and the new AUD-131 record. The current GitHub repository exposes the Master Charter, the uniform patch-depth decision and the Step 0.1 reconciliation record, but no Decision Status Register or Transformation Matrix Register at the previously cited paths. This change therefore updates the existing Master Charter and adds this refinement record; it does not claim to have edited missing register files. Confirm canonical paths or restore those files before declaring full register synchronization.

No runtime implementation, tests, pathway closure, quantitative chemistry or viability proof is claimed.
