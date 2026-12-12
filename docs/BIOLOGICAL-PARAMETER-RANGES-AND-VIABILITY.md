# Biological Parameter Ranges, Viability and Environmental Fit

**Decision:** EVO-BIO-002 — ESTABLISHED at the design-principle level (2026-12-12).  
**Scope:** General EvoSim model principle; initial implementation application is the M1 founder and its configuration.  
**Status boundary:** This decision establishes how biological parameters and viability are to be represented and evaluated. It does not approve numerical parameter values, probability distributions, a particular founder recipe, or a new evolution algorithm.

## Governing principle

Biological systems should generally be represented by physically constrained, configurable ranges of possible parameter values rather than by one universal fixed value or one supposedly correct biological configuration.

EvoSim must not encode a single ideal organism and then treat deviations from it as errors. It should represent the physically possible configurations, execute the modeled mechanisms, and allow functional performance and environmental fit to emerge from their interactions.

A founder configuration is one concrete instance within a broader space of plausible configurations. Demonstrating one viable founder proves that this instance can work under the tested conditions; it does not establish that its exact values are required for all viable organisms.

## Three distinct kinds of range

These concepts must remain separate. They answer different questions and must not be collapsed into one minimum/maximum field with ambiguous meaning.

1. **Physical or chemical admissibility** — values and combinations that are physically, chemically, geometrically and dimensionally possible under the model's declared assumptions. These are hard constraints. Invalid units, negative quantities where impossible, impossible composition totals, conservation violations and incompatible geometry must be rejected.
2. **Functional viability** — configurations that actually sustain the required biological functions when the model executes them. This is an outcome of the modeled mechanisms, resources, structures, energy accounting and conditions. It is not to be declared merely because values fall inside a hand-authored preferred interval.
3. **Environmental competitiveness** — among configurations that function, some may perform better under a particular environment or set of conditions. This is context-dependent and may change when the environment changes. It is relevant to selection only when the corresponding ecological and evolutionary processes are implemented and tested.

A physically admissible configuration may fail to function. A functionally viable configuration need not be the most competitive. A configuration that performs well in one environment may perform poorly in another.

## Goldilocks zones are emergent and context-dependent

Many biological variables have a range in which a process can function, with poorer performance or failure outside that range. EvoSim should normally discover this through the modeled process response, not by assigning every parameter a universal optimum.

For example, membrane composition, wall allocation, scaffold organization, ATP reserve and maintenance demand can interact. A change that is disadvantageous in isolation may be compensated by another trait or by a different environment. A configuration with a smaller reserve could still function if its energy demand is lower and its acquisition/conversion processes are adequate. Conversely, a reserve that is sufficient in one environment may be insufficient under greater maintenance demand or mechanical stress.

Therefore:
- do not assume parameters act independently;
- do not assign an isolated ideal value when function depends on a combination of values;
- do not turn a measured value from one species or condition into a universal optimum;
- do not encode environmental preferences as hard validity constraints unless they are genuinely physical/chemical constraints;
- record the conditions under which a configuration was evaluated;
- allow a viable region to shift when environmental conditions or interacting traits change.

## Ranges, intervals and distributions

A range is not automatically a probability distribution.

- A **bounded interval** states that a value is admitted between explicit lower and upper bounds. It does not say that all values are equally likely or equally common.
- A **distribution** states how values are sampled or weighted. It requires a justified distribution family, parameters, sampling scope and reproducibility rules. It must not be inferred from interval endpoints.
- A **joint or correlated parameter space** represents dependencies between values. It is required when independently selecting each parameter could create impossible or unsupported combinations.
- A **specific realized value** is the value used by one concrete organism/run. It should retain a traceable link to the parameter specification and evidence from which it was selected or generated.

Use the existing typed quantity and interval infrastructure where it fits, including MaterialQuantityInterval. Do not create a parallel range system solely for biological parameters. Extend existing configuration/parameter abstractions only where the existing representation cannot express the required semantics.

A parameter interval must retain its unit/basis and exact profile/configuration scope. Endpoints must be finite, ordered and dimensionally compatible. Integer counts remain integral. Zero, explicit absence and unresolved values remain distinct.

## Evidence and provenance

Every admitted range or distribution must identify what kind of evidence supports it. At minimum, preserve these distinctions:

- **Directly measured:** measurements from a defined organism, population, experimental method and conditions. Retain the measurement context and reported uncertainty; do not silently generalize it beyond its scope.
- **Literature comparator:** values reported for another organism, strain, species or condition. State why the comparison is relevant and where it may not transfer to the modeled profile.
- **Model-derived:** a value or interval calculated from explicit geometry, mass balance, stoichiometry, mechanics or another documented model. Retain the equation, inputs, assumptions and uncertainty.
- **Exploratory/provisional estimate:** a value or interval introduced to enable a clearly labeled model experiment despite incomplete evidence. It must include a rationale and an explicit uncertainty statement and must never be presented as experimentally measured.

Evidence class is not the same as confidence or precision. A narrow interval is not necessarily well supported, and a broad interval is not necessarily poor science. Preserve source, profile applicability, assumptions, uncertainty, derivation and version. When evidence does not support a numerical bound, leave the parameter unresolved rather than inventing one.

The source-evidence gate may admit an explicit provisional estimate when its rationale and uncertainty are recorded. That permits transparent experimentation; it does not promote the estimate to an established biological fact or remove other founder-readiness requirements.

## Coupled parameters and joint constraints

Many important quantities are coupled. Validation must evaluate the relevant combination, not merely validate each field independently.

Examples include:
- membrane constituent fractions and their total composition;
- PG parent composition and regional allocations, whose sum must match the parent;
- scaffold material, filament organization, geometry and mechanical contribution;
- ATP reserve, maintenance demand, bootstrap operations and available substrates;
- structural material quantity, geometry, capacity and derived resistance;
- acquired material stock, precursor synthesis and assembly demand.

Use exact-sum, conservation, geometry, capacity and compatibility rules where those rules are established. Where the dependency law or coefficient is not established, preserve the dependency as unresolved; do not fill it with an arbitrary cross-field threshold.

Where parameters are correlated, represent a joint admissible set or a validated configuration relationship. Do not independently sample each interval and assume the resulting combination is biologically or physically coherent.

## Application to the M1 founder

The first M1 founder should be treated as one demonstrable viable instance drawn from an explicitly documented configurable parameter space—not as the universal template for all organisms.

This applies to, among other things:
- membrane composition and quantity;
- PG composition, quantity and regional allocation;
- MReB-like scaffold composition and organization;
- PG carrier pool;
- ATP reserve and other acquired bootstrap materials;
- machinery capacity and relevant structural properties.

The current T0 structural baseline correctly leaves several positive inventories unresolved. This decision does not authorize filling those gaps with guessed midpoint values, literature comparator values or arbitrary positive defaults. Instead, future work should define evidence-backed ranges where possible, identify coupled constraints, and then select a traceable concrete point for an individual founder instance.

The full range/configuration metadata should remain available when a specific founder is instantiated. Choosing one point for a run must not erase the broader admissible range or make that point a universal default.

The founder's viability must be demonstrated by actual execution: finite material acquisition and conversion, energy accounting, structural maintenance, damage/repair where in scope, and sustained essential function without hidden replenishment. A parameter bundle passing schema validation is not by itself proof of viability.

## Environmental and evolutionary consequences

Environmental conditions are part of the evaluation context. A range that supports function under low mechanical stress or abundant nutrients may not do so under high stress or scarcity. The model should preserve the tested environment and outcomes so that this context is explicit.

Once reproduction, inheritance and selection are implemented, differences in heritable configurations may affect survival and reproduction under those conditions. The resulting prevalence of configurations should arise from modeled consequences. Do not preselect a universal optimum, reward a predetermined trait direction, or add an evolution algorithm merely to make parameter ranges meaningful.

Before those evolutionary systems exist, range exploration is a configuration and validation capability—not a claim that evolution is already occurring.

## Implementation requirements and acceptance checks

Implementation should proceed incrementally and reuse existing architecture.

1. Audit the existing ParameterValue, ParameterDefinition, EnvironmentConfiguration, provenance records and MaterialQuantityInterval before adding types.
2. Represent profile-scoped biological parameter intervals with canonical units/bases and explicit evidence/provenance.
3. Keep interval semantics separate from probability distributions and random sampling.
4. Support coupled constraints for composition totals, regional partitions, geometry, finite inventories and resource/energy feasibility where their governing rules are established.
5. Permit one explicit realized parameter value for a concrete founder while retaining its source range and evidence metadata.
6. Ensure run configuration pins the parameter specification/version and any random seed used for a later sampling operation.
7. Validate that physically impossible combinations are rejected, while not rejecting unusual but physically admissible configurations merely because they differ from a preferred reference.
8. Evaluate functional viability through the existing biological operations and accounting, not through a hard-coded viability score or a list of ideal values.
9. Keep exploratory estimates visibly provisional and prevent them from being mislabeled as measured or established.
10. Add tests for valid ranges, inverted/incompatible intervals, missing evidence, explicit provisional evidence, coupled constraints, deterministic realization where sampling is eventually supported, and preservation of range metadata through founder initialization.

Do not implement random sampling, evolutionary selection or a new optimization engine as a prerequisite for the first range representation. First make the ranges explicit, inspectable, validated and usable by founder configuration.

## Non-goals and safeguards

This decision does not:
- choose numerical ranges for unresolved M1 quantities;
- approve a specific membrane lipid ratio, PG density, MReB scaffold fraction, carrier count or ATP reserve;
- make every parameter independently variable;
- assert that every point in a physical interval is viable;
- prescribe uniform sampling or any other probability distribution;
- authorize environmental preferred operating ranges that conflict with existing environmental-configuration decisions;
- replace existing mechanics, material accounting, transformation execution or the shared configuration system;
- claim that M1, reproduction or evolution is complete.

## Related governing documents

- [Governing Scientific Charter](EVOSIM-2.0-MASTER-CHARTER.md)
- [Decision Status Register](DECISION-STATUS-REGISTER.md)
- [M1 Founder T0 Structural Baseline](M1-FOUNDER-T0-STRUCTURAL-BASELINE.md)
- [Step 0.1 Configuration Implementation](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)
- [Step 0.1 Quantity and Material Contracts](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md)
- [Development Roadmap](DEVELOPMENT-ROADMAP.md)

## First implementation slice — material-valued parameter ranges

The first code increment reuses the existing `MaterialQuantityInterval` and adds `MaterialQuantityParameterRange` in `configuration.rs`. This is intentionally limited to biological parameters whose values are absolute material quantities (amount, mass or count).

Each range retains:
- a stable `ParameterId`;
- typed minimum and maximum bounds through `MaterialQuantityInterval`;
- canonical unit/basis checked against the interval;
- the existing `ParameterProvenance`, including profile scope, source and rationale;
- a distinct `ParameterEvidence` classification: direct measurement, literature comparator, model-derived or provisional estimate;
- a required/optional marker.

Evidence fields must be nonblank. In particular, provisional estimates require both a rationale and an uncertainty statement. A range can check whether a concrete material quantity lies within its bounds; this is only a configuration-bound check, not a functional viability test.

A vector of these ranges participates in the existing `RunParameterSet` profile-scope and duplicate-ID validation. The type does not sample a value, infer a probability distribution, or silently turn a range into a concrete founder inventory.

### Deliberate limits of this slice

This is not yet the complete M1 parameter-space model:
- it does not yet attach a selected realized value to a range as persistent founder metadata;
- it does not yet express cross-parameter joint constraints;
- it does not define intervals for non-material domains such as geometric dimensions or dimensionless composition fractions;
- it does not decide which M1 quantities have defensible numerical endpoints;
- it does not make any existing unresolved T0 quantity resolved.

The next increment should define typed joint-constraint records for the actual M1 dependencies, reusing existing exact-sum, regional-allocation, geometry, capacity and energy validation wherever those contracts already exist. Only after that should founder initialization consume a selected point while preserving its range references.


## Follow-up implementation review — existing coupled validation reuse

A review of the active M1 structural implementation confirms that one important coupled constraint already exists and should be reused rather than reimplemented: StructureState::with_regional_material_allocations validates the PG regional partition against the parent PG composition. It requires the same declared regions, exact material identity/version matches, compatible quantity bases, and exact equality between each parent's quantity and the sum assigned across regions. Regional allocations are explicitly a partition of the parent inventory, not additional material ownership.

The PG carrier is separately represented by its available, engaged and recovery/recycling partitions; its total is derived from those quantities. The organism structure aggregate also checks ownership uniqueness against internal resources, acquired materials and other structures.

These are established structural accounting validators, not a complete biological joint-parameter-space implementation. The new range type does not yet bind intervals to these structures or validate every possible cross-domain combination. Other relationships—especially membrane composition constraints, scaffold composition/geometry/mechanical contribution, and ATP reserve versus actual bootstrap/maintenance demand—must use existing governing rules where available and remain unresolved where the law or evidence is not yet established.

A dedicated integration test file now exercises the material-range collection contract: duplicate IDs, mixed profile scopes, empty sets, incompatible realized-value bases and evidence validation. The tests are authored but have not yet been executed; no passing result is claimed.

## 2026-12-12 implementation update — material identity binding

The first Rust range type now binds each MaterialQuantityParameterRange to an exact MaterialDefinitionId and material version. Its inventory-validation method checks the actual MaterialInventoryEntry supplied from the existing owner for:
- exact material identity;
- exact catalog definition version;
- quantity basis compatibility; and
- membership in the configured MaterialQuantityInterval.

The owner is the existing structure/resource field from which the caller obtains the inventory entry. This avoids creating a parallel owner registry or inventory. Tests cover matching entries, wrong identity, wrong version, wrong quantity basis, out-of-range values, zero material version, profile-scope mismatch and duplicate parameter IDs.

**Remaining boundary:** the M1 provisional parameter set is not yet instantiated as a complete range registry and passed through the Founder initializer. The range's required/optional marker is retained, but a plain vector cannot detect a required parameter declaration that was omitted entirely; that requires comparison with the selected profile's declared parameter IDs. The realized Founder value is validated against the range at the call boundary but is not yet retained as a separate persistent parameter-value record in the Founder seed. Cross-parameter coupled constraints are also not yet implemented.
