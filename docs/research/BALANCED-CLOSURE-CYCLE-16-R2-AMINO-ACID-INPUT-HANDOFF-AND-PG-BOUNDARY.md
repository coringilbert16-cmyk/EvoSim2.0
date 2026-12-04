# Balanced Closure Cycle 16 — R2 Amino-Acid Input Handoff and PG Boundary

**Date:** 2026-12-04  
**Status:** Target-specific interface reconciliation. Reuses existing D4, D5, D6 and D7 contracts; no new transaction category, source species, chemical pathway, quantity or coefficient is approved. M1 viability remains unproven.

## Purpose

Resolve the missing handoff between the approved finite abiotic amino-acid source direction and functional protein synthesis, while keeping PG-specific precursor requirements distinct. Preserve the governing rule: simulate the minimum aggregate material, constituent, energy and functional state needed for biological behavior, not every molecule or enzyme.

## 1. Selected amino-acid handoff architecture

**Use the existing target-specific D6 synthesis interface; do not create a general amino-acid D5 family solely to relabel intact amino acids.**

For a configured D6 R3 protein-synthesis instance:

1. A compatible environmental amino-acid source is acquired by D4 as a complete source material, with every represented co-constituent, identity and provenance retained in the single authoritative acquired-material inventory.
2. Where the acquired amino-acid material is already chemically compatible with the target synthesis rule, the D6 instance may explicitly accept that acquired material as a direct target input. This is a source-specific D6 input mapping, not a D4-to-R2 credit or a generic shortcut.
3. D5 is used only if a selected source actually requires a declared conversion/interconversion before the target can consume it. D5-N is not a universal amino-acid processing step and must not be used to erase carbon-skeleton, co-constituent or stereochemical distinctions.
4. D6 declares all acquired amino-acid inputs, any R2 pool inputs, additional carbon/constituent/cofactor inputs, machinery and conditions, target R3 composition, coproducts/residuals and route-specific ATP/energy effects on one common composition basis.
5. D6 debits each input exactly once and credits accounted R3 functional material plus all coproducts/residuals. D6 does not fold, localize or assemble the protein machinery.
6. D7 separately consumes compatible R3 material and transfers it into structure-owned machinery composition in an atomic commit.

This is permitted by the existing D6 target-specific interface, which allows declared precursor pools and additional material constituents, and by the existing D5-conditional rule: a bypass is valid only when the consuming transaction explicitly accepts the acquired source. The direct acceptance must be present in the configured D6 target rule; it is not implied by source presence.

## 2. R2 and direct-source distinction

- R2 remains the internal functional pool of amino-acid building blocks.
- D4 never credits R2. It transfers whole source material to acquired-material inventory.
- A D6 target rule may consume compatible acquired amino-acid source material directly, or consume R2 material already made available by a separately valid process.
- Do not count the same amino-acid material both in acquired inventory and R2.
- Do not require D5 processing when the target can validly consume the intact source material.
- Do not assume all environmental amino acids are compatible with every target. Target-specific identity, composition, stereochemical compatibility, amount and conditions must be declared.
- Internal amino-acid biosynthesis remains an evolvable alternative where a complete material- and energy-balanced route is supported.

## 3. Minimum source-set derivation rule

Retain the approved finite abiotic source-set direction. Derive its membership from the union of:

1. the aggregate amino-acid composition required by the selected minimum essential R3 machinery target(s); and
2. the separate PG reference-chemotype precursor demand.

Do not assume all 20 proteinogenic amino acids are externally required. Do not infer exact membership from generic capability labels alone. The R3 target composition must first be bounded at the approved aggregate level; it need not enumerate every protein or sequence.

The PG reference demand remains separately typed:
- L-Ala;
- γ-D-Glu;
- L-Lys;
- D-Ala-D-Ala;
- L-Asp-derived D-Asp bridge precursor.

D-Ala, D-Glu and D-Asp conversions or direct-source requirements need explicit functional realizers. AslA bridge ligation is ATP-dependent. These PG-specific requirements must not be conflated with the amino-acid composition of ordinary R3 protein material. Shared constituents and overlapping source materials are debited once.

## 4. PG boundary — not closed by the R3 handoff

The D6 direct acquired-amino-acid input mapping closes only the conceptual handoff for functional protein synthesis. It does **not** establish:
- a PG precursor-production route;
- D-Ala-D-Ala formation or supply;
- γ-D-Glu or D-Asp formation or supply;
- L-Asp-to-D-Asp conversion;
- AslA ligation inputs, ATP debit or product accounting;
- PG carrier engagement/recovery;
- PG assembly, repair or turnover.

Keep these as aggregate PG-specific precursor and assembly requirements under the existing PG contract. Do not invent a new D5-N route or presume that a protein-synthesis input is automatically a PG precursor input.

## 5. Shared accounting and acceptance requirements

A configured direct-source D6 rule is acceptable only if it declares:

- complete identity and composition summary for every acquired amino-acid source and any co-input;
- explicit source inventory debit and provenance/ownership transition;
- target R3 aggregate composition and compatibility requirements;
- all material constituents retained in R3, coproducts, residuals or declared releases;
- ATP/energy and any redox effects, without assumed zero-cost behavior;
- target machinery/condition/capacity prerequisites;
- failure behavior and atomic commit semantics;
- no double allocation between R3 synthesis, PG precursor production, membrane renewal, information-material renewal or other consumers.

Required validation cases (specified, not executed):
1. D4 transfers whole amino-acid source material; it does not create R2.
2. D6 rejects a source not explicitly accepted by its configured target rule.
3. Compatible direct-source D6 execution debits acquired material once and accounts all represented constituents.
4. D5 is not invoked when no conversion is required; when conversion is required, D5 must have an explicit source-specific balanced rule.
5. D6 does not assemble machinery; D7 performs the separate ownership transition.
6. The same source material cannot be spent in D6 and a PG operation.
7. D-Ala, γ-D-Glu and D-Asp are not silently treated as their L forms.
8. Missing ATP, co-input, capability, capacity or condition rejects the transaction without partial state effect.

## 6. Balanced closure across the nine M1 workstreams

- **Environment/world:** amino-acid sources remain finite abiotic environmental candidates; no new pool or amount is instantiated by this interface pass.
- **Material/constituent economy:** whole-source acquisition, common composition basis and single debit are preserved; R2 is not duplicated.
- **Energy:** D6 ATP/energy effects remain target-specific and unresolved; PG AslA ATP demand remains separate.
- **Structures/interfaces:** D6 R3 output remains free functional material until D7 incorporation; PG material is a distinct target.
- **Information/genetics:** no R9/R10 supply or copying closure is inferred from amino-acid availability.
- **Transformations/processes:** the existing D6 additional-input interface is reused; D5 remains conditional and N/P/S-specific in the approved initial configuration.
- **Evolution/lifecycle:** source acceptance and internal biosynthesis can vary heritably under the same conservation constraints; no founder-only post-T0 exception.
- **Spatial representation:** D4 acquisition remains local to accessible source pools; no global availability is assumed.
- **Executable architecture/validation:** acceptance cases are specified only; implementation and test execution remain open.

## Closure result

**Closed at interface level:** a compatible acquired amino-acid source may be accepted directly by an explicitly configured D6 R3 synthesis target; D5 is not mandatory when no processing is required. The source remains in acquired-material inventory until D6 consumes it. R2 is not credited automatically. D7 remains separate.

**Still open:** minimum essential R3 target composition; exact finite amino-acid membership and amounts; source-specific D4 transport/acceptance; direct D6 compatibility records; D6 composition/co-input/coproduct/ATP balance; any required D5 conversion route; PG-specific precursor realizers and AslA accounting; common finite ledger; implementation and executed tests.

**Non-claims:** This pass does not instantiate environmental source pools, approve amino-acid species or quantities, close PG precursor chemistry, establish material sufficiency, demonstrate a maintenance cycle, or prove implementation, tests or M1 viability.
