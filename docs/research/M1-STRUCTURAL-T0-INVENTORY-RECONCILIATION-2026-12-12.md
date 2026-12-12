# M1 structural T0 inventory reconciliation — 2026-12-12

**Status:** Implementation correction prepared; CI verification pending.  
**Scope:** Remove unsupported positive material quantities from the M1 founder structural baseline and require explicit profile-owned structural inputs before strict initialization.

## Governing decisions

- **BCC98 / board Step 7.11B.3N:** geometry supplies reference envelope area only. Effective membrane dry areal mass, membrane composition and material coefficients remain unresolved. The E. coli B/r lipid percentage is comparator-only.
- **BCC7:** lactic-acid-bacterium-like membrane evidence supports candidate lipid families, not an exact universal ratio or closed synthesis route.
- **BCC145 / BCC170:** first-profile mDAP PG chemotype and succinylase supply-route family are selected. This does not select PG quantity, repeat-unit count, wall thickness, cross-link density or finite precursor inventory.
- **BCC203:** the first localized PG repair deficit must come from an actual committed damage operation. Do not infer it from capsule area, patch count, wall thickness, areal density or guessed repeat-unit/cross-link counts.
- **BCC206–207:** the MReB-like architecture is approved, but scaffold-incorporated fraction and metric filament organization remain unresolved.
- **BCC98:** a positive PG carrier is a qualitative requirement; its numerical T0 amount is unresolved.

## Removed assumptions

The founder baseline no longer seeds:
- a 75/20/5 PE/PG/cardiolipin mixture or any other positive membrane lipid count;
- 2,010,619 PG repeat units from an E. coli areal-density extrapolation;
- a 150,000-equivalent UndP/UndPP carrier pool from a whole-cell E. coli estimate;
- any positive MReB scaffold amount.

These estimates remain traceable reference evidence where useful, but they are not production T0 inventories.

## Structural representation

The architecture-only builder preserves the cytoplasmic-membrane bilayer, PG sacculus shell and MReB-like cortical network. Each structure has `StructureComposition::Unresolved`; the PG structure has no regional material allocation; the PG carrier state is unresolved. The geometry and surface-condition region remain available as structural declarations, not as inferred material amounts.

The strict builder now accepts a typed `M1FounderStructureT0Inputs` bundle. It requires positive caller-supplied membrane, PG and MReB compositions, an exact PG regional partition, and a positive finite PG carrier pool. The initializer consumes this bundle instead of creating a hidden carrier default and rejects unresolved structure state. Material provenance and exact catalog validation remain owned by the existing founder contracts.

## Tests added

- Architecture-only construction preserves all three structures while leaving their compositions and carrier unresolved.
- Strict construction rejects unresolved composition even when a positive carrier fixture is supplied.
- Strict construction rejects missing PG regional allocation.
- Test-only positive fixture inputs prove that the existing exact PG regional partition contract still supports a complete structural set when explicit inputs are supplied.

Test fixtures are implementation-contract checks only; they do not select biological quantities or approve production inventories.

## Remaining work

1. Establish evidence-backed membrane material basis and composition for the synthetic founder.
2. Establish PG quantity and regional partition without using geometry as an unsupported repair-demand coefficient.
3. Establish finite carrier quantity and its available/engaged/recycling state.
4. Resolve MReB scaffold incorporation and metric geometry before deriving mechanical resistance.
5. Complete machinery, ATP, source and bootstrap inputs; then execute metabolism, damage and repair in the authoritative runtime and render the founder.

**M1 remains NOT DEMONSTRATED.**