# M1 resource ownership and transformation execution audit

**Status:** Architecture audit completed; no production pool quantities or executable pathway flux added.  
**Audited revision:** `m1/dap-succinylase-pathway-definitions` at `e0421f669ae46805652b5627818f5a68054b82d1`.  
**Purpose:** Establish whether the existing organism ownership and transaction architecture can support finite-resource NADPH regeneration and mDAP precursor synthesis without introducing a parallel inventory.

## Findings

### 1. Existing organism material ownership is sufficient as the starting architecture

`OrganismMaterialState` already separates:
- the ten R1–R10 functional resource pools and their shared ATP reserve;
- acquired raw-material inventory;
- generated-product inventory; and
- organism-owned cytosolic dissolved-solute inventory.

The aggregate checks material identity/version ownership across these inventories, preventing one identified material from being simultaneously owned in multiple material inventories. The cytosolic-solute inventory is explicitly separate from R1–R10; it is not an eleventh resource category.

There is also a distinct `OrganismCytosolState` with free-substrate observations. Its documented contract ties those free-substrate amounts to R6 and treats them as observations backed by the R6 allocation, not as an additional independent stock. Do not add a second authoritative pool for these same molecules.

### 2. Cytosolic material effects already have a typed owner and runtime implementation

The existing `TransformationAccountingLocation::OrganismCytosolicSolutes` resolves the owner reference `<organism-id>/cytosol`. Runtime staging can debit or credit exact material identities in that inventory. The inventory can accept a first credit from an explicitly absent state, but unresolved state and unavailable inputs fail closed.

The existing R-pool owner convention is `<organism-id>/R<n>`; acquired material and product inventory have their own typed locations and owner references. The glucose entry reaction already reads glucose from R6 (`UsableCarbohydrates`) while pathway intermediates and outputs use the cytosolic-solute owner.

This is a coherent ownership model for the planned pathway. No new NADPH/NADP+ owner type or parallel metabolite ledger is justified by the audit.

### 3. Shared transformation staging and atomic publication already exist

The generic runtime path:
1. checks that proposal effects match the typed definition ports and resolve to the declared owners;
2. validates material resolution requirements;
3. stages input debits and output credits into an isolated clone;
4. applies regional/phase effects and any explicitly declared ATP-reserve effect;
5. returns the candidate for publication through the existing versioned-state transaction boundary.

The generic `commit_transformation_candidate` path binds the request to the exact definition, stages the effects against the expected snapshot, and publishes through the shared AUD-089 commit coordinator. This is the appropriate path for the chemistry; do not create a separate pathway-specific inventory or commit system.

ATP reserve ownership is explicit as `<organism-id>/atp`. The reserve is separate from material inventories and is changed by the proposal's `TransformationAtpEffect`.

### 4. Pathway definitions do not themselves execute chemistry

The mDAP and oxidative pentose-phosphate definitions currently establish typed ports, stoichiometric identities and profile-pinned handoffs. They do not select a real reaction extent or establish sustained flux. A definition-specific evaluator must produce a proposal bound to the exact runtime snapshot; that proposal must then pass the shared staging and commit path.

Consequently, profile inclusion and a valid pathway dependency graph do not imply that a reaction can run. Exact finite source quantities, material resolution, ATP sufficiency, catalytic capability and a valid proposal remain prerequisites.

## Issues to resolve before the first pathway execution

### A. Reconcile ATP material accounting with the ATP reserve debit

The LysC definition declares ATP as a consumed cytosolic material input and also declares one ATP consumed per extent through `TransformationAtpSpecification::PerExtent`. The shared runtime applies consumed material-port effects and the ATP-reserve effect independently. Unless these are explicitly proven to represent distinct quantities, this can debit the same ATP twice.

The glucokinase definition, by contrast, declares an ATP-reserve debit but no ATP material input port, while declaring ADP as a cytosolic coproduct.

Before executing either pathway, establish one consistent conservation contract for ATP and ADP:
- identify whether the ATP reserve is the authoritative ATP molecule inventory or a distinct energy-accounting reserve;
- ensure each reaction consumes ATP exactly once;
- ensure the ADP coproduct and ATP reserve change are consistent; and
- add tests that detect double debit or unbacked ADP production.

Do not fix this by silently removing an input or changing pool quantities. The accounting semantics must be explicit and consistent across both reactions.

### B. Establish source ownership and evidence without seeding resources

The current M1 initial field establishes environmental aspartate, not an intracellular glucose or NADP(H) starting stock. The audit found no justification for inventing intracellular glucose, NADP+, ATP, Mg2+, PLP or Zn2+ quantities.

The next step is to trace the existing acquisition and founder-initialization routes for each required material, identify which source and ownership domain is authoritative, and retain unresolved/absent states where evidence is not available. Glucose must enter the R6 pool through the existing source/allocation process; cytosolic NADP(H) must be represented in the existing cytosolic-solute inventory.

### C. Keep free-substrate observations distinct from owned stock

Where a transformation requires a cytosolic substrate concentration or free-substrate observation, use the existing cytosol state and its R6 backing contract. Do not count that observation as additional material on top of the R6 or cytosolic-solute inventory.

### D. Provide executable proposal evaluation and capability evidence

The pathway definitions use evidence-bound extents but do not supply calibrated kinetics, enzyme abundance, substrate availability or catalytic capability. A first executable reaction therefore needs a narrowly scoped evaluator that:
- reads only the exact current snapshot;
- derives an extent bounded by every required finite input and the relevant catalytic/ATP constraints;
- creates typed input/output effects matching the definition;
- fails or defers when any required evidence or owner is unresolved; and
- commits only through the shared transformation transaction path.

No production rate, pool amount, enzyme quantity or startup reserve should be invented to make the test pass.

## Recommended implementation order

1. Resolve the ATP/ADP conservation contract and add regression tests for the LysC/glucokinase accounting distinction.
2. Trace and document authoritative source/initialization ownership for glucose, NADP(H), ATP and retained cofactors. Preserve unresolved quantities rather than seeding them.
3. Implement one minimal, snapshot-bound executable transformation using already evidenced finite inputs and the generic proposal/commit path.
4. Reuse that path for the oxidative PPP sequence, then the mDAP sequence, once their source pools and capability evidence are available.
5. Only then connect mDAP output to the existing exact regional PG repair demand.

## Explicit non-goals

This audit does not add pool quantities, create free metabolites, assign enzyme abundance or catalytic rates, alter the M1 initial field, implement pathway flux, expand the repair pathway, or demonstrate organism viability.

**M1 remains NOT DEMONSTRATED.**
