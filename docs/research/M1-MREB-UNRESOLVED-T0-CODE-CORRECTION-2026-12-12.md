# M1 MReB unresolved T0 composition — implementation correction

**Date:** 2026-12-12  
**Status:** Implemented on a focused branch; CI verification pending.  
**Scope:** Remove the unsupported positive MReB scaffold inventory while retaining the approved coarse architecture and profile-scoped molecular reference.

## Decision preserved

BCC206 approves approximately 17,000 total cellular *E. coli* K-12 MReB molecules per cell as a slow-growth profile reference. It explicitly does not resolve the scaffold-incorporated fraction. BCC207 separately leaves metric filament organization unresolved. Neither value may be inferred from total abundance, in-vitro polymerization, membrane association, or another species' assembly fraction.

## Code change

- Removed the 8,000-molecule T0 scaffold constant and positive material-entry builder.
- The founder structural baseline now creates the MReB-like cortical architecture with `StructureComposition::Unresolved`.
- The profile-scoped MReB material identity remains in the catalog as a reference identity; catalog membership does not create inventory.
- The existing `OrganismStructureState::is_locally_resolved` contract now correctly reports the founder's structure set as unresolved when this required structure has no supported composition.
- Existing founder readiness logic already emits `StructureCompositionUnresolved(InternalAssembly)` for this condition. No parallel readiness mechanism was introduced.

## Regression coverage

The baseline tests now assert:
1. the MReB-like architecture remains present;
2. its composition is explicitly unresolved;
3. the strict structure aggregate is not locally resolved;
4. the finite structural material-owner list contains membrane and PG allocations only, with no MReB scaffold inventory.

## Remaining blockers

- MReB scaffold fraction and metric organization remain unresolved; mechanical readiness must remain blocked.
- Membrane PE/PG/cardiolipin allocations remain provisional and require applicability review for the synthetic founder.
- The PG carrier estimate remains a whole-cell *E. coli* reference extrapolation requiring applicability review.
- This change does not complete founder T0 inputs, biological process execution, damage/repair, renderer publication, or M1.

**Acceptance status: M1 NOT DEMONSTRATED.**
