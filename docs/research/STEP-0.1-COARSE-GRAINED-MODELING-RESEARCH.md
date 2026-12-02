# Step 0.1 Research Note — Coarse-Grained Scientific Modeling for EvoSim2.0

**Status:** Research finding and recommended working framework; not a new user-approved scientific decision.
**Scope:** Select the appropriate modeling scale for chemistry, materials, environmental conditions, organism processes, and spatial transport.
**Project constraint:** EvoSim2.0 does not track every individual atom, ion, or molecule. It models aggregate inventories and biologically relevant transformations.

## 1. Executive finding

EvoSim2.0 should use a **coarse-grained, spatially explicit, hybrid process model**.

The simulation state should primarily represent:
- aggregate quantities of identified compounds and broader materials;
- material composition and relevant conserved constituents;
- locally accessible versus inaccessible fractions where justified;
- environmental conditions as continuous or typed patch variables;
- organism-owned material pools, structures, ATP reserve, and information-bearing material;
- transformations/processes that move or convert aggregate quantities;
- discrete organisms, footprints, occupancy, lifecycle events, and inheritance.

It should not instantiate individual molecules or ions as general-purpose simulation entities. Molecular-scale research remains useful as evidence for aggregate parameters, reaction stoichiometry, transport coefficients, and mechanism constraints.

This is consistent with established modeling practice: continuum/mesoscopic models use density or concentration fields instead of tracking individual particles when particle numbers are sufficiently large; coarse-grained whole-cell models use aggregate counts for many molecular species; and microbial growth models connect reaction networks to cellular and population behavior through simplifying assumptions.

## 2. Evidence comparison

### 2.1 Continuum and mesoscopic modeling

**Multi-scale computational modelling in biology and physiology** (review):
https://pmc.ncbi.nlm.nih.gov/articles/PMC7112301/

Relevant finding: when particle numbers are sufficiently large, a system can be represented as a continuum; fluxes can be modeled through diffusion/convection and spatially varying density functions rather than individual particles or particle groups.

EvoSim implication: patch inventories and concentrations are appropriate for environmental transport. Individual particle tracking is not required to represent patch-to-patch material movement.

Limitation: continuum approximations are less appropriate when small copy numbers, stochastic single-event effects, or individual molecular identities are central to the question. Those cases should be represented only in targeted submodels if they become necessary.

### 2.2 Coarse-grained whole-cell models

**The E. coli Whole-Cell Modeling Project**:
https://pmc.ncbi.nlm.nih.gov/articles/PMC11163835/

Relevant finding: the model distinguishes bulk molecules, represented by total counts per species and compartment, from selected unique molecules whose individual attributes matter. Processes update state in discrete steps with coordination to avoid conflicting updates.

EvoSim implication: aggregate pools are scientifically established even in detailed whole-cell models. EvoSim can use a more strongly aggregated representation because its target is emergence and evolution across spatial environments, not molecularly resolved cell physiology. The process/state separation also supports the project's Transformation Engine and Simulation Engine responsibilities.

Limitation: the E. coli project is much more molecularly detailed than EvoSim needs; it is a precedent for aggregation, not a requirement to copy its molecular inventory.

### 2.3 Kinetic versus stoichiometric / constraint-based modeling

**Mathematical modelling of microbes: metabolism, gene expression and growth**:
https://pmc.ncbi.nlm.nih.gov/articles/PMC5721159/

**Metabolic Modelling as a Framework for Metabolomics Data Integration and Analysis**:
https://pmc.ncbi.nlm.nih.gov/articles/PMC7465778/

**Model-based metabolism design: constraints for kinetic and stoichiometric models**:
https://doi.org/10.1042/BST20170263

The literature distinguishes:
- kinetic models, which represent time-dependent concentrations and rates but require many parameters;
- stoichiometric/constraint-based models, which enforce reaction balances and can cover larger networks but commonly assume steady or pseudo-steady state and do not by themselves provide full transient concentration dynamics;
- hybrid approaches that combine reaction stoichiometry, constraints, and selected dynamic rate laws.

EvoSim implication: neither a pure steady-state FBA model nor a detailed ODE for every reaction is a suitable universal engine. Use aggregate reaction definitions with stoichiometric material accounting as the invariant foundation, then add dynamic rate/feasibility rules where the simulation needs time-dependent behavior. Use steady-state/constraint-based methods as analysis, calibration, or pathway-feasibility tools—not as the sole world simulation.

### 2.4 Thermodynamic and mass-balance constraints

**Model-based metabolism design: constraints for kinetic and stoichiometric models**:
https://doi.org/10.1042/BST20170263

**Shrinking the Metabolic Solution Space Using Experimental Datasets**:
https://doi.org/10.1371/journal.pcbi.1002662

Relevant findings: mass balance, energy balance, reaction directionality, thermodynamic feasibility, and flux bounds are core constraints. Thermodynamic constraints can restrict reaction direction using Gibbs energy and relevant concentrations.

EvoSim implication: coarse-graining must not mean arbitrary conversion. Aggregate transformations still need balanced composition and defensible energy consequences. If a reaction's full molecular mechanism is abstracted, the aggregate transformation must still account for the conserved constituents and energy ledger quantities that the model claims to represent.

Limitation: exact thermodynamic feasibility may require chemical potentials, activities, and concentrations that are not always available. Do not invent them. Mark parameters provisional/unresolved and use conservative feasibility constraints until evidence supports more detail.

### 2.5 Microbial resource stoichiometry

**Carbon use efficiency of microbial communities: stoichiometry, methodology and modelling**:
https://pubmed.ncbi.nlm.nih.gov/23627730/

Relevant finding: microbial growth efficiency depends on resource composition, stoichiometric constraints, nutrient limitation, environmental drivers, and maintenance/energy-spilling costs. A single universal efficiency value is not appropriate across all contexts.

EvoSim implication: biomass production and organism growth should depend on balanced resource availability and energy costs, not a fixed arbitrary conversion ratio. Published ecosystem-level averages are context-specific and should not be inserted as universal organism parameters.

## 3. Recommended EvoSim representation

### 3.1 Environmental material inventory

Each patch should contain aggregate inventory entries, not particle objects. An entry should conceptually identify:
- material/compound identity and catalog version;
- aggregate quantity and canonical unit;
- composition metadata (for defined compounds, elemental stoichiometry; for heterogeneous materials, an appropriate composition description or range);
- phase/state or material form only when it affects access or transformations;
- accessible fraction or accessibility rule, where supported;
- provenance and parameter status.

Do not require every material to have a fully resolved molecular formula. A heterogeneous material such as clay can be represented as a material with a composition profile and usable fractions, rather than falsely treated as a pure compound.

### 3.2 Organism state

Organisms should own aggregate internal material pools and structural state. Existing project concepts (including R1–R10 pools, ATP reserve, structures, and the opaque information-bearing payload associated with its material carrier) should be represented at their approved abstraction level.

Do not create per-molecule instances for ordinary metabolites, ATP, membrane constituents, or genetic material. Track individual identity only for entities whose individuality is itself biologically or computationally meaningful (for example, organism identity, lineage, or explicitly modeled process instances).

### 3.3 Environmental conditions

Represent patch temperature, pH, pressure where applicable, salinity, and water availability as typed local state variables with provenance and validity/consistency rules. These variables are not instructions to instantiate every ion or water molecule.

For example:
- pH is a logarithmic condition variable, not a direct inventory of individually tracked hydrogen ions;
- salinity can be an aggregate property and/or derived from selected dissolved-material pools, depending on the approved environmental schema;
- water availability can be a condition or derived quantity, but must not be double-counted as both an independent resource and an already represented material pool.

Any derived variable must have explicit ownership and derivation rules to avoid duplicate accounting.

### 3.4 Transformations

A transformation should operate on aggregate quantities:
- material requirements and outputs;
- composition/stoichiometric balance;
- feasibility constraints based on local conditions and organism capabilities;
- rate or amount limits appropriate to the model's time step;
- energy costs/yields and dissipation;
- ownership and transaction scope.

The transformation engine evaluates against a consistent snapshot; the simulation engine coordinates conflict resolution and atomic commits. Evaluation must not independently spend or reserve material.

### 3.5 Spatial transport

Environmental redistribution should transfer aggregate quantities between adjacent hex patches, respecting finite boundaries and conservation. Diffusion-like behavior can be represented through concentration gradients and transport coefficients/rules at patch scale. No individual molecule trajectories are needed.

Organism movement remains distinct: twelve headings are locomotion directions, not environmental transport channels. Movement rates, distance, costs, barriers, and footprint geometry remain open parameters/mechanics.

## 4. Model selection recommendation

| Concern | Recommended representation | Avoid |
|---|---|---|
| Common compounds | Aggregate quantity by compound identity | One object per molecule |
| Heterogeneous materials | Material identity plus composition profile and accessible fraction | Pretending every material is a pure molecule |
| Patch chemistry | Typed concentrations/conditions and aggregate inventories | Tracking every ion to calculate pH |
| Reactions | Stoichiometric aggregate transformations with selected dynamic rules | Unbalanced arbitrary resource conversion |
| Energy | Explicit energy accounting linked to transformations and ATP state | Free energy points disconnected from material transformations |
| Diffusion/redistribution | Patch-level flux/transfer rules | Particle-by-particle random walks as the default |
| Organisms | Discrete entities with aggregate internal state | Atomistic cell simulation |
| Evolution | Discrete lineage, inheritance, variation, and selection mechanisms | Assuming molecular detail is necessary for evolution |

## 5. Important caveats and unresolved research

1. **Resolution is question-dependent.** Aggregate pools are appropriate for most world and organism bookkeeping. A targeted finer-grained submodel may be justified if a particular phenomenon cannot be represented credibly otherwise.
2. **Aggregation does not remove conservation obligations.** Every transformation must preserve whatever elemental/material constituents are within the model's declared accounting boundary.
3. **Chemical identity versus material identity must remain distinct.** Pure compounds can use formula/stoichiometry; complex natural materials may require ranges, fractions, or empirically defined categories.
4. **pH, salinity, and water availability require careful semantics.** They may be derived from aggregate state or independently configured conditions, but must not become duplicate spendable inventories.
5. **No universal kinetic detail.** Use detailed kinetics only for well-supported, outcome-critical transformations. Elsewhere use calibrated aggregate rates, constraints, or explicit provisional ranges.
6. **No arbitrary universal growth efficiency.** Growth must reflect resource composition, energy availability, maintenance, and environmental limitations.
7. **No numerical values are approved by this research note.** Parameters remain subject to the project's established/provisional/undecided status system.

## 6. Proposed acceptance tests for the abstraction layer

- A material can be represented and transferred without creating individual particle entities.
- Aggregate quantity remains conserved across patch transfers, except for explicitly modeled boundary exchange or sources/sinks.
- Transformation inputs and outputs balance all declared conserved composition components.
- A failed transformation leaves all inventories and energy state unchanged.
- pH/salinity/water availability do not silently duplicate material or energy inventories.
- Heterogeneous material composition can be represented without requiring a false single molecular formula.
- Changing spatial resolution or patch size does not silently change total world inventory.
- Detailed kinetic parameters can be omitted where an approved coarse-grained rule is sufficient, while uncertainty/provenance remains visible.

## 7. Research conclusion

The recommended model for EvoSim2.0 is a **spatially explicit, coarse-grained, conservation-constrained hybrid simulation**. It should use aggregate material pools and patch-level environmental fields, with discrete organisms and explicit transformation processes. Molecular-level research informs the model but does not dictate its runtime entity granularity.

This note establishes a research recommendation only. It does not silently close open scientific decisions, assign uncalibrated numbers, or replace the authoritative developmental board.
