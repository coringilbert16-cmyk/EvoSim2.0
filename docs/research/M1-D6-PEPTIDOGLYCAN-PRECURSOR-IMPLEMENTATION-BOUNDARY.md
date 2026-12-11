# M1 D6 — peptidoglycan precursor implementation boundary

Status: evidence-backed pathway specification; executable D6 chemistry remains blocked pending profile-owned material and machinery definitions.

## Scope

D6 must turn available metabolic building blocks into chemically defined structural precursors. For the first prokaryotic configuration, peptidoglycan is a candidate structural target, not a universal requirement for every organism. The pathway must be profile-scoped and must permit alternative stem compositions and envelope architectures.

This specification does not authorize a reaction merely because its enzyme name or product appears here. Each executable reaction still requires versioned material identities, explicit input/output ports, required capabilities, profile-pinned kinetic/response evidence, constituent balances, cofactor and energy accounting, and a runtime commit test.

## Cytoplasmic precursor sequence

The reviewed pathway sources support the following broad sequence:

1. UDP-GlcNAc is formed from fructose-6-phosphate, L-glutamine and UTP through GlmS, GlmM and GlmU.
2. MurA transfers an enolpyruvyl group from phosphoenolpyruvate (PEP) to UDP-GlcNAc, releasing inorganic phosphate and forming UDP-GlcNAc-enolpyruvate.
3. MurB reduces that intermediate to UDP-MurNAc, using NADPH and a proton.
4. MurC adds L-alanine to UDP-MurNAc.
5. MurD adds D-glutamate. The existing D5 L-glutamate-to-D-glutamate conversion is relevant to this step, but is only one substrate-producing subpathway.
6. MurE adds a diamino acid. Common configurations use meso-diaminopimelate (mDAP) or L-lysine; this is a profile-specific choice, not a universal fixed substrate.
7. MurF adds D-Ala-D-Ala, yielding UDP-MurNAc-pentapeptide (Park's nucleotide).

The MurC–MurF ligases consume ATP and require a divalent cation such as Mg2+ or Mn2+. Their ATP and phosphate/ADP products must be represented explicitly in reaction accounting; no generic per-step ATP coefficient is assigned by this document.

## Membrane-linked precursor and assembly boundary

- MraY transfers the phospho-MurNAc-pentapeptide moiety to undecaprenyl phosphate (C55-P), producing lipid I.
- MurG transfers GlcNAc from UDP-GlcNAc to lipid I, producing lipid II.
- Lipid II is translocated across the cytoplasmic membrane (MurJ is a well-established flippase in many bacteria, but the envelope machinery is not identical across all lineages).
- Glycan polymerization and peptide cross-linking then incorporate the precursor into peptidoglycan. The undecaprenyl carrier is recycled and must not be treated as consumed structural mass.

D7 may only receive a complete lipid-II-like precursor when the profile has declared the relevant membrane topology, carrier inventory, transfer reactions, flippase, and assembly machinery. D8 additionally needs explicit hydrolase/remodelling and repair reactions; it cannot be represented as a generic integrity increment.

## Explicit exclusions and unresolved requirements

- D-glutamate is one stem amino-acid input; it is not a complete stem peptide or a complete peptidoglycan precursor.
- D-aspartate is not mDAP. The existing D5 aspartate racemization fixture is independent and must not satisfy the MurE mDAP/lysine requirement.
- No finite mDAP biosynthesis/acquisition route or executable mDAP reaction chain is currently claimed. BCC182 registers the exact DapD–DapF succinylase-pathway participants and balance regressions; BCC183 selects DapC's retained PLP(2-) cofactor identity; BCC184 selects Zn2+ as DapE's first-profile catalytic metal identity. These are identity/profile-contract increments only. L-lysine remains a supported alternative profile branch. D-alanine supply, D-Ala-D-Ala ligase route, UDP-GlcNAc synthesis flux, UDP-MurNAc route, undecaprenyl carrier cycle, and lipid-II translocation/assembly chain remain non-executable.
- Peptidoglycan stem composition varies among bacterial groups. Gram-positive and Gram-negative configurations differ, and some organisms have additional cross-bridge residues or modified stems.
- No stoichiometric coefficient, kinetic constant, transporter specificity, ATP cost, or growth/maintenance rate is inferred from pathway diagrams.

## Implementation order and acceptance criteria

1. Add exact, versioned chemical identities and elemental formulae for the chosen profile's substrates, intermediates, products and coproducts. Verify formulae independently before using them in constituent balances.
2. Implement the GlmS/GlmM/GlmU supply route or declare the relevant UDP-GlcNAc as a finite seeded stock with explicit provenance. Do not silently conjure it.
3. Implement MurA and MurB as separate reactions, including PEP, phosphate, NADPH/NADP+ and proton accounting.
4. Implement MurC–MurF one at a time with profile-selected diamino acid, D-alanine supply, D-Ala-D-Ala synthesis, ATP→ADP+Pi and divalent-cation dependencies.
5. Commit the resulting UDP-MurNAc-pentapeptide to a real, explicitly owned cytosolic inventory.
6. Add MraY, MurG, carrier recycling and translocation before claiming a membrane-delivered D7 substrate.
7. Only then connect polymerization/cross-linking to an identified structure composition and implement D8 turnover/repair against that same structure.
8. Test finite-source debit, all intermediate credits/debits, constituent conservation, ATP/cofactor balances, carrier recycling, missing-substrate failure, stale snapshot rejection and atomic rollback.

A D6-to-D7 pathway is accepted only when a single run can execute the declared sequence from finite or explicitly seeded inputs through a complete precursor to structure incorporation without bypassing any required intermediate.

## References

- Barreteau et al., “Cytoplasmic steps of peptidoglycan biosynthesis,” FEMS Microbiology Reviews (2008), https://academic.oup.com/femsre/article/32/2/168/2683919
- “Peptidoglycan: Structure, Synthesis, and Regulation,” EcoSal Plus (2020), https://journals.asm.org/doi/full/10.1128/ecosalplus.esp-0010-2020
- “The biosynthesis of the peptidoglycan lipid-linked intermediates,” FEMS Microbiology Reviews (2008), https://academic.oup.com/femsre/article/32/2/208/2683939
- “Peptidoglycan biosynthesis is driven by lipid transfer along enzyme-substrate affinity gradients,” Nature Communications (2022), https://www.nature.com/articles/s41467-022-29836-x


## BCC142 — source-backed chemical identity register

See [M1-PG-CHEMICAL-IDENTITY-REGISTER.md](M1-PG-CHEMICAL-IDENTITY-REGISTER.md) for source-backed candidate identities and parent formula checks. These are not yet execution-ready material definitions: the profile must pin the ionic/protonation convention, exact stereochemical form, chemotype branch and production source provenance before they enter a runtime catalog. No reaction coefficients are inferred from parent formulas alone.

## BCC143 — Glm reaction identity and balance closure

The source-backed [PG chemical identity register](M1-PG-CHEMICAL-IDENTITY-REGISTER.md) now records exact Rhea/CHEBI participant identities, elemental formulae and formal charges for GlmS, GlmM, GlmU acetyltransferase and GlmU uridyltransferase. All four net reactions pass formula and formal-charge balance checks under the cited participant convention. This removes the earlier ambiguity from mixing PubChem parent formulae with physiological ionic species for these four steps.

This does not make the route executable. Exact production material IDs/versions and profile pH mapping are still absent; F6P, glutamine, acetyl-CoA and UTP finite supply paths are not closed; coproduct inventories/sinks and kinetic/capacity evidence are absent. GlmM requires a phosphorylated active state. The fully formed M1 founder may seed this state at T0 with explicit provenance; no unsupported pre-T0 activation reaction is needed. The implementation must preserve catalytic regeneration through turnover and connect damage/loss to D8 replacement. No Glm code or production catalog is claimed.

## BCC144 — production Glm chemical species definitions

The core now defines the 12 exact Glm reaction participants in `crates/evosim-core/src/pg_chemistry.rs` as production material definitions, with ChEBI identity, formula, formal charge and elemental stoichiometry. It also provides explicit extension of an existing material catalog under a caller-supplied new version; duplicate identities are rejected. This prevents the production route from relying on the synthetic material catalog in D1 integration tests.

This is not yet a selected run configuration or an executable Glm pathway. Profile-specific pH/speciation, finite F6P/glutamine/acetyl-CoA/UTP sources, coproduct destinations, GlmM/GlmU machinery state, profile-scoped reaction definitions and kinetics remain open. Tests have been authored but must pass exact-commit CI before being treated as verified.

**BCC144 verification:** implementation commit `0e0129cd9b4f68a0cec663061af57657eab10940` passed exact-commit CI run `48075553361` (workflow #2953), including the Rust engine and GUI typecheck/build jobs. This confirms the species catalog and its regression tests pass the configured software checks; it does not demonstrate biological flux or M1 viability.
\n\n## BCC145 — approved first-profile chemotype (2026-12-08)\n\nThe first M1 prokaryotic profile now selects **meso-2,6-diaminopimelate (mDAP)** as its MurE diamino-acid substrate. This is a user-approved profile configuration, not a universal engine constraint. L-lysine and other evidenced stem configurations remain valid future profile alternatives. No particular named bacterial species or complete envelope architecture is implied.\n\nThe exact substrate is meso-DAP, not D-aspartate. Candidate identity records are PubChem CID 1549101 (parent) and CID 5460329 (dianionic form). The profile must still pin the exact ionic/speciation convention, material ID/version, formula, source provenance and compatible MurE reaction participants before runtime catalog insertion. A finite environmental acquisition or biosynthetic supply route is required.\n\nSee [BCC145 — approved mDAP profile decision](BALANCED-CLOSURE-CYCLE-145-APPROVED-MDAP-PROKARYOTIC-PROFILE-DECISION.md). The next implementation gate is the profile-owned mDAP identity and supply dependency manifest. MurE remains blocked until its complete UDP-MurNAc-tripeptide context, ATP→ADP+Pi balance, divalent-cation dependency and exact reaction products are closed.\n

## BCC182 — mDAP succinylase identity increment

For the first profile, BCC145 selects mDAP at the MurE position and the repository's selected biosynthetic branch is the succinylase route. BCC182 adds exact version-1 ChEBI identities for succinyl-CoA, the DapD keto intermediate, 2-oxoglutarate, N-succinyl-LL-DAP, LL-DAP and succinate. Existing THDPA, CoA, water, L-glutamate and mDAP identities are reused. Formula and formal-charge tests cover DapD (RHEA:17325), DapC (RHEA:11960, reverse route direction), DapE (RHEA:22608) and DapF (RHEA:15393).

This does not establish finite precursor sources, PLP quantity/renewal, DapE Zn2+ occupancy/pool, enzyme machinery, kinetics, profile source bindings, or runtime reaction transactions. The complete D6 pathway remains non-executable.

 
## BCC185 — finite L-aspartate source evidence

Lake Zurich freshwater measurements support approximately 2 nM average dissolved free aspartate and localized 12–18 nM peaks. This is an evidence-backed candidate range, not an adopted M1 source value. The exact molar inventory requires the production patch aqueous volume and explicit hotspot distribution. D4 source matching does not itself implement a transporter or acquisition capability. See BCC185.


## Implementation update — profile-pinned DapD–DapF definitions (2026-12-11)

PR #107 adds profile-scoped typed transformation definitions for DapD, DapC, DapE and DapF, plus exact handoffs from S-THDPA through the DapD keto intermediate, N-succinyl-LL-DAP and LL-DAP to meso-DAP. DapC PLP(2-) and DapE Zn2+ are represented as retained catalytic inputs, not net-consumed substrates. The definitions use the shared Transformation Engine contracts and do not introduce a parallel chemistry executor.

The DapC biosynthetic direction is keto-succinyl intermediate + L-glutamate → N-succinyl-LL-DAP + 2-oxoglutarate (Rhea 11962). The earlier BCC182 balance regression had written the reverse orientation; PR #107 corrects its formula/charge test and pins the biosynthetic direction in the pathway definition.

**Verification:** PR #107 exact-head CI run [48818797362](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48818797362) passed Rust engine checks and GUI typecheck/build on commit `4cc1c72fad5ef4392f3ee071fc883fff695e8e78`.

**Follow-on implementation:** PR #107 now defines the complete eight-step mDAP precursor chain LysC→Asd→DapA→DapB→DapD→DapC→DapE→DapF, with nine profile-pinned material handoffs. LysC carries the ATP-per-extent contract and retained Mg2+; Asd and DapB consume NADPH; DapC and DapE carry retained PLP(2-) and Zn2+ respectively. The selected DapA HTPA product and DapB reductive direction follow BCC179 (RHEA:34171 and the reverse biological direction of RHEA:35331). PR #107 also adds a profile-pinnable four-step glucose→glucose-6-phosphate→oxidative-PPP NADPH route (glucokinase, ZWF, PGL, GND), with three intermediate handoffs, an explicit glucokinase ATP debit, and NADPH output from ZWF/GND. This closes reaction-definition structure only; it does not establish finite glucose/NADP(H) pools, carbon allocation, enzyme capability or execution.\n\n**Boundary:** The eight-step mDAP precursor route is now structurally defined, not yet runtime-executable. Finite source ownership/amounts for L-aspartate, pyruvate, succinyl-CoA and glutamate; ATP startup and NADPH regeneration budgets; cofactor pools/renewal; enzyme capability state; calibrated kinetics; and transformation proposal/commit evaluators remain open. The broader D6 UDP-MurNAc-pentapeptide and membrane-linked precursor chain (MurA–MurF, carrier cycle, lipid I/II and translocation) is also incomplete. D7 PG assembly and D8 repair orchestration remain open. M1 remains **NOT DEMONSTRATED**.
