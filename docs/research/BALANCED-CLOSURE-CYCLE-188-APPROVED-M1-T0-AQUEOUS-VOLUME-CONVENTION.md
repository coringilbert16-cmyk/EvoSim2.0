# BCC188 — approved M1 T0 aqueous-volume convention

Date: 2026-12-10  
Status: user-approved profile initialization convention  
Scope: first M1 environment at T0; does not constrain later environmental processes or other profiles

## Decision

The user approved the following complete starting-condition convention for the first M1 profile:

1. Suspended mineral solids are absent from the initial T0 environment. Suspended-phase support remains available in the engine for later environmental inputs.
2. Suspended organic particles are absent from the initial T0 environment. Dissolved organic resources remain permitted and are represented in the aqueous phase.
3. The founder body is treated as sub-grid at the 100 µm environmental patch resolution. Its physical volume is not subtracted from environmental patch aqueous volume. Intracellular water and structures remain organism-owned state; this is a coarse-grid environmental accounting convention, not a claim that the organism has zero physical volume.
4. No other non-aqueous environmental occupancy is initialized at T0 under this profile convention. Any later introduced non-aqueous phase must be explicitly represented and accounted for.

This decision is profile-scoped and does not remove suspended particles, mineral phases, organic particles, or organism-volume accounting from the general simulation architecture.

## Derived patch volume

BCC186 approves hex centre spacing d = 100 µm and effective depth h = 100 µm. The regular-hex patch area and geometric capacity are:

- A = (√3/2)d² = 8.660254… × 10⁻⁹ m²
- V_g = Ah = 8.660254… × 10⁻¹³ m³ = 0.8660254… nL

Under the BCC188 T0 convention, all environmental patch volume is aqueous:

- V_aq(T0) = V_g = 0.8660254… nL per patch
- V_mineral(T0) = 0 by approved initialization policy
- V_suspended-organic(T0) = 0 by approved initialization policy
- V_founder-body-in-environmental-grid(T0) = 0 at this resolution by the approved sub-grid convention
- V_other-nonaqueous(T0) = 0 by approved initialization policy

The zeros above are explicit profile initialization choices, not missing data or universal material properties. Dissolved solutes and dissolved organic resources occupy the aqueous phase and do not reduce its volume under this model abstraction. Later particles, deposits, structures, or other phases must change the phase ledger through explicit operations.

## Conditional L-aspartate finite-source conversion

BCC185 reports Lake Zurich, Switzerland dissolved free L-aspartate evidence of approximately 2 nM background and localized 12–18 nM peaks. Applying n = C × V_aq to the approved full-aqueous patch volume gives:

| Evidence concentration | Amount per patch | Approx. molecules per patch |
|---|---:|---:|
| 2 nM background | 1.73205 × 10⁻¹⁸ mol | 1.043 × 10⁶ |
| 12 nM localized peak | 1.03923 × 10⁻¹⁷ mol | 6.26 × 10⁶ |
| 18 nM localized peak | 1.55885 × 10⁻¹⁷ mol | 9.39 × 10⁶ |

These are per-patch conversion values conditional on the corresponding concentration being assigned to that patch. They are not a declaration that every patch is a hotspot, nor a total-world inventory. The global finite stock remains:

N_total = Σᵢ(Cᵢ × V_aq,ᵢ)

and cannot be calculated until world patch count and hotspot patch locations/count are selected. The 2 nM mean is not automatically a universal per-patch value, and the 12–18 nM peaks are localized observations, not a uniform bulk concentration.

## Implementation and validation boundary

This is a profile initialization/accounting decision and derived conversion, not a claim that the production environment has already been seeded or that L-aspartate transport is executable. The finite environment must still receive exact per-patch molar stocks with source evidence and owner identity. D4 source matching is not itself a transporter/acquisition capability.

D6 remains non-executable until finite pyruvate, ATP/ADP/Pi, NADPH/NADP+, glucose, succinyl-CoA, glutamate, PLP(2−), Zn²⁺ and coproduct ownership are closed; exact LysC/Asd/DapA/DapB/DapD/DapC/DapE/DapF capabilities are bound; and conservation, atomic commit and rollback are demonstrated.

## References

- BCC145 — first-profile mDAP chemotype decision.
- BCC182–BCC184 — succinylase identities and retained cofactors.
- BCC185 — Swiss Lake Zurich dissolved free L-aspartate evidence.
- BCC186 — approved 100 µm × 100 µm reference geometry.
- BCC187 — suspended-phase evidence and source-site correction.
- Levin & Angert (2015), “Small but Mighty: Cell Size and Bacteria,” doi:10.1101/cshperspect.a019216. The cited 0.4–3.0 fL values are comparison evidence for several common bacterial models, not a universal bacterial size bound or a measured M1 founder volume. BCC188's sub-grid treatment is an explicit modelling convention, not an inference that all bacteria fall in that range.


## BCC193 supersession — updated geometric and aqueous volume

BCC193 supersedes the BCC186 numerical geometry in this historical decision record. The 100 µm uniform depth remains approved, while the required area is now 10,000 µm² and centre spacing is 107.4569931823542 µm, yielding 1.0 nL geometric capacity per patch. The BCC188 T0 occupancy convention itself is unchanged: the founder is sub-grid for environmental patch accounting; no suspended mineral solids, suspended organic particles or other non-aqueous occupancy are initialized. Thus V_aq(T0) = V_g = 1.0 nL per patch. All older 0.8660254 nL and associated L-aspartate stock calculations in this document are historical and superseded.

Under the unchanged BCC192 field, 2 nM corresponds to 2.0e-18 mol per background patch; 15 nM corresponds to 1.5e-17 mol per synthetic hotspot patch. The 721-patch world totals 721 nL aqueous volume.
