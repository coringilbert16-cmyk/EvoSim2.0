# BCC35 — Founder Resource Quantities, Pool State Semantics and ATP Reserve

**Date:** 2026-12-04  
**Status:** Contract closure plus initial Rust state primitives; CI verification pending/unavailable. No founder values, biochemical routes or M1 viability claims.  
**Branch:** `implementation/step-0-foundation`  
**Authority:** EVO-MAT-001, EVO-ENER-001, MVS Step 6.3, MVS Step 7.2, BCC32–BCC34, Materials — Resource Families & Accounting and the Development Checklist.

## 1. Result

BCC35 resolves the quantity and state representation question without assigning one unit to each R-category.

**The resource category is a functional accounting class; the catalog-pinned material entry owns its identity and quantity basis.** A present R-pool is therefore represented by one or more distinct `MaterialInventoryEntry` records. Each entry retains its exact material ID/version and one existing `MaterialQuantity` basis (mol, kg or count). Unlike bases are never added together.

This is the smallest representation compatible with the approved model: ten agreed functional resource categories, mixed environmental materials, aggregate biological behavior, and explicit material conservation without molecule-by-molecule simulation.

## 2. Canonical quantity policy

Step 7.2 is authoritative:

- Use **mol** for a chemically defined compound where its molar identity supports that basis.
- Use **kg** for bulk mixtures, particles or non-molecular aggregates when mass is the appropriate conserved quantity.
- Use **count** for discrete entities where counting is the appropriate conserved quantity.
- The exact material definition/profile selects the basis. A functional R-category does not.
- Mass is not stored as a competing quantity when molar amount and the necessary material properties support deriving mass.
- Concentration is not a pool quantity; it requires a separately declared reference volume.
- Transfers and transformations preserve compatible bases. No unlike-basis addition or implicit conversion is allowed.

### 2.1 R1–R10 basis decision matrix

| Pool | Functional identity | Basis rule for a present constituent | What is not decided |
|---|---|---|---|
| R1 | Water | mol for chemically defined water | Founder amount, accessible fraction, exchange flux |
| R2 | Amino-acid building blocks | mol for each chemically defined amino acid; kg for a bulk amino-acid mixture when no constituent-level molar entries are represented | External source membership, profile composition, quantities |
| R3 | Functional proteins | mol only where a defined protein material has an appropriate molar identity; otherwise kg for an aggregate/heterogeneous protein material | Machinery class composition, target amounts, protein-specific definitions |
| R4 | Lipid precursors | mol for defined compounds; kg for bulk/heterogeneous precursor mixtures | Selected membrane route and precursor composition |
| R5 | Functional lipids | mol for defined lipid compounds; kg for aggregate/heterogeneous lipid material | Selected lipid species and membrane composition |
| R6 | Usable carbohydrates | mol for defined carbohydrate compounds; kg for bulk carbohydrate mixtures | D1 realizer, acquisition, glucose quantity and conversion routes |
| R7 | Stored carbohydrates | mol for defined storage compounds; kg for aggregate storage material | Storage chemistry, mobilization operation and reserve quantity |
| R8 | Structural carbohydrates | mol only where a defined compound basis is appropriate; otherwise kg for structural aggregate material | Structural material identity and its relationship to separate PG/other structures |
| R9 | Information-material precursors | mol for defined precursor compounds; kg for bulk/heterogeneous precursor material | Whether R9 is required for baseline M1 carrier maintenance; exact constituents and route |
| R10 | Heritable information-bearing material/state | Material-specific mol/kg/count basis only where the chosen physical carrier definition supports it | Carrier identity, amount, lifecycle/renewal demand; no sequence or nucleotide-level simulation |

This matrix is a **conditional selection rule**, not a claim that every pool currently has a selected material definition or a populated founder quantity. In particular, R8 is not synonymous with peptidoglycan; R10's abstract heritable information content is not itself an invented molar pool; and R9 precursors, the R10 physical carrier and opaque information content remain distinct.

## 3. ATP reserve contract

EVO-ENER-001 and Step 7.2 establish ATP as the single abstract intracellular spendable energy currency and specify amount of ATP in mol (or one consistently defined ATP-equivalent amount if a later profile explicitly requires that abstraction).

BCC35 selects the direct, typed **amount of ATP in mol** for the initial implementation:

- Exactly one organism-owned `AtpReserve`.
- Stored as `AmountOfSubstanceMol`.
- Finite and nonnegative by the existing quantity constructor.
- An explicit zero is a valid present reserve; it is not an absent or unresolved reserve.
- No second ATP balance may exist in a generic energy pool or structure.
- No ATP-to-joule conversion, energetic calibration, or biochemical stoichiometry is implied by this type.
- ATP production/consumption is still exclusively through later accounted operations.

A founder initializer must reject a missing/unresolved ATP declaration. A zero ATP reserve may initialize as an explicit state but will block any enabled operation whose required ATP debit cannot be met. The state type does not invent a positive startup reserve.

## 4. Presence, absence and unresolved semantics

Each R-pool category has exactly one declared state:

| State | Meaning | Representation |
|---|---|---|
| Present | Material stock is declared and owned by this pool | One or more material entries with exact material ID/version and quantity; zero quantity remains Present |
| Explicitly absent | The profile explicitly declares no stock for this pool | No material entries |
| Unresolved | The profile does not yet establish whether/how the pool is present | No material entries; never coerced to zero |

An empty `Present` collection is invalid: it would have no declared material or quantity. A zero amount is instead a material entry with a zero-valued typed quantity. Duplicate material ID/version entries within one pool are invalid; compatible entries should be consolidated by the owning state before publication.

Whether an absent or unresolved pool blocks initialization or a particular operation is determined by the selected profile and enabled-operation requirements, not by a universal assumption that all ten pools must be positive. Required unresolved state blocks the relevant gate. Explicit absence is a known fact and is handled against the same requirements; it is never silently treated as usable stock.

Provenance, approval status, profile scope and requiredness belong to the founder seed declaration/configuration envelope, not to the physical quantity itself. The newly added pool primitive does not replace those configuration responsibilities.

## 5. Rust source implementation

Added `crates/evosim-core/src/organism.rs` and exported it from `lib.rs`.

### 5.1 `InternalResourceType`

Defines exactly ten typed variants aligned with the approved vocabulary:

1. Water (R1)
2. AminoAcidBuildingBlocks (R2)
3. FunctionalProteins (R3)
4. LipidPrecursors (R4)
5. FunctionalLipids (R5)
6. UsableCarbohydrates (R6)
7. StoredCarbohydrates (R7)
8. StructuralCarbohydrates (R8)
9. InformationMaterialPrecursors (R9)
10. HeritableInformationMaterial (R10)

### 5.2 `ResourcePoolState`

Stores one category and `ResourcePoolContents`:

- `Present(Vec<MaterialInventoryEntry>)`
- `ExplicitlyAbsent`
- `Unresolved`

It reuses existing catalog-pinned `MaterialInventoryEntry` and `MaterialQuantity` rather than inventing a parallel quantity system. It rejects an empty Present list and duplicate material ID/version references inside the same pool. It permits heterogeneous valid bases as separate entries and does not add them together.

It does not yet validate that a material is biologically compatible with its R-category, or prevent the same material being assigned to two different pool categories. Those checks require the founder/catalog/profile ownership validator and must be implemented there before state publication.

### 5.3 `AtpReserve`

Wraps one `AmountOfSubstanceMol` and exposes checked addition/subtraction. It stores no joule value and has no independent duplicate energy balance.

### 5.4 Focused tests authored

- Exact ten-category vocabulary and ordinal mapping.
- Heterogeneous material entries preserve their own mol/kg quantity bases.
- Present zero remains distinct from explicit absence and unresolved.
- Empty Present and duplicate material/version entries are rejected.
- ATP reserve is molar, accepts explicit zero, and checked arithmetic rejects overdraft.

These are source test definitions only. No local Rust toolchain is available in the current execution environment; CI has historically returned failed jobs without step records or retrievable logs. **No test or build pass is claimed.**

## 6. Founder initializer contract carried forward

The future initializer must validate, before publishing any simulation:

1. Exactly one state record for each of the ten R-categories, with no duplicate category.
2. Each Present pool has at least one exact material ID/version entry.
3. No duplicate material ID/version inside a pool and no duplicate ownership of the same material quantity across pools, structures or separate acquired-material records.
4. Each quantity basis matches the exact material definition and selected profile.
5. Explicit zero, explicit absence and unresolved remain distinct.
6. Required unresolved fields and required explicit absences block the relevant readiness/operation gate; they are not rewritten as zero.
7. Exactly one finite nonnegative ATP reserve exists, including explicit zero as a valid value.
8. All quantities and provenance retain founder/profile/run references.
9. Every founder is validated in staged state; a failure publishes no partial founder set or occupancy projection.

The ten pool categories are the agreed functional vocabulary, not a demand that every pool be positive or that every pool have one material entry.

## 7. Nine-workstream balanced impact

| Workstream | BCC35 contribution | Still open |
|---|---|---|
| W1 Environment/world | Reuses exact catalog material references and existing world/configuration | Founder seed and occupancy materialization |
| W2 Material economy | Per-material quantity basis and R1–R10 pool-state semantics | Profile materials, composition, route compatibility and cross-owner uniqueness validation |
| W3 Energy | One molar ATP reserve; zero vs missing distinguished | Actual founder reserve, ATP production/consumption routes and energetic calibration |
| W4 Structures/interfaces | Prevents structure-owned material being duplicated as free pool stock | Aggregate structure composition and renewal |
| W5 Information/genetics | R9 precursors, R10 carrier and opaque payload kept distinct | Carrier identity, continuity and material demand |
| W6 Transformations | Pools have explicit state/quantity interfaces | D1/D2 execution, D4–D7 routes and transaction coordinator |
| W7 Lifecycle | Zero/absent/unresolved state can be evaluated against operation gates | Post-T0 D8 maintenance and founder continuity |
| W8 Spatial | Existing organism-owned spatial primitives remain reusable | Founder placement/occupancy staging |
| W9 Architecture/validation | Adds minimum typed resource and ATP primitives | Complete organism root, founder initializer, snapshot integration, CI diagnostics and executed tests |

## 8. BCC35 disposition

**Closed at contract/source-primitive level:**
- Category-specific quantity selection is replaced by per-material quantity basis.
- Existing `MaterialQuantity` (mol/kg/count) and `MaterialInventoryEntry` are reused.
- Present, explicit absence, unresolved and present-zero semantics are specified.
- ATP has one typed molar reserve distinct from material pools and joule accounting.
- Initial Rust types and focused test definitions are added.

**Still open:**
- Profile-specific material definitions, composition and founder quantities.
- Cross-pool/structure/acquired-material ownership validation.
- Material-to-R-category compatibility validation.
- Profile-specific requiredness and operation readiness gates.
- Founder provenance wrapper, complete organism state root and all-or-none initializer.
- Snapshot integration, transaction coordinator, D1/D2 and post-T0 maintenance.
- CI cause and actual execution outcome.

**Next safe step:** implement the founder seed declaration wrapper and cross-pool uniqueness/profile validation around these primitives, after actionable CI diagnostics are available. Keep exact biological values and route selection out of that structural pass. No Development Checklist completion count changes and no M1 viability claim.

## 9. CI verification follow-up — 2026-12-04

Push workflow run [#47457271047](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47457271047), triggered by the Rust module/export commits, completed with both jobs reporting failure: Rust engine and GUI typecheck/build. GitHub returned `steps: null` and `logs_url: null` for both jobs. The failing command and whether compilation/tests began remain unknown. No test/build pass is established and no specific source defect is inferred. The implementation remains unverified; CI observability is still the blocker.


## BCC36 — Organism resource aggregate and ownership validation — 2026-12-04
Canonical: `docs/research/BALANCED-CLOSURE-CYCLE-36-ORGANISM-RESOURCE-AGGREGATE-AND-OWNERSHIP.md`. Added `OrganismResourceState` with exactly ten `ResourcePoolState` records in canonical R1–R10 order and one required `AtpReserve`. Construction rejects incomplete/duplicate categories and duplicate material ID/version ownership across R-pools. This closes only internal pool-set completeness and cross-pool uniqueness. Material-to-category compatibility and uniqueness across structures/acquired material remain blocked until those state domains exist. Tests authored, not verified; CI logs unavailable. No complete organism root, founder initializer, checklist completion or M1 viability claim.
