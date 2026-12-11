# M1 Synthetic Lake — T0 Environmental Profile and Finite-Source Design

Date: 2026-12-10  
Status: approved environment concept; parameterization and D6 budget in progress  
Scope: M1 first-profile environment supporting the selected FM / D1–D8 route and first mDAP-based peptidoglycan maintenance target.

## 1. Governing decision

M1 uses a **fictional, purpose-designed lake environment**. It is not required to reproduce Lake Zurich, Lake Au, or any other single natural site. Real-world measurements are evidence and plausibility references only. They do not constrain all selected materials to have co-occurred in one water sample.

Each field must be identified as one of:
- **Approved scenario value** — explicitly approved and eligible for production initialization.
- **Derived value** — calculated from an approved value and documented conversion.
- **Design candidate** — a proposed synthetic parameter, not yet approved for production.
- **Unresolved** — no value is selected; must not be interpreted as zero or unlimited.

No concentration may be presented as a natural observation unless it is actually measured for that analyte and site. A design candidate may be deliberately unlike a natural lake if the reason is explicit.

## 2. Fixed environment contract

| Parameter | T0 value | Status / notes |
|---|---:|---|
| World topology | Radius-15 axial hex disk; 721 patches | Approved |
| Layers | One patch thick | Approved; future stacking remains supported |
| Aqueous volume | 1.0 nL per patch; 721 nL total | Approved |
| Patch depth | 100 µm | Approved |
| Patch area | 10,000 µm² | Approved |
| Centre spacing | 107.4569931823542 µm | Derived from regular-hex geometry |
| Temperature | 20 °C | Approved scenario condition |
| pH | 7.2 | Approved scenario condition |
| Pressure | 101.325 kPa | Approved scenario condition |
| Boundary | Closed finite world | Approved |
| Suspended mineral solids | Absent at T0 by profile policy | Approved; later addition supported |
| Suspended organic particles | Absent at T0; dissolved organics remain aqueous | Approved |
| Other non-aqueous environmental occupancy | Absent at T0 | Approved |
| Founder body volume | Sub-grid for environmental patch-volume accounting | Approved; intracellular inventory remains organism-owned |
| L-aspartate | 663 patches at 2 nM; 58 hotspots at 15 nM | Approved; synthetic spatial field retaining Lake Zurich evidence provenance |
| L-aspartate total | 2.196e-15 mol across world | Derived from 1.0 nL/patch; does not imply uptake |

The aspartate field is immutable in this work unless the owner explicitly changes it.

## 3. Environmental material parameter matrix

This matrix separates what exists outside the founder from what the founder can acquire. Concentration is not uptake flux. An environmental inventory cannot be consumed until an evidenced, enabled acquisition operation transfers material to an organism-owned pool.

| Material / family | Intended role | T0 source class | Parameter status | Required closure before production field |
|---|---|---|---|---|
| D-glucose | Carbon and energy entry to D1/D2; central-carbon precursors | Finite environmental stock | Design candidate; no numeric value selected | Select concentration and spatial policy; close glucose access/realizer contract; derive finite total and carbon allocation |
| L-aspartate | DAP common-spine substrate | Finite environmental stock | Approved 2 nM background / 15 nM hotspots | Stock closed; uptake remains disabled pending a validated transporter response law |
| L-glutamine | Candidate nitrogen/amino-acid source; GlnPQ-like uptake direction | Finite environmental stock | Design candidate; no numeric value selected | Select species-specific stock; establish compatible acquisition operation and ATP debit; prevent double-counting downstream glutamate |
| L-glutamate | DapC transamination substrate; possible nitrogen/carbon pool | Environmental stock or internally synthesized pool, but never both without explicit allocation | Unresolved | Select source strategy and quantity; close uptake or synthesis; account for 2-oxoglutarate |
| Orthophosphate / phosphate species | Phosphorylation, nucleotide and membrane precursor supply | Finite environmental stock | Design candidate; no numeric value selected | Select exact aqueous species/speciation convention at pH 7.2; close uptake contract and ATP cost; reconcile Pi coproducts |
| Ammonium (NH4+/NH3 convention) | Candidate inorganic nitrogen source | Finite environmental stock | Design candidate; no numeric value selected | Select exact species convention, concentration and acquisition/assimilation route |
| Sulfate (SO4²−) | Candidate inorganic sulfur source | Finite environmental stock | Design candidate; no numeric value selected | Select exact species convention, concentration and reduction/assimilation route |
| Mg2+ | Candidate retained catalytic cofactor for LysC and general enzyme chemistry | Finite environmental stock → retained organism-bound pool | Unresolved | Select occupancy and binding contract; distinguish free dissolved amount from enzyme-bound amount |
| PLP(2−) | Retained DapC catalytic cofactor | Founder-seeded or synthesized retained pool | Unresolved | Select occupancy/source class, finite amount and renewal; not a net debit per catalytic turnover by default |
| Zn2+ | Retained DapE catalytic metal | Finite environmental stock → retained organism-bound pool | Unresolved | Select mono-/dinuclear occupancy convention, finite amount and renewal |
| Water / protons | Solvent and reaction participants | Aqueous phase plus reaction bookkeeping | 1.0 nL aqueous phase approved; reaction stoichiometry unresolved per exact ionic reactions | Declare solvent contract and balance explicit reaction water/proton participants without double-counting bulk solvent |
| Dissolved inorganic ions / osmotic background | Maintain coherent aqueous environment and ionic conditions | Finite environmental stocks | Unresolved | Define only ions required by selected transporter/enzyme contracts and charge/osmotic consistency; avoid unnecessary full-medium recipe |

**Important:** no environmental numeric values are selected for glucose, glutamine, glutamate, phosphate, ammonium, sulfate or free Mg2+ by this document. The project owner approved the synthetic-environment framework, not a particular nutrient recipe.

## 4. Organism-owned pools — separate ledger

These are not environmental patch fields. They must be represented under founder or organism ownership, with finite initial amounts and explicit transformations.

| Pool / material | Owner / source class | Closure rule |
|---|---|---|
| ATP / ADP | Founder-seeded finite startup pool plus internally regenerated pool | Derive the minimum positive T0 reserve from the dependency graph required before the first energy-generating D2 transaction. Do not choose an arbitrary ATP seed. Preserve D1 direct ATP effect = 0 and D2 abstract net +2 ATP per glucose-equivalent. |
| NADPH / NADP+ | Organism-owned finite redox pool; internally regenerated candidate | Close exact oxPPP and downstream reaction stoichiometry, pool balance and competing demands. Do not infer a yield from pathway labels. |
| Pyruvate | Internally produced central-carbon intermediate | Close glucose-to-pyruvate route and allocation to DapA versus other required sinks. |
| Succinyl-CoA / CoA | Internally produced activated intermediate and reusable cofactor state | Close synthesis, finite pool, CoA regeneration and succinate disposition. |
| F6P, PEP, acetyl-CoA, malonyl-CoA, glycerol-phosphate | Organism-owned intermediates for selected Glm / membrane route | Include only where required by the selected first maintenance route; close exact transformations and finite allocation. |
| UTP / UDP-GlcNAc / UDP-MurNAc intermediates | Founder-seeded finite nucleotide pool and/or internally synthesized pathway products | Choose one explicit startup strategy; complete MurA/B and MurC–F identities, balances and capabilities before use. |
| D-Ala, D-Ala-D-Ala, D-Glu, L-Ala and mDAP | Finite environmental source and/or organism-owned synthesis/conversion products | Close stereochemistry, exact species, synthesis/uptake route and finite demand for the selected PG target. |
| Undecaprenyl carrier, lipid I / lipid II | Retained carrier and internally generated loaded states | Pin exact carrier identity, MraY/MurG route, carrier recycling, translocation and assembly/turnover bookkeeping. |
| CoA, 2-oxoglutarate, succinate, ADP, Pi, NADP+, diphosphate and carrier states | Explicit reaction products / reusable or accumulating residuals | Every product must have an owner and declared reuse, accumulation or sink. No implicit disappearance. |

## 5. Parameter selection method

Do not choose arbitrary concentrations or simply take the highest published values. Close the profile in this order:

1. **Fix the first maintenance target and its demand basis.** State the amount of mDAP-PG target required per founder/maintenance interval, and the exact route boundary.
2. **Close exact reaction participants and stoichiometry** for the selected path, including charge/protonation convention, water, ATP/ADP/Pi and redox effects.
3. **Derive minimum intracellular startup pools** from the actual dependency graph before the first internally regenerated pool becomes available.
4. **Derive environmental source requirements** from the finite target demand plus explicit acquisition/assimilation losses, where those losses are evidenced. Do not insert assumed uptake efficiency.
5. **Choose synthetic environmental concentrations** with a deliberate finite safety margin over the derived accessible demand, documenting the margin as a scenario parameter rather than a biological measurement.
6. **Assign spatial distributions** only where a mechanism or experiment needs them. Keep the already-approved aspartate pattern unchanged. A uniform background is the default for other fields unless an explicit hotspot hypothesis is part of the experiment.
7. **Run whole-world conservation checks** across environmental stocks, organism-owned pools, retained cofactors and coproducts. A field may be populated only after its source, owner, accessibility and finite amount are all explicit.

## 6. Exact concentration-to-inventory conversion

Each patch contains 1.0 nL = 1.0e-9 L of aqueous phase.

For concentration C in mol/L:
- Per-patch amount: n_patch = C × 1.0e-9 mol.
- Uniform 721-patch amount: n_world = C × 721e-9 mol.
- Molecules per patch: N_patch = n_patch × N_A.

Useful scale: a uniform 1 nM field contains 1.0e-18 mol (~6.022e5 molecules) per patch and 7.21e-16 mol (~4.34e8 molecules) across the world. These are conversion factors, not proposed nutrient levels.

For nonuniform fields, compute the total from the explicit per-patch assignments; do not multiply a hotspot concentration by all 721 patches.

## 7. Evidence use and provenance rules

- Evidence can establish plausible analyte identity, observed concentration ranges, temporal variability or accessibility caveats.
- Evidence from a different lake, analyte fraction or assay cannot be relabeled as the selected M1 species.
- Total DFAA is not a glutamate or glutamine concentration.
- Total dissolved hexoses are not a glucose-specific concentration.
- SRP or total phosphorus is not automatically free, bioavailable orthophosphate.
- A chemically measured dissolved stock is not equivalent to biologically accessible stock.
- Synthetic design parameters need no claim of direct natural observation, but must have a rationale and be labeled as design choices.
- Retain per-material provenance; do not claim the entire synthetic profile was observed at one site.

Existing evidence candidates retained for context:
- Eutrophic Lake Stocksee glucose observation converts to approximately 100 nM glucose in the sampled water; it is a single-site measurement and not an uptake law.
- Productive Danish lakes show high total DFAA and glutamate among abundant amino acids, but accessible data do not give an individual glutamate stock.
- Cross-lake radiobioassay data report dissolved bioavailable phosphate 27–885 pM (mean 174 pM); this is context, not a selected eutrophic M1 concentration.
- Existing Lake Zurich aspartate provenance remains attached only to the approved aspartate field.

## 8. Production and execution gates

The current production world builder materializes only the approved L-aspartate field. This document does not authorize other fields to be populated.

D6 remains non-executable until all of the following are closed:
- Exact, versioned material identities for the selected D6/PG path, including missing MurA/B and MurC–F participants and membrane carrier states.
- Complete balanced reaction definitions under a consistent ionic convention.
- Finite environmental stocks and organism-owned startup pools.
- Validated acquisition operations and their exact energy/ion coupling.
- Retained cofactor occupancy, ownership and renewal.
- Enzyme/catalyst capability and finite operation constraints.
- Explicit coproduct/residual disposition.
- Atomic commit, conservation and failure rollback tests across the selected route.

Do not expand the inventory into all possible cell chemistry. Cover only the selected FM/D1–D8 route and its first feasible maintenance target. Unselected pathways and D9/D10 remain outside this minimum.

## 9. Immediate next work

1. Audit the first-maintenance target and dependency graph to determine a finite, quantitative demand basis.
2. Close the missing exact PG precursor identities and reaction balance only for the selected mDAP route.
3. Derive startup ATP/redox/cofactor requirements from that graph.
4. Use those demands to choose the first numerical synthetic nutrient fields, then implement the fields through the generalized patch-material API.
5. Validate whole-world conservation and runtime uptake separately from field initialization.


## 10. First-maintenance demand audit — current blocker

The source/precursor inventory identifies the first-profile mDAP succinylase route, but it does not define a numeric amount of peptidoglycan to synthesize per founder or per maintenance interval. The D6 budget therefore has no defensible target quantity from which to derive substrate demand.

The following distinctions are mandatory:
- **Structural target:** the selected mDAP-containing peptidoglycan chemotype and required precursor sequence.
- **Maintenance demand:** the amount of new wall material required over a defined interval to offset turnover/expansion and preserve the chosen founder state.
- **Founder startup inventory:** any finite pre-existing intracellular pool at T0; not environmental stock.
- **Environmental replenishment:** finite source material that can actually be acquired through an enabled, evidenced operation.
- **Catalytic machinery:** enzyme/cofactor occupancy and turnover capacity; not consumed stoichiometrically unless a reaction or damage/renewal model says so.

No numeric maintenance demand can be derived from the present record because it does not yet pin:
1. Founder envelope geometry / wall surface area and wall thickness or equivalent PG areal density.
2. The target state over the maintenance interval (static survival/repair versus growth or division).
3. The fraction and rate of wall turnover/repair, if any.
4. The amount of UDP-MurNAc-pentapeptide and carrier cycling needed for that target.
5. A finite interval and the route-specific enzyme/catalyst operation limits.

Do not substitute a generic bacterial cell volume, a literature-average growth rate, or a guessed wall turnover rate. The founder body is sub-grid only for **environmental patch volume accounting**; that convention does not specify cell shape, envelope area, wall mass or biosynthetic demand.

### Minimum closure strategy

Use the least ambitious first target that is consistent with the project’s approved viability scope:
- Define a **single-founder, non-dividing maintenance interval** first; do not silently assume exponential growth or cell division.
- Derive envelope demand only after the founder geometry and wall representation are pinned in the organism model.
- If the current model intentionally has no explicit cell-envelope geometry or wall mass, keep the first maintenance target symbolic and make that model limitation explicit rather than fabricating a physical amount.
- Close the exact MurA/B and MurC–F participants and balanced reactions for the selected mDAP route, then derive a stoichiometric precursor-per-target-unit vector.
- Keep carrier and enzyme/cofactor pools catalytic/retained and account for their finite occupancy and renewal separately from PG monomer consumption.

**Current conclusion:** the synthetic lake framework is ready to host finite environmental fields, but numerical source concentrations cannot yet be selected responsibly. The next blocking model decision is not which lake to imitate; it is the first-founder envelope/maintenance target and its demand basis. Once that is defined, nutrient stocks can be chosen as explicit synthetic design parameters with finite safety margins and audited source/uptake contracts.


## 11. Cell wall as an explicit dynamic structure and renderer contract

The cell wall is a first-class biological structure and a primary visual feature of the M1 organism. It must not be represented as a static outline, a generic integrity score, or a renderer-only effect. The simulation's authoritative structure state must determine the wall shown by the renderer.

### 11.1 Biological and state ownership

- The wall is an organism-owned, material-bearing structure. Its incorporated material is owned by the wall structure, not simultaneously counted in free internal pools, acquired-material inventory, or the reusable PG carrier.
- The initial prokaryotic profile uses the selected mDAP-containing peptidoglycan sacculus as its external support structure, distinct from the selective cytoplasmic membrane. The general Structures foundation remains capable of ordered multilayer envelopes and profile-specific alternatives.
- Keep the reusable undecaprenyl carrier and its available / engaged / recovery partitions separate from material incorporated into the sacculus. Carrier cycling changes carrier state; it does not directly add or remove wall mass.
- The wall's physical integrity and functional condition remain separate state axes. A wall may be locally damaged while retaining partial barrier/mechanical function; a functionally impaired wall is not automatically mass-depleted.

### 11.2 Explicit structural description

A resolved wall representation must expose enough state to determine, at the selected abstraction level:

1. **Geometry:** three-dimensional envelope surface or an equivalent profile-defined geometric representation; position relative to the organism body and membrane; local thickness or areal-density representation; and any supported curvature, bulges, constrictions, openings or deformations.
2. **Extent:** total represented surface area and wall extent, with a defined mapping from the organism's explicit spatial footprint/body geometry. Founder sub-grid environmental accounting does not define this geometry.
3. **Composition:** exact profile-pinned material identities/versions and finite incorporated quantities, with a declared quantity basis. Aggregate composition is acceptable; molecular agents and molecular coordinates are not required.
4. **Organization:** the profile's peptidoglycan chemotype and the represented level of glycan continuity, peptide-stem/cross-link organization, local defects and any additional support layers. Do not imply that an aggregate material vector alone describes topology.
5. **Mechanical/functional state:** only properties needed by enabled operations, such as local integrity, deformation response, barrier/support function and failure thresholds. Coefficients and laws remain unresolved until evidence-backed and profile-pinned.

The model may begin with a compact aggregate or field representation rather than molecule-by-molecule strands, but it must not discard the geometry/topology information required to calculate a wall change or render that change faithfully.

### 11.3 State-changing processes and their geometric consequences

Every wall change must be caused by an explicit, validated biological operation and committed through the shared transformation/atomic-commit path. At minimum, distinguish:

- **Insertion / synthesis:** new precursor-derived material is incorporated at declared locations; local wall extent, thickness/areal density, composition and topology change consistently.
- **Polymerization and cross-linking:** glycan and peptide connectivity change. These may strengthen or reorganize the wall without being equivalent to simply increasing total mass.
- **Remodeling / expansion:** local bonds or material are opened/modified while compatible new material is inserted; shape and surface area may change without assuming uniform growth.
- **Repair:** damaged regions are restored through explicit removal/replacement/reconnection operations and finite precursor, carrier and machinery use. Repair is not a free increment to an integrity scalar.
- **Turnover / degradation:** material is removed from the wall and transferred to explicitly owned products/residual pools or a declared export path; geometry and function update with the material balance.
- **Damage / failure:** a causally supported event changes local integrity, topology, permeability/support performance or geometry. Damage does not silently delete material.
- **Growth and division:** remain separate from baseline maintenance. Growth changes the organism's target geometry and wall extent; division requires an explicit septation/partition process and material allocation. Neither is presumed in the first non-dividing maintenance target.

A state transition must declare its affected region, material deltas, topology/geometry deltas, functional/integrity consequences, carrier effects, phase-volume effects where applicable, and coproduct disposition. If a required effect is unknown, the operation must remain blocked rather than changing only the visual shell.

### 11.4 Renderer coupling and observability

- The Rust simulation core remains the sole authority for wall composition, geometry, topology, integrity, function and change events.
- The renderer consumes committed snapshots and/or committed structural events. It must never infer biological growth, invent wall thickness, animate an uncommitted reaction, mutate state, advance time or feed visual estimates back into simulation.
- A committed wall event must identify what changed and where, so the renderer can update the same wall state that the simulation and inspection tools report.
- Visual representation should make meaningful changes legible: localized insertion, thickening/thinning, bulging/constriction, cross-link/topology changes, lesions, repair and material loss. A visual change must correspond to a committed state delta; a state change must be observable in the rendered wall.
- The renderer may interpolate between committed states for presentation, but interpolation is display-only and must not create additional biological state or alter conservation.
- Structure inspection and visual output must agree on the same versioned wall state and committed event history.

### 11.5 Quantitative demand and first target

The first target remains a single-founder, non-dividing maintenance interval. Its wall demand must be derived from a declared founder envelope geometry and wall representation, plus an explicitly selected maintenance/repair target. Do not derive PG quantity from environmental patch volume, a generic bacterial size, or an assumed growth/turnover rate.

Before numeric wall demand or environmental concentrations are selected, close:
- the founder body/envelope geometry and its relation to the explicit organism footprint;
- the chosen wall geometry basis (for example, surface mesh, spatial field, or aggregate geometry with local areal density);
- the initial wall extent/thickness or areal-density target and profile-specific composition;
- the first maintenance interval and which localized repair/turnover events it includes;
- the exact precursor-to-wall incorporation and removal/recycling accounting path.

The geometry representation is an M1 profile requirement, not a claim that all organisms have a bacterial sacculus. The generic Structures foundation must remain extensible to different structures, envelopes and life forms.


### 11.6 Approved M1 founder geometry baseline — 2026-12-10

The project owner has approved the existing 3L capsule reference as the **provisional, profile-scoped M1 founder body geometry**:
- Effective overall length: 2.0 µm tip-to-tip.
- Diameter: 0.8 µm (radius 0.4 µm).
- Cylindrical section: 1.2 µm.
- Derived spherocylinder volume: 0.871268 µm³.
- Derived external surface area: 5.02655 µm² (approximately 5.03 µm²).

This approval supersedes the earlier provisional-only status for the M1 body dimensions. It does not approve a universal organism shape, PG wall thickness, PG coverage/areal density, wall mass/composition, cross-link density, the R8 comparator mass estimate, maintenance interval, or repair/turnover rate.

The R8 estimate (approximately 2.8–3.5 fg) remains a comparator-derived external-support estimate with unquantified uncertainty. It is not an exact mDAP-PG wall recipe and must not be used to infer wall mass or maintenance demand.

The body-to-world placement and footprint-intersection/movement projection are already implemented in `body_geometry.rs` and `body_footprint.rs`; `OrganismStateAggregate` owns the profile-versioned geometry and cross-checks membrane/PG region IDs. Exact integration-head CI #48639668099 passed. PR #95 has now integrated the committed localized wall material/condition transaction and causal repair-demand trace. Issue #94 remains open only for any remaining aggregate/snapshot acceptance; renderer consumption remains Issue #67. The next mechanical work is tracked in Issue #96. Quantitative PG demand remains unresolved until a causal production damage operation supplies an exact regional material deficit.


## BCC205 — D6 finite-input budget and bootstrap closure checkpoint

See [BALANCED-CLOSURE-CYCLE-205-D6-FINITE-INPUT-BUDGET-BOOTSTRAP-CLOSURE.md](BALANCED-CLOSURE-CYCLE-205-D6-FINITE-INPUT-BUDGET-BOOTSTRAP-CLOSURE.md). The route-level dependency/source ledger is reconciled, but numeric nutrient and founder pools remain blocked by exact PG target demand and executable source/producer operations. No new production fields or quantities are selected.


## 12. Internal structural scaffold — approved M1 functional contract

The M1 internal structural system is a coarse intracellular structural scaffold whose function is to support internal organization and distribute mechanical loads. This is a functional definition, not a selection of a named cytoskeleton, protein network, constituent material, exact topology, dimensions or strength values.

The scaffold must be an engine/profile-owned physical structure located in the organism interior, with the coarsest spatial geometry and connectivity needed to express its selected M1 load path. It is distinct from the cytoplasmic membrane and external PG sacculus. Do not model it as a scalar strength value or unlocated material inventory, and do not assume a specific bacterial protein network without evidence.

The renderer is a first-class consumer of the same physical structure contract. Rust simulation state owns its spatial location, geometry/organization, composition, derived-resistance inputs and committed condition/damage state. The renderer depicts that state, optionally through an interior/cutaway view; it must not invent geometry or maintain an independent structural simulation. The same engine-to-renderer ownership rule applies to the PG wall. The scaffold occupies organism physical space and does not change the 2D environmental patch projection, introduce collision rules or aqueous displacement, or require a general 3D mechanics engine.

Specific constituents, geometry/topology, selected load path and mechanical values remain unresolved pending evidence and explicit approval.
