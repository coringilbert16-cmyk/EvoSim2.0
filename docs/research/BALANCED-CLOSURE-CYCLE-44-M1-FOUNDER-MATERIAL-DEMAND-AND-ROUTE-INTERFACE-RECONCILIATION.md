# BCC44 — M1 founder material-demand and route-interface reconciliation

**Date:** 2026-12-05  
**Status:** Existing approved source, target and transaction boundaries reconciled into one founder-demand crosswalk. No new source, chemistry, quantity, route or capability is approved.  
**Authority:** BCC14–BCC20, BCC25, BCC30–BCC43, BCC145, BCC182; D1–D10 initial-profile contracts; AUD-089, AUD-095/AUD-096, AUD-112, AUD-117–121, AUD-126, AUD-129/AUD-131.

> **PG chemotype supersession — 2026-12-12:** The PG stem/bridge demand statements in this document predate BCC145 and are not valid for the first M1 profile. BCC145 selects mDAP at MurE; BCC182 selects the succinylase mDAP route at the identity/balance level. The older L-Lys³ plus D-Asp bridge/AslA demand is superseded (see AUD-126 and BCC182). D-Asp is not mDAP. No D-Asp bridge, L-Lys stem position, D-Lac terminal residue, mDAP amidation, O-acetylation or specific crosslink architecture is selected by BCC145. The exact remaining stem/terminal chemistry and crosslink configuration must be closed separately.


## 1. Purpose

Make the remaining founder material gaps explicit by tracing each required target back through the already-approved D4/D5/D6/D7 interfaces. This is a reconciliation of existing decisions, not a new biological design.

## 2. Shared interface rules

1. **D1** transfers the configured glucose source into R6 without conversion; it is not D4 and does not create ATP.
2. **D2** is the configured homolactic energy-yielding transformation; its required co-inputs, energy accounting and finite substrate allocation must be explicit.
3. **D4** acquires a compatible whole source into the single acquired-material inventory. It transfers all represented co-constituents; it does not split N/P/S, credit R1–R10 pools, synthesize precursors or erase residuals.
4. **D5** is conditional processing. It is used only where a selected source needs a declared conversion, and must account all constituent-balanced products, co-products, retained/unprocessed material, residuals and energy effects.
5. **D6** is target-specific functional-material synthesis. It may directly accept an acquired whole source only where the selected target rule explicitly permits it. It does not automatically credit R2 and does not assemble structures.
6. **D7** separately incorporates compatible synthesized material into structure-owned state. It cannot create matter or bypass D6.
7. All routes share finite material/constituent and ATP accounting. A material quantity has one authoritative owner and one debit. Unknown required effects remain unresolved, not zero.
8. The T0 composite is initialized directly into acquired-material inventory; it is not an environmental source and is not a D4 transaction. Its usable fractions remain unknown until composition and route compatibility are established.

## 3. Founder demand crosswalk

| Target / owner | Established demand boundary | Valid interface | What is still needed |
|---|---|---|---|
| Energy substrate / R6 | Finite glucose or configured fermentable substrate; D1 transfer and D2 homolactic baseline | D1 → R6; D2 consumes its declared inputs and credits ATP/lactate effects | Local loading, route co-inputs/capacity, complete energy effects and shared carbon allocation |
| R3 functional machinery | Nine aggregate functional obligations; aggregate amino-acid composition vector; 20 L-proteinogenic identities are a reference envelope, not a 20-source prescription | D4 whole-source acquisition; compatible direct D6 target input or explicit D5 conversion; D6 product; D7 incorporation | Select aggregate target composition and enabled internal biosynthesis; derive external subset; source-specific D4 acceptance and D6 compatibility; constituent/ATP balance |
| PG/support layer | R8 structural material plus BCC145 mDAP-at-MurE precursor requirement; remaining stem/terminal/crosslink chemistry open | D4/D5/D6 route to mDAP and other selected precursors; D7 aggregate PG assembly; existing PG carrier lifecycle | DapD–DapF succinylase route identities/balances per BCC182; finite upstream source, MurE/MurF context, exact terminal/stem chemistry, crosslink architecture and energy remain open |
| Membrane / R4–R5 | Lipid precursor and functional lipid categories; selected phospholipid configuration creates P demand | D4 compatible source; D5 only if required; D6 target-specific lipid synthesis; D7 incorporation/renewal | Approved lipid composition/precursor vector, source compatibility, co-inputs, yields and ATP effects |
| Information / R9–R10 | R9 information-material precursors and R10 heritable physical carrier are distinct; opaque information integrity is separate from material | Explicit source/processing/synthesis route into R9/R10; information copying/maintenance under existing D9 contract | R9/R10 material composition, source route, carrier renewal/copying inputs and energy balance |
| Homeostasis / ion pools | Water, ions and pH/osmotic regulation support living condition and function | Local boundary exchange and explicitly configured transport/maintenance operations | Specific ion/material demand and transport route compatibility; no invented universal concentration thresholds |

## 4. Cross-target source and constituent constraints

### Amino acids and nitrogen
- The 20 L-proteinogenic identities are a reference composition envelope for aggregate R3, not a fixed external source recipe.
- External membership is the subset not supplied by complete, explicitly enabled internal routes.
- Glutamine/glutamate remain candidate organic N-bearing sources; ammonium + GS/GOGAT remains an alternative only when explicitly configured.
- Acquired amino-acid sources carry their own N and other constituents. Do not add a second N-only debit for the same constituent.
- Direct D6 consumption is permitted only by an explicitly compatible target mapping; D4 never credits R2.

### Sulfur
- Cysteine remains the primary reduced-sulfur source direction and a distinct R3 amino-acid candidate.
- Methionine remains separate unless a complete configured route supplies it.
- Do not infer sulfate reduction, cystine reduction, cysteine-to-methionine conversion or environmental cysteine persistence.
- Sulfur demand follows the selected target composition; no universal R3 sulfur fraction is assigned.

### Phosphorus
- Orthophosphate remains the primary environmental P candidate.
- Its presence does not establish D4 uptake or usable-P output.
- P is not a universal ordinary-protein constituent; selected phospholipid, R9 and ATP demands remain distinct consumers of the shared P source.

### PG stereochemistry
- L-Ala may overlap with R3 source identities; its physical amount is shared and allocated once. L-Lys is not a selected MurE diamino-acid substitute or an approved mDAP-profile bridge demand.
- L-form availability does not satisfy γ-D-Glu, D-Ala or D-Ala-D-Ala requirements; exact D-form conversion/source routes remain profile-owned. D-Asp is not mDAP and no D-Asp bridge is selected.
- Direct compatible D-form sources or explicit conversion/ligation realizers are required. Generic D5 N/P/S processing does not provide racemization or peptide ligation.
- The earlier D-Asp bridge/AslA requirement is superseded for the first profile by BCC145/AUD-126. Amidation and other PG modifications remain unresolved and are not imported from a comparator organism.

## 5. What can be concluded now

The architecture and interfaces are sufficiently specified to define the material-demand ledger and validation obligations. The remaining gap is **not** a missing generic transaction category. It is the absence of selected target composition/source compatibility instances and their balanced route data.

The first defensible quantitative demand calculation must wait for:
1. a selected aggregate R3 functional target composition;
2. a selected aggregate PG support composition/turnover demand;
3. a selected membrane lipid target;
4. the configured internal biosynthesis capability set;
5. explicit source acceptance and route balances for the resulting external inputs.

Only then can finite T0 and environmental amounts, ATP reserve and the first-action bootstrap test be derived without arbitrary assumptions.

## 6. Next implementation order

1. Encode a versioned, profile-specific target-demand declaration for aggregate R3, PG and membrane without embedding guessed values in Rust.
2. Reconcile its material references against the run-pinned catalog and explicit source/provenance records.
3. Define only the minimum source-specific D4/D5/D6/D7 route instances required by that target.
4. Derive material/constituent and ATP demand from those route instances.
5. Validate one complete first-action path and one D8-coordinated maintenance path under the shared atomic transaction protocol.
6. Only then define a finite observation horizon and test sustained M1 operation.

## 7. Non-claims

This reconciliation does not choose the 20-source external recipe, N/P/S assimilation routes, D-form PG sources/conversions, lipid recipe, R9/R10 chemistry, material quantities, ATP costs, kinetics, founder reserve, or viability horizon. No route is executable and no M1 organism is claimed to run.



### BCC94 source accounting applicability — 2026-12-07

The approved source directions do not yet constitute exact material-definition or route instances. BCC93's heterogeneous mass-fraction accounting applies only to fully characterized physical mixtures; it does not provide elemental reaction balancing or mass↔mole conversion for chemically defined source materials. Founder target-demand selection and exact pinned source definitions/forms remain prerequisites to route-specific D5 work. See BCC94.


## 2026-12-12 PG chemotype supersession note

This reconciliation's first PG row and PG stereochemistry bullets now follow BCC145 and BCC182. Any earlier L-Lys³/D-Asp bridge/AslA language in historical crosswalks is superseded for the first M1 profile. The first profile selects mDAP at MurE; it does not yet select the full stem, terminal residue, bridge, amidation, acetylation, crosslink or wall-material quantity.
