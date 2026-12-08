# Balanced Closure Cycle 94 — D5 source chemistry versus shared composition-accounting boundary

**Record:** BCC94-D5-SOURCE-CHEMISTRY-ACCOUNTING-BOUNDARY-01  
**Date:** 2026-12-07  
**Status:** Source-contract audit complete; fail-closed regression guards implemented and CI verified; no unsupported chemistry or molecular-weight model introduced.

## 1. Purpose

Check the BCC93 heterogeneous mass-fraction extension against the actual approved M1 source directions and founder material requirements before extending the shared accounting model further.

## 2. Existing approved source directions checked

- **Nitrogen:** staged hybrid direction. Defined abiotic glutamine and/or glutamate are candidate direct N inputs. Ammonium uptake plus GS/GOGAT-like assimilation remains an optional heritable capability only after its dependencies are closed. No exact species recipe or assimilation route is selected.
- **Phosphorus:** inorganic orthophosphate is the approved primary environmental P source. Uptake realizer and energetic coupling remain unresolved.
- **Reduced sulfur:** cysteine is the approved primary environmental reduced-S source. Uptake realizer, energetic coupling and downstream sulfur allocation remain unresolved.
- **Amino acids:** selective hybrid source policy is approved. The finite external set must follow the selected founder's actual functional-machinery and peptidoglycan demands; no universal 20-amino-acid recipe is approved.
- **T0 composite stock:** a finite heterogeneous founder-seeded acquired-material stock is approved as a test direction, but its exact identities, fractions, quantity basis, usable constituents, residuals and processing routes remain unselected.

These decisions are source directions and policies, not complete material definitions or executable pathways. The source strategy and founder-demand records remain authoritative for their respective boundaries.

## 3. What BCC93 does and does not cover

BCC93 adds shared constituent-mass accounting for complete heterogeneous compositions whose declared mass fractions are explicit and whose constituent identities are conserved across the conversion boundary. It is suitable for a narrow class of physical mixture partition/recombination operations.

It does **not** provide chemical reaction balancing for glutamine, glutamate, ammonium, orthophosphate, cysteine or individual amino acids. Those are chemically defined species, not automatically heterogeneous mass-fraction mixtures. Their chemical conversions may change material identities and require elemental accounting across all products, coproducts and residuals.

Mass quantities for chemically defined species cannot be converted to molar elemental totals without an explicitly supported, exact chemical identity/composition and molar-mass basis. No molecular weights, protonation/hydration states, reaction stoichiometries or mass↔mole conversions are inferred by this audit.

## 4. Shared-engine boundary verified by regression guards

Three negative-path regression assertions now protect the boundary:

1. A mass-fraction ledger cannot change a chemically defined leaf identity (for example, a cysteine source into a different derived-product identity); it is rejected as `ConstituentImbalance` rather than inventing a chemical reaction.
2. A single constituent ledger mixing mass and molar quantities is rejected as `MaterialCompositionUnresolved`.
3. A material with no declared composition cannot be assumed to be a characterized leaf and is rejected as `MaterialCompositionUnresolved`.

The existing BCC93 positive-path regression continues to cover complete heterogeneous mass-fraction partitioning, declared-ledger mismatch rejection and partial-composition rejection. The existing molar elemental accounting path remains unchanged.

## 5. Verification

CI run [#47848276075](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47848276075) passed on code commit `c7b59624cd5763ead56aadb6567279525a82f6f8`:

- `cargo fmt`
- Clippy with warnings denied
- 284 workspace Rust tests
- GUI typecheck and build

## 6. Why no further chemistry model was added

The approved source directions do not yet select the exact material-definition instances, protonation/hydration forms, molar-mass values, target-demand vectors, chemical reactions, route yields, cofactor/redox effects or transport realizers needed to define a scientifically grounded mass-to-mole or chemical-reaction accounting contract.

Adding generic molecular weights or converting arbitrary mass quantities to elemental totals now would manufacture missing biological/chemical parameters. Adding a D5-only ledger would also violate the established shared-engine architecture. The correct current behavior is to reject unresolved chemical mass accounting and retain the shared constituent/atomic-commit boundary.

## 7. Next implementation gate

Before broadening the shared contract, select and pin the minimum actual material-definition set needed by the already-approved M1 source policies and selected founder target demands. For each exact definition, establish:

- chemical identity, including relevant protonation/hydration form;
- authoritative chemical composition and elemental stoichiometry;
- a sourced molar-mass basis only where mass↔mole conversion is required;
- quantity basis and units for every input/output;
- complete products, coproducts, unreacted source and residual disposition;
- route-specific ATP, redox/cofactor and carbon-skeleton effects;
- explicit D4/D5/D6 ownership and downstream compatibility;
- source provenance, local availability and transport realizer where environmental.

Only then decide whether the shared contract needs a typed mass-to-mole composition representation, a more general composition basis, or no new abstraction. Do not infer source suitability from catalog presence.

## 8. Explicitly open

Exact nitrogen source membership and ammonium-assimilation capability; orthophosphate transporter/coupling; cysteine transporter/coupling; external amino-acid subset; founder R3/PG/membrane target-demand declarations; exact T0 composite recipe; source chemical definitions; molecular masses; D5 reactions and coproducts; ATP/redox; capacities/kinetics; and executable D5→D6 pathways remain open. M1 remains unproven.


## Hierarchical composition clarification — BCC95

The shared mass-fraction validator now recursively expands nested complete heterogeneous definitions to chemically defined leaf identities. A chemical leaf may be balanced by exact ID/version and mass when it remains the same material; it cannot be converted to a different chemical identity through this basis. This is physical constituent partitioning, not chemical reaction balancing or elemental mass inference. See [BCC95](BALANCED-CLOSURE-CYCLE-95-HIERARCHICAL-MASS-FRACTION-ACCOUNTING.md).


## BCC130 source-decision supersession — 2026-12-07

BCC130 supersedes the earlier candidate-source wording in this record for the first M1 organism profile. The approved direction is defined L-glutamine/L-glutamate via ATP-coupled GlnPQ-like uptake and inorganic orthophosphate via ATP-dependent uptake with explicit aqueous speciation. A free-cysteine environmental pool is not assumed; sulfur acquisition remains blocked pending a supported free-cysteine, cystine or cysteine-containing-peptide route plus redox/persistence accounting. Other amino-acid source membership is derived from actual R3/PG demand after compatible T0 and enabled internal-route supply are reconciled. The constituent-accounting and chemistry requirements in this record remain in force. See [BCC130](BALANCED-CLOSURE-CYCLE-130-APPROVED-M1-D4-SOURCE-STRATEGY.md).
