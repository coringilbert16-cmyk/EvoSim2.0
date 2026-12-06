# BCC70 — Explicit phase-partitioned patch material inventories

## Implementation

`Patch` now optionally retains a phase-material ledger. Each `PhaseMaterialInventoryEntry` records an exact material definition ID, material version, physical phase, and typed `MaterialQuantity`. Supported physical allocation categories are aqueous, mineral solid, organic particles, and other occupied material.

The ledger is opt-in and has no inferred defaults. `with_phase_material_inventories` validates it against the patch's aggregate `MaterialInventoryEntry` list before attachment:

- every aggregate material ID/version must receive at least one phase allocation;
- every phase allocation must reference an existing aggregate material ID/version;
- material/version/phase entries must be unique;
- phase quantities must sum exactly to the aggregate quantity;
- amount, mass, and count remain distinct and cannot be converted or combined implicitly.

The aqueous accessor returns only explicitly allocated aqueous entries, and only when a complete reconciled partition exists. It does not claim that all aqueous material is chemically free, unbound, at a usable activity, or transportable. Those remain separate D1 evidence requirements. Phase volumes remain an independent ledger; a phase inventory does not infer phase volume, and phase volume does not infer material allocation.

Patch inventory replacement preserves and revalidates an existing phase partition. A replacement that no longer reconciles is rejected.

## Tests added (not executed)

- Exact-version aggregate inventory split between aqueous and organic-particle phases; aqueous accessor returns only aqueous share.
- Incomplete, duplicate, and quantity-mismatched allocations are rejected.
- Amount-versus-mass mismatch is rejected without conversion.

## Scientific and scope boundary

No glucose quantity, aqueous fraction, partition coefficient, molar mass, concentration, activity coefficient, transport rate, or species-specific parameter is selected. In particular, mass-to-mole conversion remains unavailable without an approved, compatible molecular-mass property. The phase ledger is accounting evidence, not a biochemical availability or transport law.

## Verification

Source and test additions were committed. GitHub Actions execution remains unavailable under the current usage limit. No compile or test pass is claimed.

## Next

Bind D1's external free-substrate evidence to this authoritative aqueous phase allocation, with an exact material ID/version and a separately justified free/unbound fraction or direct free-substrate measurement. Then bind internal substrate to authoritative organism compartment inventory and volume. Do not treat the total aqueous allocation as free substrate without that additional evidence.
