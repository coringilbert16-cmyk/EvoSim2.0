# BCC29 — PG precursor assembly and machinery-renewal continuity

**Date:** 2026-12-04  
**Status:** Evidence-backed functional-stage and dependency contract. No PG chemotype, strain, enzyme inventory, quantitative coefficient, complete pathway, first machinery-renewal target or runtime implementation is selected.

## 1. Purpose and abstraction boundary

BCC27 separated PG stereochemical precursor formation; BCC28 placed PG demand on the shared carbon/ATP/cofactor budget. The remaining gap is the conversion of compatible precursors into an integrated, maintained wall. BCC29 also makes the post-T0 expression/production bootstrap obligation explicit.

EvoSim represents functional operations, aggregate structures, typed carrier states and conserved quantities. It does not need to simulate individual enzymes, molecular positions or every intermediate when a smaller aggregate state preserves the consequential constraints.

## 2. PG assembly as distinct functional stages

Evidence-backed bacterial PG pathways distinguish cytoplasmic nucleotide-precursor synthesis, transfer to a membrane lipid carrier, lipid-II formation, translocation, glycan polymerization, peptide cross-linking and carrier recycling. The precise machinery and wall architecture vary across bacterial groups and profiles. [Sources: ASM EcoSal review; ASM Journal of Bacteriology review; current PG synthesis review.]

| Stage | Functional input/state | Required state transition | Accounting/ownership boundary | Status |
|---|---|---|---|---|
| A. Nucleotide sugar/stem precursor completion | UDP-GlcNAc-derived sugar precursor; configured UDP-MurNAc precursor; compatible L/D stem and bridge inputs | Build the configured nucleotide-linked PG precursor, including D-Glu incorporation, D-Ala-D-Ala and the selected bridge-bearing state | Each substrate, nucleotide carrier, ATP/cofactor effect and coproduct is explicit; MurC–F are candidate functional classes, not a universal enzyme inventory | Partly specified by BCC27; full profile/chemotype route open |
| B. Lipid-carrier loading | Completed nucleotide-linked PG precursor and compatible membrane carrier in the correct carrier state | Transfer the PG precursor onto the membrane carrier to form a lipid-linked intermediate (canonical archetype: lipid I) | Debit nucleotide-linked precursor and available carrier state; credit lipid-linked precursor and the appropriate nucleotide/carrier coproduct states. Exact carrier identity, reaction balance and energy remain profile-specific | Open |
| C. Disaccharide completion | Lipid-linked MurNAc-stem intermediate and compatible UDP-sugar donor | Add the complementary sugar to form a lipid-II-like disaccharide-peptide carrier state | Donor and carrier states are debited/credited explicitly; no free precursor is silently converted into membrane-ready material | Open |
| D. Membrane translocation | Correctly formed lipid-linked precursor at the source membrane face | Transfer the same carrier/cargo state across the membrane interface | No creation or destruction of cargo or carrier; any coupling/energy and membrane-interface capacity must be declared. Flippase identity and coupling remain unselected | Open |
| E. Glycan incorporation | Translocated lipid-linked precursor plus compatible existing PG growth/repair target | Incorporate the disaccharide unit into a glycan strand or defined repair target | PG structure owns incorporated material; carrier is released in its post-transfer state; glycan growth and target composition change are explicit | Open |
| F. Peptide cross-linking | Compatible peptide-bearing PG units and configured cross-link acceptor/donor states | Establish the selected cross-link architecture and update PG mechanical/structural state | Cross-link occupancy is measured against BCC26's declared target/bridge basis; do not infer a fixed bridge fraction or equate precursor loading with a completed bridge | Open |
| G. Carrier recovery/reuse | Carrier in the post-transfer state | Restore a reusable carrier state through the configured recovery operation | Carrier is conserved and has one owner; unavailable carrier blocks further loading. Recovery products, energy and topology remain explicit | Open |
| H. Remodeling/repair | Existing PG structure, damage/condition evidence, compatible insertion material and any required cleavage/release operation | Insert/replace material while preserving explicit before/after structure, cross-link and residual states | Repair, partial renewal, full replacement and loss are different operations; D8 coordinates, while D5/D6/D7 and structure/material owners commit their own effects | Open |

These stages may share aggregate realizers or be grouped into fewer executable operations later. They must remain distinguishable in the model wherever ownership, carrier state, conserved material, energy, membrane transfer or structural outcome differs.

## 3. Important compatibility constraint: reference stem is not universal

The canonical pathway in several well-studied organisms uses a meso-diaminopimelate (mDAP) stem position and a corresponding MurE addition. The current EvoSim reference PG obligation instead includes L-Lys with an L-Asp-derived D-Asp bridge precursor. These architectures are not interchangeable.

Therefore:
- Do not import an mDAP-based pentapeptide recipe or MurE substrate assumption into the current L-Lys/D-Asp reference.
- Keep the BCC27 D-Asp ligation to a Lys-bearing nucleotide precursor distinct from making free D-Asp.
- Keep the D-Asp bridge precursor distinct from a completed wall cross-link; downstream cross-link architecture remains open.
- A later profile may select another chemotype, but that requires an explicit profile decision and a matching demand vector.

The generic stages above are pathway functions, not approval of a species-specific MurC–F/MraY/MurG/MurJ/PBP inventory.

## 4. Carrier and membrane interface

The lipid carrier is a reusable functional resource, not a disposable precursor pool. A complete PG route must preserve:
1. available carrier amount/state before loading;
2. carrier-bound precursor state during membrane-associated steps;
3. the post-incorporation carrier state;
4. recovery to the reusable state, if required by the selected route;
5. carrier loss, sequestration or damage only through explicit causal operations.

Carrier availability is therefore a capacity constraint coupled to the rate/amount of PG synthesis. It cannot be represented as an unlimited conversion helper. The membrane is both the boundary structure and the interface supporting loading, translocation and incorporation. PG renewal cannot be closed independently of membrane integrity and membrane-associated machinery.

No exact carrier identity, pool quantity, cycle time, recycling chemistry or ATP/PMF coefficient is assigned.

## 5. Structural and energetic accounting

For every enabled PG operation:
- debit only compatible typed material/carrier inputs from their authoritative owners;
- credit completed outputs to their single authoritative owner;
- preserve stereochemical and precursor-bound states;
- include nucleotide, ATP, cofactor, reducing-equivalent and coproduct effects only when supported for the selected route;
- include phase-volume effects only when a supported physical change requires them, in the same AUD-089 commit;
- do not equate precursor production with completed wall material;
- do not infer zero cost from an unresolved energy term.

The shared finite-horizon ledger includes D1/D2, membrane renewal, PG precursor/assembly, FM-11 renewal and maintenance. D2's approved net +2 ATP/glucose-equivalent boundary is credited once; it does not erase route-specific ATP or non-ATP carrier requirements. No PG quantitative sufficiency conclusion is currently possible.

## 6. Machinery renewal: bootstrap and continuity contract

A functioning T0 founder may contain a finite, already assembled expression/production realizer and the minimum instructions/state it needs. This is permitted initial-state seeding, not a claim that the realizer can be constructed from nothing after T0.

The post-T0 proof must distinguish three obligations:

**6.1 Initial execution.** The T0-seeded realizer must be capable of reading the configured opaque R10 information state and executing the selected aggregate production operations using compatible material, energy and structural support.

**6.2 Replacement of other essential machinery.** A selected target class (not yet chosen) must be produced, assembled, made functional and credited to its structure owner through ordinary post-T0 operations. Old material/structure disposition must be explicit.

**6.3 Continuity of the expression/production realizer itself.** The seeded FM-11 cannot be treated as permanently available or self-renewing by definition. The model must identify:
- which minimum functional subset must remain operational while renewal is underway;
- what aggregate components/condition of FM-11 are actually replaced or repaired;
- which operations produce and assemble those replacement components;
- whether renewal can occur without disabling the only active production capability;
- what finite source, precursor, ATP/cofactor and structure budgets support the operation;
- how damage, partial failure, retry and loss are represented.

This is a functional continuity requirement, not a request to model ribosomes, polymerases, chaperones or every protein individually.

## 7. Bootstrap circularity test

A candidate renewal graph is acceptable only if it has a valid T0 starting state and an executable post-T0 dependency order.

| Test | Required evidence | Current status |
|---|---|---|
| Seed sufficiency | T0 includes a functioning minimum expression/production realizer, compatible R10 state, required structures and enough accessible starting material/energy to begin | Founder-seeding rule established; exact minimum state and quantities open |
| First operation feasibility | At least one post-T0 operation can execute from the actual T0 state without requiring a product that only that same unstarted operation could make | Open |
| Target production | Selected essential machinery target can be produced from available/obtainable compatible inputs and assembled into a functional realizer | Open |
| Producer continuity | At least one functioning production capability remains available throughout the renewal sequence, or a supported staged handoff exists | Open |
| Producer renewal | The expression/production capability itself has an explicit repair/replacement route, inputs, outputs, energy and structure effects | Open |
| Atomicity and recovery | Each child operation uses BCC21/AUD-089 prepare, revalidate and atomic commit/reject; failed child operations leave no partial effects and can be retried where valid | Abstract contract only; runtime not implemented |
| D8 coordination | D8 schedules/coordinates the maintenance process but owns no material, ATP, carrier or structure ledger | Coordination rule established; execution not demonstrated |

A seeded capability is not a license for perpetual free operation. Conversely, the model need not require complete replacement of every FM-11 component in every M1 run: the configured maintenance target must be explicit and sufficient to demonstrate continuity of the selected realizer.

## 8. D8 and transaction mapping

The overall PG renewal or machinery-maintenance process is a coordinated sequence, not automatically one giant transaction. Each underlying child operation commits atomically across all affected owners under BCC21/AUD-089. D8 may coordinate ordering, readiness checks, retries and process completion, but:
- D8 creates no substrate, precursor, carrier, ATP or structure;
- D8 cannot bypass a blocked child operation;
- child-operation success is not process success until required downstream stages complete;
- process interruption preserves already committed child operations and leaves uncommitted child effects absent;
- a maintenance result must identify the target structure, before/after condition, inserted/replaced material, residual/loss disposition and supporting transaction trace.

## 9. Balanced workstream consequences

| Workstream | BCC29 refinement | Still open |
|---|---|---|
| PG chemistry | Precursor completion, carrier loading, disaccharide completion, translocation, polymerization, cross-linking and carrier recovery are distinct functional stages | Selected chemotype, exact precursor route, carrier, coefficients, coproduct and energy ledgers |
| Membrane | Membrane is an active PG assembly interface, not merely a passive container | Membrane condition/capacity, carrier orientation, translocation and assembly machinery |
| Machinery | FM-11 requires explicit seed sufficiency, continuity and own-renewal proof | Aggregate composition, maintenance target, dependency order, source and energy burden |
| Sources | PG and machinery inputs share finite constituent pools and environmental acquisition/processing | Source membership, D4/D5/D6 compatibility, R9 conditional need, cysteine persistence/use |
| Energy | PG ligation/assembly and producer maintenance compete with D2 and membrane renewal | Route-specific ATP/cofactor/PMF/UTP and redox effects |
| Runtime | D8 coordinates child operations; each effect set follows BCC21/AUD-089 | Executable transaction engine, process scheduler, retry/atomicity and integrated trace |
| Structure/spatial | Wall and membrane changes have explicit structure owners and interface scope | Mechanical effect, repair geometry, local access and any physical volume change |

## 10. Acceptance cases to add to the eventual M1 suite

These are specifications, not executed tests.

1. A free compatible D-form precursor does not count as a completed nucleotide-linked PG precursor.
2. A completed nucleotide-linked precursor does not count as a lipid-carrier-loaded intermediate.
3. Lipid I does not count as lipid II until the configured second sugar is attached.
4. A carrier-bound precursor cannot be used by an incompatible membrane face/assembly operation.
5. Translocation preserves cargo and carrier quantity/state; unresolved coupling blocks a quantitative energy claim.
6. Polymerization transfers precursor material into the PG structure owner and releases the carrier only into its supported post-transfer state.
7. Cross-link occupancy changes only through the selected cross-link operation and declared denominator.
8. Carrier depletion blocks additional loading until a valid recovery or new-source operation restores availability.
9. Repair/partial renewal/full replacement produce distinguishable before/after structure and residual states.
10. A T0-seeded FM-11 can perform a post-T0 target-renewal operation only when its complete required inputs and energy are available.
11. An FM-11 renewal sequence cannot assume uninterrupted function unless the dependency graph demonstrates continuity or a supported handoff.
12. An aborted child operation creates no partial ledger effects; already committed prior child operations remain traceable.
13. D8 coordination cannot create or debit material, ATP, carrier or structure state.
14. Shared carbon, amino-acid, nucleotide, cofactor and ATP budgets cannot be double-allocated across PG, membrane, D2 and machinery renewal.

## 11. Evidence and references

These references support the broad bacterial pathway stages, not EvoSim's selected profile or a complete route:
- [ASM review: Peptidoglycan: Structure, Synthesis, and Regulation](https://journals.asm.org/doi/full/10.1128/ecosalplus.esp-0010-2020) — cytoplasmic precursor formation, lipid I/II, flipping, glycan polymerization, cross-linking and carrier recycling.
- [ASM review: Targeting the Achilles’ Heel of Bacteria](https://journals.asm.org/doi/full/10.1128/jb.00478-20) — nucleotide precursor, MraY/MurG, lipid carrier, translocation and cross-linking stages.
- [PMC review: Peptidoglycan: Structure, Synthesis, and Regulation](https://pmc.ncbi.nlm.nih.gov/articles/PMC11168573/) — carrier synthesis/recovery and membrane-associated steps.
- [FEMS review: Biosynthesis of peptidoglycan lipid-linked intermediates](https://academic.oup.com/femsre/article/32/2/208/8431561) — lipid I/lipid II and profile-dependent stem/carrier variation.

## 12. Closure disposition

**Closed by BCC29:** the missing PG assembly stages and reusable-carrier state boundary are specified at a functional abstraction; the L-Lys/D-Asp reference architecture is protected from accidental substitution with an mDAP stem; FM-11's post-T0 bootstrap, continuity and own-renewal obligations are explicit; D8 and child-operation atomicity boundaries are reconciled.

**Still open:** selected PG chemotype and exact route; nucleotide precursor and carrier chemistry; AslA and downstream operation balances; membrane translocation/polymerization/cross-linking realizer; FM-11 aggregate composition and minimum maintenance target; first post-T0 operation feasibility; finite material/energy sufficiency; runtime implementation; executed acceptance tests.

No strain, enzyme inventory, stoichiometric coefficient, ATP/PMF yield, medium recipe, first machinery target, route approval, runtime behavior or M1 viability is selected or claimed complete.
