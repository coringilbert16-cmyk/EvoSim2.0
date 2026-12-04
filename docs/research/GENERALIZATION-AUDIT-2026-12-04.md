# Generalization Audit — Decisions Made 2026-12-04

**Status:** Governing-philosophy audit of BCC16–BCC20 and the associated M1 checklist. This is a consolidation and interpretation record, not a new biochemical design cycle. No new molecular inventory, source species, pathway, coefficient, quantity, transaction category, or viability claim is approved.

## Governing rule

Research at whatever level is necessary to establish scientific validity; simulate only the minimum functional, material and energetic detail necessary to preserve biological behavior and evolutionary flexibility.

The simulation should represent capabilities, constraints, aggregate material classes, ownership, and conserved resource flows. Molecular identities, stereochemical intermediates, named enzymes, individual proteins, and detailed pathways remain research/reference evidence unless a concrete modeled outcome cannot be represented without them.

## Audit disposition

### BCC16 — Amino-acid input handoff

**Retain as a general transaction rule:** acquired material remains in one authoritative acquired-material inventory; a consuming operation may accept it only when compatible; any conversion must be explicit; material is debited once; outputs and ownership changes are accounted.

**Generalize:** D4/D5/D6/D7 examples involving amino acids are instances of the existing generic acquisition, optional processing, synthesis, and assembly contracts. Do not create amino-acid-specific runtime machinery, an amino-acid D5 subsystem, or a separate direct-source mechanism. The R2 distinction is useful only where it prevents duplicate ownership or an invalid material shortcut.

### BCC17 — Aggregate R3 machinery obligations

**Retain:** the founder must collectively possess and maintain the functional capabilities required for M1.

**Generalize:** the nine listed obligations are not nine machinery inventories, nine protein groups, or nine separately modeled subsystems. Treat them as acceptance coverage, grouped under a small set of functional domains:
- boundary exchange and resource acquisition;
- energy and material transformation;
- information-directed function and renewal;
- structural integrity, homeostasis, and repair;
- required spatial/environment interaction.

A single realizer may support multiple functions; alternative realizations remain possible. R3 is an aggregate functional-protein/material class, not a list of proteins or a mandatory universal composition vector.

### BCC18 — Reference R3 composition

**Retain as research evidence:** the 20 proteinogenic amino-acid identities provide a broad reference envelope for protein composition.

**Do not promote to runtime specification:** no 20-item source inventory, residue-level composition, whole-cell proteome, empirical percentage vector, or founder-specific external requirement follows from this reference. Use an aggregate composition/constituent summary only if needed to validate material conservation or compatibility. Source requirements depend on the selected founder strategy and its actually enabled capabilities, not an assumed natural-strain auxotrophy/prototrophy profile.

### BCC19 — Amino-acid routes and N/P/S compatibility

**Retain as general constraints:**
- source presence does not imply accessibility, uptake, compatibility, or usability;
- source acquisition and conversion must be represented by valid configured capabilities;
- no material or constituent may be counted twice;
- internal synthesis and external acquisition are alternative strategies;
- no route is assumed merely because it occurs in a reference organism;
- all material and energy effects must remain conserved.

**Generalize:** cysteine, methionine, glutamine, glutamate, ammonium, nitrate, sulfate, and orthophosphate are candidate/reference examples, not a committed source recipe or a set of mandatory specialized pathways. Their specific chemistry matters when selecting or validating a concrete environment/strategy, but does not require separate molecule-specific runtime state by default.

### BCC20 — PG stereochemical precursor and bridge-ligation boundary

**Retain:** the approved *Lactococcus lactis*-like PG descriptor as a reference chemotype; the general requirement that the selected support structure must be constructible, maintainable, and materially/energetically accounted; and the rule that a selected chemotype's material compatibility must be respected.

**Generalize:** the five named precursor obligations and the AslA-like ligation example are reference-chemotype validation details, not five mandatory runtime inventories, named enzyme states, or a universal blueprint for all organisms. Represent PG/support-layer production and renewal at aggregate functional resolution. Preserve stereochemical distinctions as compatibility constraints only when they affect whether the selected chemotype can actually be built; do not model individual intermediates or ligation machinery unless a concrete outcome requires that added resolution. D-Asp amidation remains non-baseline and optional.

## Shared rules to use instead of subsystem-specific expansion

1. **Material:** every operation has compatible inputs and accounted outputs, transfers, incorporation, recycling, or loss. No creation, destruction, or double ownership by omission.
2. **Energy:** energy is finite and accounted; operations cannot receive free ATP or hide required energy effects.
3. **Function:** configured capabilities exist only when supported by functioning, accounted realizers and required conditions.
4. **Maintenance:** structures, machinery, and information remain functional only through supported processes using finite resources.
5. **Environment and space:** resources are finite, local, and accessible only through configured interactions; T0 internal seed material remains distinct from environmental inventory.
6. **Evolution:** alternative chemotypes, source strategies, and functional realizations are allowed when they satisfy the same general constraints.
7. **Transactions:** preserve existing generic acquisition, processing, synthesis, assembly, ownership, and atomicity contracts. Do not create a new transaction or ledger for each biochemical example.

A single shared conservation/accounting framework should serve all workstreams. It need not expose separate detailed ledgers for PG, membrane, R3, information material, and energy in the runtime. Target-specific detail belongs in configuration or validation only when it changes compatibility, conservation, or a modeled outcome.

## Checklist and traceability corrections

- Keep the nine M1 workstreams as balanced roadmap/acceptance headings, not nine demands for equally detailed subsystem models.
- Treat BCC16–BCC20 research documents as evidence and decision traceability; their enumerated biochemical examples are not automatically runtime requirements.
- Record the generalization interpretation in the authoritative Development Checklist and preserve its existing history.
- The checklist currently contains BCC19 as its latest visible appended pass; BCC20 is not present in the checklist text inspected during this audit, despite the separate BCC20 repository record and board card. This audit entry records BCC20's disposition and closes that traceability mismatch without rewriting prior history.

## What remains genuinely open

Only functional questions that could change M1 behavior remain open at this abstraction level:
- whether the configured founder has the aggregate capabilities needed for acquisition, energy, metabolism, boundary maintenance, information function, repair, and required spatial interaction;
- whether finite environmental and T0 resources are compatible and sufficient for the declared M1 operating horizon;
- whether the shared material/energy accounting can represent all competing operations without double spending or hidden sources;
- whether structures and machinery can be maintained after T0 using ordinary configured operations;
- whether the executable model enforces conservation, ownership, atomicity, failure behavior, and reproducibility.

Do not reopen amino-acid membership, PG intermediate lists, enzyme identities, detailed pathways, source concentrations, stoichiometric coefficients, or subsystem ledgers unless one of these functional questions cannot be answered at the current resolution. If greater resolution is necessary, document the specific modeled outcome that fails, the minimum added state, and why a coarser representation is insufficient.

## Explicit non-claims

This audit does not establish final environmental source inventory, quantitative sufficiency, a complete maintenance cycle, implementation, executed tests, or M1 viability. It does not remove the need for scientifically valid chemistry in research; it limits how much of that chemistry enters the simulation.


## Audit of the other decisions made today (BCC8–BCC15 and M1 setup)

- **Environmental provisioning principle (BCC12): retain.** If the environment lacks a resource required by the configured organism, provide a scientifically appropriate finite local source. This is a general environmental rule, not a mandate to add multiple physical phases or source species.
- **Initial dissolved recipe (BCC11 and earlier MVS setup): treat as configurable environmental initial-condition data, not a mandate to simulate every dissolved species or equilibrium species independently.** Preserve only the aggregate composition/resolution needed for the selected environmental behavior and conservation. Analytical totals and equilibrium-derived species must not be double-counted. The provisional numerical recipe remains provisional; its detail is justified only if aqueous chemistry or organism access depends on it.
- **Glucose, N/P/S and amino-acid candidates (BCC8–BCC15): retain as candidate resource strategies and evidence, not a locked universal nutrient recipe.** A source class can be represented coarsely where identity-specific chemistry does not change behavior. Source-specific chemistry belongs in configuration/validation when needed to establish compatibility or persistence.
- **Cysteine persistence, sulfate reduction, ammonium/nitrate assimilation, orthophosphate usability, and source-form questions:** these are examples of a broader rule—chemical presence is not functional availability. Do not instantiate each as a separate runtime subsystem unless the selected strategy actually uses it.
- **T0 composite material:** retain the approved finite, abiotic, founder-internal seed concept, including usable and non-usable fractions needed to exercise ordinary acquisition/processing. Represent it as aggregate composite material with sufficient constituent metadata for conservation and compatibility; do not expand it into a molecule-by-molecule inventory. It remains distinct from environmental pools and is not a D4 acquisition event.
- **D4/D5/D6/D7 and ownership contracts:** retain their generic boundaries because they prevent hidden conversion, double spending, and free creation of functional material. Their repeated application to each biochemical example should not produce parallel transaction categories or duplicate ledger systems.
- **Nine M1 workstreams:** retain as the user's balanced progress/checklist structure. They are not a requirement that each workstream acquire a detailed biochemical submodel at the same pace.

This extends the audit across the decisions made today, not only BCC16–BCC20. The same resolution test applies throughout: if an environmental parameter, source identity, intermediate, or pathway does not change a represented outcome, it should remain configuration/reference metadata rather than new runtime state.
