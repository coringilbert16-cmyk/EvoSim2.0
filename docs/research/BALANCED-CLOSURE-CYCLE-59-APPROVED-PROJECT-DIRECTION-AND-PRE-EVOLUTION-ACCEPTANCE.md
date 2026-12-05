# BCC59 — Project Direction Decisions: Coarse-Grained Biology, Bootstrap Founder, and Pre-Evolution Acceptance

**Date:** 2026-12-05  
**Status:** User-approved project direction; implementation/quantitative closure still outstanding  
**Authority:** User approval in the project conversation, 2026-12-05. This record captures scope and acceptance direction; it does not silently approve biological recipes, quantities or mechanisms.

## 1. Approved direction

The user approved all five recommendations below, with the explicit sequencing clarification that evolution comes only after reproduction has been demonstrated to work.

### 1.1 Generalized quantitative biology

Use biologically meaningful mechanisms, conservation and constraints with coarse-grained equations. Prefer experimentally supported values where available. Where exact values are unavailable, allow generalized calibrated parameters only when their assumptions, uncertainty, provenance and applicability are explicit. Do not simulate every molecule or invent arbitrary reaction costs, resource quantities, ATP yields, concentrations or capacities.

### 1.2 Finite initial environment

The initial environment is a finite, explicitly inventoried material supply. Necessary feedstocks may be introduced in scientifically appropriate accessible forms (e.g. dissolved or suspended) when the environmental dependency audit shows they are required. No material appears spontaneously, no implicit replenishment occurs, and no hidden external input is allowed. Replenishment and environmental cycles are later extensions requiring explicit rules and accounting.

### 1.3 Bootstrap founder

The M1 founder may receive a finite heterogeneous composite stock inside the cell at T0. It must contain enough usable material to bootstrap the enabled essential processes and enough incompatible/unusable material to exercise discrimination and processing constraints. It must not be an unlimited reserve or permanently replace environmental acquisition. Every constituent remains provenance-tracked, catalog-pinned, typed and finite. Exact composition, quantities, sufficiency and ATP reserve remain evidence/closure tasks; this approval does not invent them.

### 1.4 Functioning-organism acceptance path

The acceptance path must demonstrate more than an initialized Living label or isolated successful transactions. It must establish:
- essential resource acquisition and processing;
- usable metabolic energy production and explicit energy accounting;
- synthesis and maintenance of required biological materials;
- membrane, structural and information-system continuity;
- self-maintenance under finite resources and environmental constraints;
- growth only where required by the selected reproductive strategy;
- successful reproduction and establishment of viable descendants;
- repeatable operation without indefinite dependence on the T0 founder reserve.

Preserve the existing milestone distinction: M1 proves a viable, self-maintaining founder; the subsequent reproduction milestone proves reproductive operation and viable offspring establishment. Do not silently redefine M1 to include all reproductive mechanics where the charter assigns them to M2. The overall pre-evolution acceptance gate is not passed until reproduction works.

### 1.5 Evolution sequencing

Evolutionary dynamics are explicitly deferred until reproduction has been demonstrated to work. First establish a functioning organism and then successful reproduction/viable descendant establishment. Only after that gate may mutation, heritable variation, selection and population-level evolutionary dynamics be treated as the next active milestone. This is a sequencing decision, not a permanent prohibition on evolutionary capabilities.

## 2. Milestone interpretation

The approved sequence is:

1. **M1 — viable founder:** initialize the reference-profile organism and demonstrate sustained essential-function maintenance under finite, causally constrained conditions.
2. **M2 — reproduction:** demonstrate the approved reproductive process, correct material/information allocation, offspring establishment, lineage records and viable descendants; repeatability must be demonstrated without hidden resource creation.
3. **M3 — evolution:** only after M2 acceptance, enable and validate heritable variation and evolutionary dynamics such as selection.

M1 and M2 acceptance suites remain separate, consistent with the Master Charter. The combined **pre-evolution organism proof** requires both M1 and M2. M3 is not a prerequisite for proving reproduction.

## 3. Decision delegation

The assistant is authorized to resolve implementation details that preserve these approved principles, including Rust architecture, ownership, validation, transaction mechanics, equations derived from supported evidence, tests, documentation and sequencing of technical work.

The assistant must bring decisions back to the user when they materially change:
- biological mechanisms or capabilities;
- the organism's intended reference profile;
- environmental scope or resource-source policy;
- scientific assumptions or unsupported parameterization;
- milestone acceptance or project scope.

Technical convenience alone is not authority to alter these boundaries. Unknown remains unresolved rather than silently defaulting to zero, absent, free or supplied.

## 4. Immediate implementation consequences

1. Convert the principles into explicit decision-register and roadmap entries.
2. Preserve the charter's M1/M2 distinction and add M3 as the post-reproduction evolution milestone.
3. Audit the existing founder manifest and M1/M2 acceptance matrices against finite-bootstrap and sustained-operation requirements.
4. Build a complete source-to-function dependency closure for all essential M1 processes, using generalized quantitative equations and evidence provenance.
5. Close and implement one executable biological vertical slice at a time, with transaction-level conservation and integration tests.
6. Build M2 reproduction only after the M1 maintenance and energy/material dependencies it requires are executable.
7. Do not begin evolutionary dynamics until reproduction acceptance passes.

## 5. What this decision does not approve

It does not select:
- a named organism or transporter;
- a specific substrate, nutrient recipe or environmental concentration beyond existing approved decisions;
- T0 composite fractions, quantities or ATP reserve;
- arbitrary kinetic constants, reaction costs or uptake capacities;
- a reproductive strategy or molecular implementation not already approved;
- environmental replenishment, hidden energy inputs or biological detritus;
- evolutionary mechanisms before reproduction is proven.

## 6. Acceptance evidence

The project must distinguish:
- specified requirements;
- implemented code;
- authored tests;
- passing tests/CI on the exact relevant commit;
- successful integrated simulation runs;
- independently supported biological validity.

No checklist item is marked complete solely because a design or test has been written. The pre-evolution proof requires reproducible integrated evidence for both M1 maintenance and M2 reproduction/viable descendant establishment. Evolution remains deferred until that evidence exists.
