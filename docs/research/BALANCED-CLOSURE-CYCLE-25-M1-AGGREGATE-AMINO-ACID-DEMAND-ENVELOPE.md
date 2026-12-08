# Balanced Closure Cycle 25 — M1 Aggregate Amino-Acid Demand Envelope

**Record:** BCC25-M1-AA-DEMAND-ENVELOPE-01  
**Date:** 2026-12-04  
**Status:** Symbolic demand and allocation contract reconciled; no numeric recipe, exact machinery composition, source species/quantities, stereochemical route, ATP coefficient or M1 viability claim is approved.  
**Authority:** AUD-089, AUD-105–130; BCC6-M1-DEMAND-CONTINUITY-01; BCC6-M1-MACHINERY-CONTRACT-01; BCC2-M1-SOURCE-01; BCC7-M1-CROSS-SYSTEM-VERTICAL-SLICE-01; Transformation Matrix Register.

## 1. Purpose and modeling level

This cycle converts the existing minimum functional-machinery and approved PG chemotype requirements into one explicit, symbolic amino-acid demand envelope. It answers **what must be counted and kept separate**, without inventing a proteome, selecting a strain, hardcoding all 20 amino acids as environmental requirements, or simulating individual proteins and peptide chains.

The demand envelope is a configuration/accounting contract. Numeric composition and quantity parameters remain unresolved until the selected aggregate machinery target and its evidence-backed composition are supplied.

## 2. Two demand families; one shared finite constituent economy

Amino-acid demand is split into two consumers:

1. **R3 machinery demand:** proteinogenic L-amino-acid composition required to renew the selected aggregate essential machinery.
2. **PG precursor demand:** the separately typed L/D amino-acid and dipeptide forms required by the approved PG chemotype.

They are not interchangeable ledgers. They draw from the same finite elemental/material economy, and compatible L-amino-acid pools may serve both only through explicit debits from one authoritative owner. PG-specific D forms are not credited by the presence of corresponding L forms.

## 3. Symbolic R3 demand envelope

Let:
- (c\in C_{R3}\) index the selected minimum aggregate machinery classes (not individual proteins);
- (q_c\) be the declared amount of class (c\) to renew over the selected maintenance event/horizon;
- (f_{c,i}\) be the configured aggregate composition fraction of proteinogenic L-amino-acid (i\) in class (c\), with a documented basis and provenance;
- (i\in AA_L\) index the 20 canonical proteinogenic L-amino-acid identities.

Then the aggregate R3 requirement is:

\[
D^{R3}_i=\sum_{c\in C_{R3}}q_c f_{c,i}
\]

This is an accounting identity, not a selected numerical model. The (q_c\) and (f_{c,i}\) values are unresolved until the configured machinery target, functional capacity/renewal unit and composition basis are justified. A class may be represented by an aggregate composition vector; individual protein sequences are not required.

**Composition invariants:**
- Each configured class composition must use one declared basis (e.g. molar residue fraction or residue-count fraction); do not mix bases.
- Fractions must be finite, nonnegative and normalized to the declared total within the approved numerical tolerance.
- A missing fraction is unresolved, not zero. An explicitly zero fraction requires evidence/provenance.
- A whole-machinery aggregate may be used only if its composition basis and scope are explicit; class-level vectors are preferable when separate renewal targets have different compositions.
- R3 demand is for L-amino-acid residues incorporated into proteins. It does not directly supply D-amino-acid PG precursors.

## 4. Symbolic PG precursor demand envelope

Let (q_{PG}\) be the amount of the configured PG maintenance/renewal target. Let ν denote the approved chemotype-specific precursor requirements per unit of that target. The exact target basis, repeat/bridge occupancy and coefficients remain unresolved unless separately approved.

The required PG precursor identities remain:

| Typed precursor | PG role | Demand representation | Current status |
|---|---|---|---|
| L-Ala | Stem residue | (D^{PG}_{L-Ala}=q_{PG}\nu_{L-Ala}\) | Identity required; coefficient/target basis unresolved |
| γ-D-Glu (or separately approved compatible alternative) | Stem position 2 | (D^{PG}_{D-Glu}=q_{PG}\nu_{D-Glu}\) | D-form required; selected route/form and coefficient unresolved |
| L-Lys | Stem position 3 / bridge substrate | (D^{PG}_{L-Lys}=q_{PG}\nu_{L-Lys}\) | Identity required; coefficient/target basis unresolved |
| D-Ala-D-Ala | Stem terminus | (D^{PG}_{D-Ala-D-Ala}=q_{PG}\nu_{D-Ala-D-Ala}\) | Distinct dipeptide precursor operation; coefficient/target basis unresolved |
| D-Asp | Bridge on L-Lys³ | (D^{PG}_{D-Asp}=q_{PG}\nu_{D-Asp}\) | L-Asp-derived candidate route; bridge occupancy/coefficient and ATP-dependent AslA ligation remain open |

The coefficient set ν is not inferred from a cartoon repeat unit or assumed bridge occupancy. The model must define what one unit of (q_{PG}) means before assigning numeric coefficients.

**Stereochemical constraints:**
- L-Ala does not equal D-Ala.
- L-Glu does not equal γ-D-Glu.
- L-Asp does not equal D-Asp.
- D-Ala-D-Ala is a distinct typed precursor, not two free D-Ala units after the ligation step.
- D-Asp bridge installation is a distinct ATP-dependent ligation operation; racemization and ligation are separate effects.
- No direct environmental D-form source is assumed.

## 5. Shared-pool allocation and source deficit

For every typed amino-acid identity/form (i), define:
- (I_i): finite initial organism-owned inventory actually compatible with the consuming operation;
- (B_i): output from complete, enabled internal synthesis routes over the same accounting horizon;
- (S_i): finite environmental source acquired through a compatible D4 route (whole-source transfer);
- (D_i): total demand from all compatible consumers over that horizon.

The shared balance is:

\[
I_i+B_i+S_i-D_i=R_i
\]

where (R_i\) is the explicitly owned remaining pool or residual for that typed identity/form. This equation is evaluated per typed form; it does not allow L-form inventory to satisfy D-form demand.

For the common L forms, demand includes both R3 and PG consumers where applicable:
\[
D_{L-Ala}=D^{R3}_{L-Ala}+D^{PG}_{L-Ala}+D^{other}_{L-Ala}
\]
\[
D_{L-Lys}=D^{R3}_{L-Lys}+D^{PG}_{L-Lys}+D^{other}_{L-Lys}
\]
Other L forms may be shared only where a selected route actually consumes them. D-Ala-D-Ala and D-Asp remain distinct typed states.

The minimum source deficit for a configured horizon is:
\[
S^{min}_i=\max(0,D_i-I_i-B_i)
\]
This is a planning identity only. It does not establish that a matching environmental species exists, is accessible, can be transported, or is energetically feasible. (S^{min}_i\) can be satisfied only by a defined source identity plus complete D4 compatibility and, where needed, D5 conversion. A direct D6 consumer may accept an intact source only when that compatibility is explicitly declared.

**T0 composite rule:** the heterogeneous founder stock contributes to (I_i\) or (B_i\) only for the fraction that a complete, enabled route can actually release/convert into the typed identity (i\). Unprocessed or incompatible fractions remain accounted and cannot be counted as available amino acid.

## 6. Route disposition by demand class

| Demand class | Candidate supply modes | What is established | What remains open |
|---|---|---|---|
| R3 L-amino-acid residues | Finite defined abiotic amino-acid set; complete internal biosynthesis; hybrid per identity | Demand must derive from selected aggregate machinery, not universal 20-AA medium | Machinery class set/renewal units/composition vectors; source membership; uptake/transport energy; complete internal routes |
| PG L-Ala / L-Lys / L-Asp | Direct compatible L-source, internal route, or compatible T0 stock | L identities and PG roles identified; L-Ala/L-Lys may also serve R3 | Shared-pool quantities, source compatibility, and route costs |
| PG γ-D-Glu | Validated direct D-form source or explicit stereochemical conversion from a compatible L precursor | D-form obligation distinguished from proteinogenic L-Glu | Selected D-Glu vs separately supported alternative, realizer, cofactor/energy and coefficient |
| PG D-Ala-D-Ala | Explicit D-Ala generation plus distinct Ddl-like dipeptide formation, or a validated direct source | Distinct operation and ATP dependency recognized | Selected route, ATP/cofactor coefficient, source and target compatibility |
| PG D-Asp bridge | L-Asp source → D-Asp realization → ATP-dependent AslA-like bridge ligation | Candidate sequence identified; bridge chemistry approved | Realizer, ligation inputs/effect, ATP coefficient, bridge occupancy and target basis |

## 7. Minimum machinery demand boundary

The existing FM-01–FM-13 contract supplies the functional class boundary. For amino-acid demand purposes, only the selected classes that actually consume proteinogenic amino acids need contribute to (C_{R3}\). This includes the minimum selected expression/translation, metabolic, acquisition/processing, PG precursor/assembly, membrane renewal and maintenance realizers that are represented as proteinaceous aggregate machinery.

Do not assume every listed functional class must be independently instantiated as a separate protein or that every class has a unique composition vector. Classes may share an aggregate realizer where their behaviors and ownership permit it. Conversely, do not count a capability as free: its chosen realizer's composition and renewal requirement must be included once.

The founder's T0 machinery can be fully seeded. The R3 demand envelope applies to a declared post-T0 renewal target/horizon, not to an invented prehistory or an assumed full-cell proteome. At least one essential machinery class must have a finite, feasible renewal demonstration before M1 continuity is established.

## 8. Closure blockers and balanced next work

This cycle closes the **demand-accounting method**, not the numerical demand or source routes. The next work must proceed together:

1. Bound the minimum post-T0 renewal target from the FM-01–FM-13 functional contract and the selected first D8 maintenance graph. Do not enumerate molecular proteins.
2. Establish the target's aggregate amino-acid composition basis and provenance, or preserve it as a versioned unresolved parameter if evidence does not support a value.
3. Define the PG target unit and bridge/chemotype occupancy basis before assigning PG coefficients.
4. Reconcile shared L-Ala/L-Lys/L-Asp/L-Glu pools against R3 and PG demand without double spending.
5. Advance D-Ala, γ-D-Glu and D-Asp routes as distinct stereochemical operations with their own material/cofactor/energy effects.
6. Reconcile finite amino-acid source candidates with D4 whole-source ownership and direct D6 compatibility; D5 remains conditional.
7. Carry the same demand horizon into ATP, UTP, NADPH, acetyl-CoA, PEP, phosphate and sulfur budgets.

**No new source species, amino-acid membership, quantitative composition, precursor coefficient, biochemical realizer, reaction equation or energy coefficient is selected by this cycle.** No biological route, runtime implementation, executed test, D8 maintenance cycle or M1 viability is claimed complete.


## 9. BCC130/BCC131 follow-through — approved source policy and executable deficit arithmetic

BCC130 selects the first-profile direction: L-glutamine/L-glutamate via ATP-coupled GlnPQ-like uptake; orthophosphate via ATP-dependent, speciation-aware uptake; cysteine excluded as a default pending a supported source form and redox/persistence route; additional amino-acid source membership derived from actual demand rather than a universal list.

BCC131 adds the exact-form deficit calculation: aggregate compatible demand minus compatible T0 stock and enabled internal-route output, floored at zero. The exact material ID/version is retained, so L- and D-forms cannot satisfy one another. This function is not yet wired to the complete M1 R3+PG demand declaration; it does not establish environmental availability or uptake feasibility. See [BCC130](BALANCED-CLOSURE-CYCLE-130-APPROVED-M1-D4-SOURCE-STRATEGY.md) and [BCC131](BALANCED-CLOSURE-CYCLE-131-DEMAND-DERIVED-SOURCE-DEFICITS.md).


## 10. BCC132 implementation — aggregate exact-form demand across consumers

The profile target-demand declaration now pairs each exact constituent material reference with its same-domain/same-subject required amount, then sums matching material ID/version demand across R3, PG and membrane domains. This gives the shared-pool demand needed before BCC131 source-deficit calculation. Regression combines R3 L-alanine and PG L-alanine demand while keeping PG D-alanine separate. No composition or quantity values are inferred; the calculation uses only approved/derived parameter values. See [BCC132](BALANCED-CLOSURE-CYCLE-132-CROSS-DOMAIN-CONSTITUENT-DEMAND-AGGREGATION.md).


## 11. BCC135 D5 route follow-through — D-glutamate

A public runtime vertical slice now demonstrates acquired L-glutamate → D-glutamate processing through a profile-scoped MurI-like realizer, preserving C/H/N/O constituents and atomically moving the exact material quantity from acquired stock to product inventory. This provides the stereochemical D-Glu precursor route required by the approved PG chemotype at the mechanism level. It does not choose M1 source speciation, quantity, realizer capacity or the downstream ATP-dependent MurD ligation step. See [BCC135](BALANCED-CLOSURE-CYCLE-135-D5-MURI-GLUTAMATE-RACEMIZATION.md).


## 12. BCC136 D5 route follow-through — D-aspartate PG bridge precursor

A public runtime vertical slice now converts acquired L-aspartate to D-aspartate through a profile-scoped RacD-like capability with exact C/H/N/O conservation and atomic inventory movement. This supplies the D-form precursor required by the selected PG bridge at the D5 processing layer. Downstream ATP-dependent AslA ligation of D-Asp to the L-Lys residue in UDP-MurNAc precursor remains D6 work; its ATP/ADP/phosphate accounting is not yet implemented. See [BCC136](BALANCED-CLOSURE-CYCLE-136-D5-RACD-ASPARTATE-RACEMIZATION.md).
