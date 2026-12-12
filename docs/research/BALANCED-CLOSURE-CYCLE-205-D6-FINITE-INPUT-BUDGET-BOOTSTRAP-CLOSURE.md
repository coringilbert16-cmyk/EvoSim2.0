# BCC205 — D6 finite-input budget and bootstrap closure checkpoint

Date: 2026-12-10  
Status: source classes reconciled; quantitative budget blocked by unresolved PG target demand and executable access/production routes  
Scope: first M1 profile, selected mDAP succinylase route, single non-dividing founder

## Decision

Do not populate additional production nutrient fields or implement a D6 reaction by assigning arbitrary positive stocks. The finite-input budget is a dependency graph whose quantities must be derived from a declared PG target and fully specified source/producer operations.

The synthetic lake concept is approved. This approves a purpose-designed scenario, not specific glucose, glutamine, glutamate, phosphate, ammonium, sulfate or metal concentrations. The existing L-aspartate field remains the only production environmental material field.

The first profile's mDAP chemotype, succinylase route, NADPH-dependent DapB realization, LysC Mg2+, DapC PLP(2−), and DapE Zn2+ identities are selected. These are route/identity choices, not finite stocks, enzyme occupancy, kinetic capacity or executable reactions.

## 1. Route-level dependency budget

| Ordered operation | Required material dependencies | Products / residuals that must remain owned | Current budget status |
|---|---|---|---|
| LysC | L-aspartate + ATP; selected retained Mg2+ machinery cofactor | 4-phospho-L-aspartate + ADP | Exact identities and reaction participants exist. L-aspartate environmental stock is finite, but D4 access is disabled. ATP T0 reserve is required positive but its sufficient quantity is unresolved. Mg2+ occupancy/pool is unresolved. |
| Asd | 4-phospho-L-aspartate + NADPH + proton | L-aspartate 4-semialdehyde + phosphate + NADP+ | Identity/balance evidence exists. NADPH finite pool and regeneration are not executable; phosphate and NADP+ need explicit owners. |
| DapA | L-aspartate 4-semialdehyde + pyruvate | HTPA + water/proton participants under the selected ionic equation | HTPA product identity is selected. Pyruvate production/allocation and exact runtime reaction contract remain open. |
| DapB | HTPA + NADPH + proton | THDPA + NADP+ + water | NADPH-dependent realization is profile-pinned. NADPH supply, pool balance and operation are not executable. |
| DapD | THDPA + succinyl-CoA | N-succinyl-2-amino-6-ketopimelate + CoA | Succinyl-CoA production/allocation, exact production species and CoA disposition are open. |
| DapC (or the profile's declared aminotransferase realizer) | DapD keto intermediate + L-glutamate; retained PLP(2−) | N-succinyl-LL-DAP + 2-oxoglutarate | PLP identity is selected. The profile must bind one functional realizer; glutamate source/allocation, 2-oxoglutarate ownership and cofactor occupancy/renewal remain open. |
| DapE | N-succinyl-LL-DAP + water; retained Zn2+ | LL-DAP + succinate | Zn2+ identity is selected. Metal occupancy, finite pool, exact coproduct ownership and operation remain open. |
| DapF | LL-DAP | meso-DAP | Exact route participant identity is recorded; machinery/capability and operation remain open. |

This is a route dependency crosswalk, not a new reaction definition. Exact ionic equations and elemental/charge balances remain governed by the Rhea/ChEBI participant records and the D6 chemical identity register. Do not infer missing coefficients, kinetic parameters or enzyme capacities from this table.

## 2. Finite source and owner ledger

| Dependency | Correct source/owner class | Current state | What closes it |
|---|---|---|---|
| L-aspartate | Finite environmental stock → organism acquired-material pool | 721-patch field is implemented: 2 nM background / 15 nM hotspots, 2.196e-15 mol total. D4 uptake remains disabled. | Evidence-backed compatible transporter/response and energy/ion contract, then finite transfer tests. |
| ATP / ADP | Finite founder-seeded ATP reserve plus explicitly accounted D2 regeneration | Positive T0 ATP reserve gate exists. No sufficient amount selected. D1 direct ATP effect remains zero; D2 abstract net yield remains +2 ATP/glucose-equivalent. Integration fixture quantities are synthetic. | Derive the smallest T0 reserve from the actual pre-first-D2 dependency graph and then the first D6 LysC demand; do not add an unapproved gross glycolytic investment ledger. Assign ADP/Pi ownership. |
| Glucose | Finite environmental stock → D1 passive uptake → organism glucose pool → D2 | Design candidate only; no production field or quantity. D1/D2 integration proves software flow using test fixtures, not a calibrated production realizer. | Select explicit synthetic scenario concentration/spatial policy only after demand and D1 access are closed; keep D1 ATP effect zero and D2 net yield contract intact. |
| NADPH / NADP+ | Organism-owned finite redox pool with an explicit internal regeneration route | NADPH is required by Asd and selected DapB. OxPPP identities and route candidates exist, but no executable regeneration, yield, capacity or finite pool is selected. | Close the exact regeneration sequence and balances, finite pool, competing allocation, and NADP+ return. |
| Pyruvate | Organism-owned central-carbon intermediate | Required by DapA; no production-pinned finite allocation or handoff. D2's test endpoint is lactate, not a production pyruvate source. | Close glucose-to-pyruvate production/branch allocation under the selected carbon route; no double-spending. |
| Succinyl-CoA / CoA | Organism-owned activated intermediate and reusable CoA state | Required by DapD; producer route, quantity and CoA recycling/disposition are open. | Close exact synthesis, finite pool, competing sinks and CoA regeneration or accumulation. |
| L-glutamate / 2-oxoglutarate | Finite environmental acquisition or internal synthesis, with one explicit source allocation | ATP-coupled GlnPQ-like direction is approved at strategy level; no production M1 stock/quantity or complete uptake contract. DapC consumes glutamate and generates 2-oxoglutarate. | Select one source strategy, exact species, finite stock and energy coupling; allocate across D5, D6 and other consumers; assign 2-oxoglutarate. |
| Mg2+ | Retained founder/enzyme-bound catalytic cofactor, acquired or seeded through an explicit finite route | LysC identity selected; no occupancy, reserve or source. | Evidence-backed LysC realization and explicit finite occupancy/renewal contract. |
| PLP(2−) | Retained catalytic cofactor, finite founder-seeded or synthesized pool | DapC identity selected; no occupancy, reserve, supply or renewal. | Declare the selected aminotransferase realization, cofactor occupancy and finite renewal route. |
| Zn2+ | Retained catalytic metal, finite founder-seeded or acquired pool | DapE identity selected; mono-/dinuclear occupancy remains unresolved. | Pin occupancy for the selected realizer and finite supply/renewal; do not infer stoichiometry from another homolog. |
| Water / protons | Environmental aqueous phase plus reaction-specific participants | 1.0 nL per patch is approved. Exact reaction participants must follow the pinned ionic equations. | Bind exact material/phase semantics; do not treat the entire solvent volume as a freely spendable metabolic pool. |
| ADP, phosphate, NADP+, CoA, 2-oxoglutarate, succinate | Explicit reaction coproducts/residuals under their owning pools | Identities are partly present; ownership, accumulation, reuse or sink is incomplete. | Give each output one authoritative owner and a declared reuse/accumulation/disposition route. Never silently discard or double-count it. |

Catalog membership is not inventory. An environmental source field is not uptake. A retained cofactor identity is not an occupied enzyme. A test fixture is not a production quantity.

## 3. Startup ATP and first-operation ordering

The current approved abstraction is:

1. D1 passively transfers whole glucose down an inward free-glucose gradient and has direct ATP effect zero.
2. D2 converts glucose to lactate with the approved abstract net yield of +2 ATP per glucose-equivalent.
3. D1/D2 integration verifies ordered state and transaction behavior with synthetic fixture quantities only.

The founder therefore requires a positive finite T0 ATP reserve to reach the first D2 ATP-generating commit. BCC119 correctly enforces positivity only; it does not prove sufficiency.

The T0 reserve must be derived from the concrete pre-first-D2 dependency graph, including any operation that actually consumes ATP before the first D2 commit. No unsupported transporter debit, gross glycolytic investment, enzyme capacity, observation interval or arbitrary reserve multiplier may be inserted. Once D2 has committed, its ATP output becomes an ordinary finite pool and the selected D6 route's LysC ATP debit must be funded from that pool or remaining T0 reserve.

## 4. Why no numerical D6 demand is yet defensible

The provisional capsule geometry is now approved for the M1 founder: 2.0 µm effective length and 0.8 µm diameter, with derived external area approximately 5.03 µm². This does not specify PG wall thickness, areal density, total sacculus material, composition fractions, cross-linking basis or maintenance interval.

The first repair target is a localized region whose integrity is Damaged and function Impaired. Its material deficit must come from a causally recorded regional damage operation. Production damage quantities and chemistry remain unresolved. The geometry approval therefore does not authorize a PG mass or mDAP precursor amount.

Consequently, the route can be expressed symbolically, but the source budget cannot yet be reduced to numeric molar stocks. Do not choose environmental concentrations before the target amount and source/access operations are closed.

## 5. Closure sequence

1. Complete Issue #94's aggregate-level geometry/footprint binding regressions and snapshot/restore round-trip acceptance. The profile-pinned capsule geometry, 2D hex-footprint projection, movement-pose projection and structure-region ID cross-check already exist in `body_geometry.rs`, `body_footprint.rs` and `OrganismStateAggregate`; do not reimplement them. Preserve the approved capsule and do not infer wall mass from body area.
2. Define the first production damage operation's exact region/material/quantity effect and ensure it is causally recorded by the regional structure transaction contract. Keep fixture quantities test-only.
3. Derive the exact regional repair deficit from that damage record; this is the target vector for D6 and D7, not a guessed maintenance rate.
4. Close the first-profile D6 common spine in order: LysC → Asd → DapA → DapB, with finite substrate, ATP/redox and coproduct ownership. Then close DapD → DapC/selected aminotransferase → DapE → DapF.
5. Close the finite source/acquisition or producer routes for every input and retained cofactor. The existing aspartate field remains unchanged; do not enable D4 without compatible transporter evidence.
6. Derive numeric environmental and founder pools from the now-known target vector plus explicit route dependencies. Only then populate production fields and select a finite ATP startup reserve.
7. Execute one complete precursor path with exact-version material debit/credit, constituent conservation, finite-pool exhaustion, stale-state rejection and atomic rollback before proceeding to MurE/MurF and the D7 membrane-linked precursor/assembly route.

## 6. Explicit non-claims

This checkpoint does not add nutrient concentrations, environmental fields, intracellular seed quantities, ATP reserve quantity, enzyme abundance/capacity, reaction kinetics, a new transporter, reaction stoichiometric coefficients, D6 runtime execution, D7 assembly, D8 orchestration or M1 viability.

## Governing records

- Issue #88 — finite environmental source manifest and D6 input budget.
- Issue #94 — authoritative envelope geometry and dynamic wall state.
- BCC141 — D6 precursor material/dependency closure audit.
- BCC146 — mDAP biosynthesis dependency manifest.
- BCC171 — mDAP succinylase finite-source reconciliation.
- BCC182–184 — DapD–DapF identity and retained-cofactor decisions.
- BCC203–204 — first regional PG repair target and causal damage/repair trace.
- M1 D6 peptidoglycan precursor implementation boundary.
- M1 synthetic lake T0 environmental profile.


## 2026-12-11 implementation checkpoint

The implementation baseline has advanced, but the finite budget remains intentionally unpopulated.

- **Mechanical damage:** PRs #97–#106 are merged. The engine now defines independent wall/scaffold mechanical response and can commit localized regional PG material loss with exact transaction evidence and causal repair-demand discovery. This is not yet a production-calibrated founder disturbance: production constituent quantities, wall/scaffold geometry, failure strengths, load shares, event magnitude and damage-yield selection remain unresolved.
- **mDAP chemistry:** PR #107 is merged. The first-profile pathway now has eight typed definitions (LysC, Asd, DapA, DapB, DapD, DapC, DapE, DapF) and exact intermediate handoffs. This is pathway definition, not proposal generation or committed flux.
- **NADPH regeneration:** PR #107 also defines a four-reaction glucose/oxidative-PPP candidate (glucokinase, ZWF, PGL, GND). It has no selected production glucose/NADP(H) stocks, enzyme capacities, D2 carbon allocation or executable extent.
- **ATP/ADP:** PR #108 is merged and post-merge CI passed. The ATP reserve is the single authoritative ATP stock for ATP-reserve-owned chemical ports. ATP participates in reaction stoichiometry without a second cytosolic ATP debit; ADP remains an explicitly owned cytosolic coproduct. No T0 ATP amount was selected or seeded.
- **Integration:** PRs #97–#108 are merged into `implementation/step-0-foundation`; post-merge CI for #108 passed (run #48830585890).

### Revised critical path

1. Close Issue #94's remaining geometry/footprint and snapshot/restore acceptance; do not rederive already implemented capsule geometry.
2. Close Issue #96's production founder/scaffold declaration: exact M1 scaffold constituent identity and finite allocation, minimum metric geometry, and sourced independent PG/scaffold resistance inputs. No arbitrary protein amount or structural dimensions.
3. Select only evidence-supported production mechanical parameters and a deterministic event profile. Then derive the exact localized PG deficit through the existing regional transaction path. Until this exists, no numeric precursor demand is defensible.
4. Reconcile the finite environmental/founder source manifest against that exact repair-demand vector, including glucose, glutamate/glutamine, orthophosphate, ATP startup, NADP(H), pyruvate, succinyl-CoA and retained Mg2+/PLP/Zn2+.
5. Implement the first executable D6 operation only when every input has a finite owner, compatible access/catalytic capability, exact material identity and coproduct disposition. Continue to D7 assembly and D8 coordination only after that slice is transactionally demonstrated.

The existing aspartate field remains unchanged and D4 remains disabled. No new environmental field, intracellular pool, cofactor occupancy, production mechanical calibration or reaction yield is approved by this checkpoint.

**M1 remains NOT DEMONSTRATED.**


## 2026-12-12 implementation update

The earlier checkpoint's statement that no numerical glucose source was selected is superseded for the first M1 test candidate: a provisional 10 nM D-glucose field is now materialized as finite stock in all 721 patches, exact-version checked and rendered from Rust state. A provisional Glf-comparator passive-facilitated D1 rate law is implemented, but the scheduler still does not map ticks to physical duration and the production D1 capability instance remains open.

This does not close the D6 bootstrap budget. The D6 pathway still requires explicit finite source quantities and executable routes for L-aspartate uptake, glutamate, pyruvate, succinyl-CoA, NADP+/NADPH and required cofactors, plus a closed ATP budget. The environmental glucose field is only a finite source; it is not intracellular stock, a D1 uptake event or a D6 precursor supply. No D6 production run or M1 viability is claimed.


## 2026-12-12 D6 route composition update

The canonical M1 profile now combines the Glm/mDAP precursor route with the four-step oxidative PPP NADPH route (16 transformations, 15 catalytic capability definitions, 18 material handoffs). ZWF and GND NADPH outputs are connected to Asd and DapB; GlmS L-glutamate is connected to DapC. The oxPPP enzyme steps have explicit FM10 capability definitions.

This closes route identity only. Finite F6P, glutamine, acetyl-CoA, UTP, L-aspartate, pyruvate, succinyl-CoA, NADP+ and Mg2+/PLP/Zn2+ cofactor pools remain unresolved. GlmU UTP supply/salvage and downstream PG assembly/carrier cycling remain open. The route is not yet executable as a production D6 flux.

The prior possible ATP double-debit concern is superseded by the runtime regression test confirming one authoritative ATP reserve debit and one ADP credit for ATP material stoichiometry plus its matching per-extent ATP effect.
