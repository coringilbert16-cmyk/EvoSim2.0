# BCC99 — D1/D2 material, product and energy effect ledger audit

**Date:** 2026-12-07  
**Status:** Existing abstract D1/D2 effects reconciled; quantitative D1 law, complete D2 biochemical co-input ledger and full M1 route closure remain open.  
**Authority:** BCC45 §7 item 4; BCC72–BCC74; BCC88–BCC90; BCC89; D1/D2 source definitions and shared AUD-089 transaction path.

## 1. Purpose

Audit the actual D1/D2 source implementation against BCC45's minimum material/product/energy effect ledger. Preserve the distinction between (a) an atomic accounting implementation for a declared proposal and (b) evidence that the biological amount, chemistry and physical operation are complete.

## 2. D1 — passive whole-glucose acquisition

| Ledger dimension | Current contract / implementation | Remaining blocker |
|---|---|---|
| Source | Exact patch-bound external free-substrate evidence; material ID/version; aqueous phase allocation; source amount and aqueous volume reconciled to the patch | Actual M1 profile glucose material/version and finite world inventory values remain unpopulated |
| Eligibility evidence | FM-02 capability/instance/realizer; accepted substrate ID/version; inward external-minus-internal activity gradient; membrane area with m² provenance; response-law reference | Response-law reference is metadata only; no executable mathematical law or parameterized flux calculation |
| Quantity | Positive, profile-scoped, execution-ready molar proposal amount; cannot exceed independently evidenced free external amount | Amount is separately supplied derived evidence; not proven to derive from response law, gradient, membrane area, time interval or transporter abundance/capacity |
| Material effects | Atomic aqueous source debit; organism R6 usable-carbohydrate credit; cytosolic free-glucose increment | Complete biological flux/transport extent remains open |
| Energy | Direct ATP delta is neutral/zero for passive uptake | Any indirect homeostatic energy burden is outside D1's direct ATP effect and must be accounted in its owning process |
| Product / residual | No chemical product; glucose identity is transferred | None within the current identity-preserving acquisition boundary |
| Physical volume | Specialized D1 rejects phase-volume effects it does not own; no volume is inferred from molar uptake | Physical membrane transport/compartment volume relation remains unresolved; occupancy is not inferred from patch membership |
| Commit | Profile-pinned, snapshot-pinned specialized commit; source, R6, cytosol, request, execution and transaction history publish atomically | End-to-end biological feasibility remains open |

**Disposition:** D1 is a bounded, evidence-driven proposal and atomic acquisition path. It is not a predictive transport model. Eligible means configured evidence prerequisites pass, not that a transport rate has been calculated.

## 3. D2 — abstract homolactic conversion

| Ledger dimension | Current contract / implementation | Remaining blocker |
|---|---|---|
| Input | One R6 usable-carbohydrate glucose-equivalent port, consumed on a molar basis | No explicit ADP, inorganic phosphate, NAD(H), proton, water or other co-input ports in the current abstract definition |
| Output | Lactate-equivalent product inventory; stoichiometric coefficient 2 per glucose-equivalent extent | Product retention capacity or a supported D3 export path must be declared; no silent discard |
| Material chemistry | Pinned material definitions with chemically defined C6H12O6 glucose-equivalent and C3H6O3 lactate-equivalent; shared engine checks constituent totals across ports | This is a compact constituent-balanced abstraction, not a complete biochemical reaction/redox/electroneutrality model |
| Energy | Abstract net ATP production coefficient +2 per glucose-equivalent extent; explicit ATP owner and atomic ATP credit | Complete ATP synthesis co-input, cofactor/redox regeneration and other energy/residual effects remain open |
| Extent | Evidence-bound extent; proposal supplies a snapshot-pinned molar extent and the engine validates output and ATP coefficients against it | No executable kinetic/operating law derives extent from substrate state, conditions, capacity or time |
| Physical volume | Specialized D2 rejects environmental phase-volume effects it does not own | Intracellular volume/compartment model remains unresolved; this guard is not a zero-volume claim |
| Commit | Shared transformation engine validates exact profile/definition/material references, material effects, constituent balances and ATP; specialized commit stages R6 debit, product credit, cytosolic reconciliation and ATP atomically | Complete route chemistry and M1 operational feasibility remain open |

**Disposition:** The +2 ATP/glucose-equivalent net abstraction is approved for the current narrow MVS conversion contract. It must not be expanded into an assumed complete glycolytic/fermentative biochemical ledger without a sourced reaction boundary.

## 4. Combined first-cycle dependency

1. T0 supplies finite founder machinery and finite local glucose source under the declared profile.
2. D1 uses FM-01 boundary context and the FM-02 glucose-acquisition realizer to transfer a declared, supported amount into R6; D1 itself credits no ATP.
3. D2 uses FM-03 to convert a declared R6 extent to lactate-equivalent product and the abstract +2 ATP/extent credit.
4. The product remains owned in the product inventory or is exported by a separately supported D3/FM-04 route.
5. D8 maintenance and FM-11 continuity are subsequent obligations; D1/D2 success alone is not M1 viability.

The material/ATP transaction boundary is shared. D1 and D2 do not create separate ledgers or bypass AUD-089.

## 5. Minimum ledger status

| Required effect | Status |
|---|---|
| D1 external aqueous glucose debit | Implemented and tested |
| D1 R6 credit | Implemented and tested |
| D1 cytosolic free-glucose reconciliation | Implemented and tested |
| D1 direct ATP neutrality | Explicit |
| D1 predictive transport extent | Open |
| D2 R6 glucose debit | Implemented and tested |
| D2 lactate product credit | Implemented and tested |
| D2 C/H/O constituent balance | Implemented and tested for defined materials |
| D2 +2 ATP/extent credit | Implemented and tested |
| D2 complete biochemical co-input/cofactor/redox ledger | Open |
| Lactate retention or D3 export | Open as a complete biological route |
| D1/D2 intracellular physical-volume model | Open |
| D8 maintenance child commit and FM-11 continuity | Open |

## 6. Next work

- Keep the D1 response-law function and D2 biochemical reaction boundary as explicit evidence gates; do not invent kinetics, transporter values, ADP/Pi/NADH coefficients or intracellular volume.
- Resolve the approved organism/profile scope and exact glucose/nutrient material definitions before populating source and target records.
- Complete D2 co-input/cofactor/redox/residual terms only at the chosen biochemical abstraction and with sourced evidence.
- Close lactate retention or D3 export and its finite product capacity.
- Integrate the selected D1/D2 first-cycle effects with R3/PG/membrane target demand and the same finite material/ATP/cofactor horizon.
- Then implement the D8 maintenance child coordinator and prove FM-11 continuity/own-renewal under ordinary atomic transactions.

## 7. Non-claims

No D1 transport rate, D2 complete biochemical reaction, redox/cofactor balance, intracellular volume, source recipe, ATP reserve, lactate export route, D8 maintenance transaction, finite-horizon operation or M1 viability is claimed.
