# BCC26 — M1 renewal-target comparison and PG demand basis

**Date:** 2026-12-04  
**Status:** Comparative closure and accounting contract only. No new biological realizer, pathway, composition, coefficient, target quantity, or runtime behavior is approved by this document.

## 1. Purpose and boundary

BCC25 closed the symbolic accounting method for aggregate R3 amino-acid demand and separately typed PG precursor demand. Its main remaining dependency is the first post-T0 essential-machinery renewal target: without a bounded target, the model cannot instantiate an evidence-backed R3 composition vector or derive the matching finite precursor, cofactor, ATP, and structural demands.

This pass compares the existing FM-01–FM-13 aggregate functional classes against the minimum-renewal demonstration objective. It also defines a non-numeric PG target and coefficient basis so later chemistry can be attached without guessing a repeat-unit count or bridge occupancy.

The scope remains the generalized aggregate model. It does not enumerate proteins, peptides, genes, individual lipid species, or molecular locations.

## 2. Candidate comparison for the first renewal target

The target must be an essential, physically represented, condition-bearing aggregate realizer whose post-T0 renewal can be coordinated by D8 and executed through ordinary D4/D5/D6/D7 operations under AUD-089. It must have a declared composition and renewal unit, but those values may remain versioned unresolved parameters until evidence supports them.

| Candidate aggregate class | Why it is relevant | Dependency/circularity profile | Main unresolved burden | Current assessment |
|---|---|---|---|---|
| FM-02 glucose-acquisition realizer (D1 boundary) | Enables the finite glucose input needed by D2 and other carbon allocation | Depends on a functioning selective boundary and an appropriate gradient/capacity basis; the founder may seed it at T0 | Physical passive-transfer realizer, composition, membrane integration, capacity and energy boundary | Essential but not yet a low-dependency renewal demonstration; D1 itself has no direct ATP effect |
| FM-03 homolactic carbon/ATP realizer (D2) | Connects acquired glucose to the approved abstract net ATP yield and lactate-equivalent output | Depends on D1 glucose entry and seeded metabolic capability; its renewal must not assume free ATP or double-count D2 yield | Aggregate composition, glucose-equivalent basis, coproduct disposition, cofactor state, ATP investment/return boundary and renewal energy | Strong candidate for the first test because its functional output supports later work, but it is not yet shown to be the lowest-burden or quantitatively feasible target |
| FM-05/06 source-acquisition or constituent-processing realizer (D4/D5) | Could enable amino-acid or other precursor replenishment | Requires an identified source and compatible acquisition/processing operation; D5 is conditional | Source identity, whole-source transport, output/residual mapping, transport energy and target compatibility | Important for closing the supply loop, but current source/route uncertainty makes it a weak first isolated renewal target |
| FM-08 PG assembly/renewal realizer | Directly supports structural integrity and PG maintenance | Depends on compatible L/D precursors, carrier lifecycle, membrane interface and assembly machinery | D-form generation, D-Ala-D-Ala, D-Asp bridge ligation, carrier and polymerization/remodeling balances | Essential route, but too many independent precursor and assembly gaps remain for the first minimal demonstration |
| FM-09 membrane lipid synthesis/assembly realizer | Supports the selective boundary and membrane renewal | Depends on precursor carbon/redox supply, membrane interface and D6/D7 route | Lipid source/chemistry, acetyl-CoA/malonyl-CoA/ACP/NADPH, glycerol-3-phosphate, ATP and carbon partition | Already the selected cross-system vertical slice, but its chemistry and source balance remain open; retain as parallel work rather than silently replacing it |
| FM-11 information expression/machinery-renewal realizer | Required to make renewal of another machinery class possible | Depends on a functioning T0 information/expression capability and compatible R3/R9/ATP/cofactor inputs | Aggregate expression target, R9 carrier-material necessity, nucleotide/cofactor supply and assembly energy | Necessary enabling capability, but using it as the first target risks circularly conflating the machinery being renewed with the machinery that performs renewal |

### Comparative result

No candidate currently has a complete post-T0 renewal route. FM-03 is the leading **candidate for detailed feasibility comparison**, not an approved selection: D1 and D2 have the strongest existing abstract operation boundaries, and D2's output has direct value to the finite ATP budget. However, that does not prove that FM-03 has the smallest composition, precursor, ATP, or assembly burden. FM-02 may be a simpler target in some realizations, while FM-11 may be unavoidable as a shared enabling capability. The evidence currently available does not resolve those comparisons.

The correct next decision is therefore conditional: compare FM-02 and FM-03 at the same aggregate renewal-unit and accounting horizon, with FM-11 represented as a shared enabling dependency rather than assumed free. Keep FM-09 and FM-08 moving in parallel under the already selected membrane and PG workstreams. Do not declare a first target until its complete dependency graph and finite resource path are demonstrated.

## 3. Common comparison basis

For each candidate, the next feasibility record must declare, without requiring molecular enumeration:

1. **Target identity:** one versioned FM aggregate class and one configured realizer boundary.
2. **Renewal unit:** an explicit abstract amount of that realizer, with a declared quantity basis. The unit is not a protein count unless the model later requires one.
3. **Composition basis:** a versioned aggregate R3 composition vector with common, finite, nonnegative, normalized fractions and provenance. Missing or unsupported values remain unresolved; explicit zero requires evidence.
4. **Enabling capability:** which already-seeded capabilities execute expression, processing, assembly and maintenance. Shared enabling machinery is counted once in the global demand envelope, not charged independently to every candidate.
5. **Inputs and outputs:** typed material, constituent, ATP, non-ATP cofactor/carrier, coproduct, residual, and structure effects with one authoritative owner each.
6. **Dependency order:** which operations can occur from T0 state, which require post-T0 outputs, and whether any cycle depends on the target already being renewed.
7. **Feasibility horizon:** one common declared horizon for comparing initial stock, source acquisition, internal synthesis, target demand and renewal output.
8. **Transaction trace:** D8 process coordination over individually atomic child operations, each with AUD-089 evaluation, complete effects, owner validation, commit/rejection and retry provenance.

Candidate comparison may identify a preferred target only after these fields can be compared on a consistent basis. No numerical score or arbitrary weighting is introduced.

## 4. PG target and bridge-demand accounting basis

The PG demand model needs a target quantity before it can assign coefficients. Define:

- \`q_PG\`: the configured amount of PG renewal or maintenance target over the declared horizon, expressed in a versioned, explicitly declared target basis;
- \`nu_i\`: the amount of typed precursor \`i\` required per unit of that target basis for the selected PG chemotype and declared architecture;
- \`b\`: the declared bridge-occupancy descriptor for that target, with its own basis and provenance;
- \`D_i_PG\`: the resulting demand for typed precursor \`i\`.

For a precursor whose coefficient is directly defined per target unit:

\`D_i_PG = q_PG × nu_i\`

Where bridge demand depends on occupancy, the coefficient must explicitly reference the bridge basis rather than hide occupancy inside an unexplained constant. Conceptually:

\`D_D-Asp_PG = q_PG × nu_bridge(b)\`

This is a dependency expression, not an approved numerical equation for a particular chemotype. The function or coefficient \`nu_bridge\`, the meaning and range of \`b\`, and the relationship between target units and actual bridge-bearing sites remain unresolved until a supported PG architecture is selected.

### Required separation

- The PG target amount (q_{PG}) is not automatically cell surface area, total sacculus mass, number of glycan repeats, number of peptide stems, or number of crosslinks. Select one declared basis only when the chosen aggregate representation requires it.
- The bridge descriptor (b) is not inferred from a generic cartoon of peptidoglycan. It must identify what population it describes and its denominator.
- L-Ala, γ-D-Glu, L-Lys, D-Ala-D-Ala and D-Asp remain distinct typed precursor obligations. Shared L-form demand is debited from the same finite owner pool used by R3; D forms and the dipeptide are not interchangeable with their L-form or free-monomer precursors.
- D-Asp generation and ATP-dependent bridge ligation remain separate operations. The ligation must debit its declared substrates and ATP/cofactor effects and credit the appropriate PG/carrier-bound state; it cannot be represented as free D-Asp automatically becoming a bridge.
- The selected PG target may be a maintenance/repair increment rather than full sacculus replacement. The target record must state which, so demand is not silently interpreted as whole-cell replacement.

### Minimum target record (conceptual)

A PG demand instance must be traceable to: target identity/version; target purpose (repair, partial renewal or full replacement); target amount and unit; chemotype/architecture identity; bridge descriptor and denominator; precursor coefficient set and provenance; accounting horizon; and the operations that consume each precursor. These are semantic requirements, not a finalized code schema.

## 5. Shared finite demand and energy ledger

Once candidate target and PG target parameters are configured, the same horizon must be used for all coupled demands. The balance remains per typed identity/form:

[
I_i+B_i+S_i-D_i=R_i
]

where initial compatible stock (I_i), output from complete enabled internal routes (B_i), D4-acquired source (S_i), total demand (D_i), and remaining owned pool (R_i) are counted exactly once. The same discipline applies to ATP and each typed cofactor/carrier ledger. D2's abstract net yield is credited once per compatible glucose-equivalent operation and is not a universal energy subsidy for downstream synthesis.

## 6. Balanced closure disposition

| Workstream | BCC26 result | Still open |
|---|---|---|
| Machinery renewal | Candidate comparison basis established; FM-03 is a candidate for next feasibility comparison, not selected | FM-02 vs FM-03 complete dependency/resource comparison; FM-11 enabling burden; composition and renewal-unit evidence |
| PG | Target quantity, coefficient and bridge-occupancy semantics separated | Selected target basis, chemotype, occupancy definition, coefficients, D-form routes and ligation balance |
| Membrane | Existing D4→D5→D6→D7→D8 vertical slice retained | Source/lipid chemistry, carbon/redox partition, ATP/cofactor balance and executable maintenance trace |
| Carbon/energy | D1/D2 abstract boundaries retained; D2 yield counted once | D2 machinery renewal burden, D3 lactate disposition, energetic calibration and precursor carbon allocation |
| Nutrient/source economy | BCC25 shared-pool deficit method retained | Source membership, quantities, D4 acceptance, conditional D5 processing, cysteine persistence/form and R9 conditionality |
| Runtime/transactions | AUD-089 remains the shared operation integrity contract | Step 0.2 coordinator, biological state, D8 child-operation execution, atomicity/retry implementation and tests |

## 7. Next balanced work

1. Compare FM-02 and FM-03 using the common basis in §3, including FM-11 as a shared enabling dependency; do not select by intuition or convenience.
2. Define candidate PG target bases and bridge-occupancy denominators using evidence for the chosen aggregate chemotype; if evidence is insufficient, keep the alternatives explicit and unresolved.
3. Advance D-Ala, γ-D-Glu and D-Asp generation/ligation as separate typed operations, with unknown inputs and energy effects left unresolved.
4. Continue the membrane precursor carbon/redox and D2 ATP partition together.
5. Continue finite source membership and D4/D5 compatibility, including cysteine persistence/form and the conditional R9 carrier-maintenance requirement.
6. Map any candidate renewal child operations to BCC21/AUD-089 ownership and commit boundaries; no process-level atomicity is inferred.

**Closure statement:** BCC26 closes the comparison and accounting basis needed to evaluate a first machinery renewal target and a PG demand instance. It does not select the target or PG architecture, close any biochemical route, implement runtime behavior, execute tests, demonstrate a D8 maintenance cycle, or establish M1 viability.


## 9. BCC27 follow-up — PG stereochemical precursor routes

[BCC27](BALANCED-CLOSURE-CYCLE-27-PG-STEREOCHEMICAL-PRECURSOR-ROUTES.md) decomposes the PG precursor gap into distinct candidate operations for D-Ala, D-Ala-D-Ala, D-Glu and D-Asp, including the separate ATP-dependent D-Asp ligation to a Lys-bearing nucleotide precursor. It does not select a species-specific enzyme inventory or PG chemotype. BCC26's PG target amount, per-target coefficient and bridge-occupancy descriptor remain the demand interface. The symbolic expressions in §4 are written as `D_i_PG = q_PG × nu_i` and `D_D-Asp_PG = q_PG × nu_bridge(b)`; the latter is a dependency expression only, not a selected coefficient or numerical formula.
