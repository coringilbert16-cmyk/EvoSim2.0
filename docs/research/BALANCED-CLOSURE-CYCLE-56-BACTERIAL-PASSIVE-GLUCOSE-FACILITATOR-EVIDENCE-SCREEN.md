# BCC56 — Bacterial Passive Glucose-Facilitator Candidate Evidence Screen

**Date:** 2026-12-05  
**Status:** Candidate evidence identified; no organism, transporter or profile selected  
**Scope:** Test whether a real bacterial passive glucose-facilitator precedent can support the approved D1 mechanism, and identify exactly what the literature does and does not justify.

## 1. Finding

A documented bacterial precedent exists: the Glf glucose facilitator from *Zymomonas mobilis*. Primary studies describe carrier-mediated facilitated diffusion of glucose, and recombinant-expression studies show that Glf-mediated glucose transport does not require glucokinase activity. A later review/research article describes Glf as a bacterial sugar uniporter operating by facilitated diffusion without extra energy input.

This is a materially better starting point than an invented generic transporter. It is a **candidate physical-realizer archetype**, not an adopted M1 transporter or species. The literature does not establish that the current abstract M1 founder has Glf, expresses it at a particular abundance, or has the necessary substrate-selectivity and operating profile.

## 2. Evidence by source

### 2.1 Native-organism transport behavior

DiMarco and Romano (1985) studied the D-glucose transport system in *Z. mobilis*, including glucose uptake by a mutant lacking glucokinase. They report a constitutive, stereospecific, carrier-mediated facilitated-diffusion system. Intracellular glucose rapidly approached, but did not exceed, the external concentration, consistent with non-concentrative passive equilibration rather than active accumulation. Their reported apparent glucose Km range was 5–15 mM, with a Vmax range reported per protein mass under their assay conditions.

**What this supports:** a natural bacterial glucose-facilitated-diffusion precedent; a glucose gradient can drive net influx; glucose phosphorylation is not required for the transport step.

**What it does not support:** transfer of those kinetic values to another organism, a particular M1 temperature/condition, a membrane-area-normalized flux, or a transporter abundance value.

Source: https://journals.asm.org/doi/10.1128/aem.49.1.151-157.1985

### 2.2 Transport independent of glucokinase

Parker et al. (1995) characterized the *Z. mobilis* Glf gene product in recombinant *E. coli*. They report facilitated glucose transport, counterflow behavior and glucose transport in glucokinase-deficient cells. The paper reports an apparent Km range of approximately 1.1–2.9 mM in that recombinant assay context.

**What this supports:** Glf-mediated membrane transport can be represented separately from downstream glucose phosphorylation. This fits D1's whole-glucose transfer boundary; glucokinase must not be silently folded into D1.

**What it does not support:** use of the recombinant assay's apparent Km as an M1 profile constant or as a universal Glf value.

Source: https://pubmed.ncbi.nlm.nih.gov/7596282/

### 2.3 Independent facilitated-uptake characterization and selectivity caveat

Weisser et al. (1995) expressed Glf in *E. coli* mutants and observed facilitated uptake. They report glucose Km 4.1 mM and fructose Km 39 mM at 15 °C in their assay, with corresponding Vmax values normalized to dry cell mass.

This result is not identical to Parker et al.'s selectivity interpretation: Weisser et al. observed fructose uptake through Glf, while Parker et al. reported that tested sugars did not compete with glucose in their recombinant assay and inferred apparent glucose specificity. DiMarco and Romano also report D-xylose transport through the glucose system, evidenced by inhibition of xylose uptake by glucose.

**Disposition:** the evidence supports glucose-facilitated diffusion, but it does not justify describing Glf as absolutely glucose-exclusive. Substrate selectivity and competition depend on the assay/system and remain a profile-specific compatibility gate. Do not encode exclusive glucose specificity from one paper while ignoring the differing results.

Source: https://pmc.ncbi.nlm.nih.gov/articles/PMC177034/

### 2.4 Later characterization and engineering context

A 2022 Journal of Industrial Microbiology and Biotechnology article describes Glf as a bacterial major-facilitator-superfamily sugar uniporter that catalyzes facilitated diffusion without extra energy input. It discusses glucose inhibition of Glf-mediated xylose utilization and reports engineered variants with altered behavior.

**What this supports:** passive uniport is a recognized Glf mechanism, and substrate competition can materially affect transport behavior.

**What it does not support:** a naturally occurring Glf variant with the exact selectivity required by this M1 profile, nor a selected expression/abundance or operating parameter.

Source: https://academic.oup.com/jimb/article/49/2/kuab066/6371102

## 3. Fit against the approved D1 contract

| D1 requirement | Glf evidence screen | Disposition |
|---|---|---|
| Whole glucose transported without chemical conversion during D1 | Glf transports glucose; glucokinase not required for Glf-mediated transport | **Supported at mechanism level** |
| Passive inward-gradient-driven transport | Facilitated diffusion; intracellular glucose does not exceed external concentration in native-organism study | **Supported at mechanism level** |
| Direct ATP effect of D1 is zero | Facilitated diffusion itself is not ATP-driven; no glucokinase step is required for transport | **Compatible**, while keeping downstream metabolism separate |
| Glucose recognition/selectivity | Multiple studies differ on fructose/xylose interaction | **Partially supported; profile-specific selectivity unresolved** |
| Kinetic response/affinity | Multiple apparent Km values across different experimental systems and conditions | **Evidence exists, but no transferable M1 value** |
| Transporter expression/abundance | Native system described as constitutive; no M1-relevant abundance measurement | **Unresolved** |
| Membrane area/effective exchange area | Not established as an M1-normalized parameter in these sources | **Unresolved** |
| M1 operating T/pH range and environmental compatibility | Experimental conditions are source-specific; no M1 range selected | **Unresolved** |
| Source and internal free-glucose activity/concentration basis | Transport studies support gradient/equilibration concept, but not M1 phase/volume ownership | **Unresolved** |
| M1 identity/profile compatibility | *Z. mobilis* is a different organism with a different central fermentation architecture | **Not selected** |

## 4. Consequence for the M1 model

The literature closes one narrow uncertainty: passive bacterial glucose facilitation is biologically real, and Glf is a concrete reference archetype compatible with the approved whole-glucose D1 boundary.

It does **not** close the M1 implementation contract. In particular:
- Do not adopt *Z. mobilis* as the M1 organism merely because its Glf mechanism fits D1.
- Do not import any published Km/Vmax value as an M1 parameter.
- Do not assume Glf is absolutely glucose-exclusive.
- Do not assume a constitutive expression description supplies transporter abundance or membrane density.
- Do not infer membrane area, source aqueous volume, internal free-glucose volume, activity coefficients or a numerical uptake rate.
- Do not import *Z. mobilis*'s downstream Entner–Doudoroff/ethanologenic metabolism into the approved homolactic D2 definition.

For a coarse-grained model, the eventual profile may represent the facilitator by a source-backed effective passive transport law and aggregate expression/area/selectivity traits. It need not represent individual protein molecules. That abstraction still requires explicit provenance, units and a pinned profile context.

## 5. Updated D1 status

- Passive facilitated glucose transport as a biological mechanism: **evidence-backed**.
- Glf as a bacterial candidate archetype: **evidence-backed candidate only**.
- M1 transporter/species selection: **not selected**.
- D1 physical evidence fields populated: **not yet**.
- M1-specific transport law and parameterization: **unresolved**.
- Read-only D1 evaluator: **not implemented**.
- D1 transaction execution: **not enabled**.
- M1 checklist/viability: **unchanged; not demonstrated**.

## 6. Next work

1. Reconcile whether the project intends M1 to remain a deliberately abstract organism profile or to pin a reference organism for physical transport calibration; do not silently mix the two.
2. If abstract, define a profile-level passive-facilitator archetype whose evidence is sourced but whose numerical parameters remain unresolved until M1 conditions and geometry are fixed.
3. If a reference organism is eventually selected, compare its complete D1–D10/essential-function compatibility rather than selecting it solely for Glf.
4. Resolve substrate selectivity/competition semantics, internal free-glucose state, phase accessibility, membrane area and profile operating range.
5. Only then add the smallest evidence types and read-only evaluator specified by BCC55.

No new mechanism, organism, transporter identity, numeric parameter, environmental concentration or M1 viability claim is approved by this evidence screen.


## BCC57 supersession note — 2026-12-05

The profile-identity question listed in §6 is resolved by the Master Charter reconciliation in [BCC57](BALANCED-CLOSURE-CYCLE-57-M1-REFERENCE-PROFILE-AND-D1-REALIZER-ABSTRACTION.md): M1 is a genome-configured reference profile, not a named species. Glf remains a mechanistic/calibration precedent only; it is not an M1 species or fixed protein selection. The remaining BCC56 evidence limitations and all BCC55 physical-feasibility gates remain open.
