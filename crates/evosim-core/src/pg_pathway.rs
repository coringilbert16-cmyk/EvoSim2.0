//! Profile-scoped peptidoglycan precursor pathway definitions.
//!
//! These definitions pin balanced net transformations and intermediate
//! handoffs. They do not assert calibrated kinetics, enzyme abundance,
//! cofactor occupancy, substrate availability, or successful runtime flux.
use crate::{
    capability::{CatalyticCapabilityDefinition, CatalyticTransformationReference, EvidenceValue},
    configuration::{ParameterProvenance, ParameterStatus},
    organism::{InternalResourceType, FunctionalMachineryClass},
    identity::{CapabilityId, MaterialDefinitionId, ProfileId, TransformationDefinitionId},
    organism::MaterialDefinitionReference,
    profile::{CapabilityRequirement, ProfileCatalogError, ProfileDefinition, TransformationDependency, TransformationRequirement},
    quantity::MaterialQuantityBasis,
    transformation::{
        TransformationAccountingLocation, TransformationAccountingRule,
        TransformationAtpSpecification, TransformationDefinition,
        TransformationFunctionalCategory, TransformationInputDisposition,
        TransformationInputPort, TransformationKineticSpecification,
        TransformationOutputKind, TransformationOutputPort, RationalCoefficient,
    },
};

const CYTOSOL: TransformationAccountingLocation =
    TransformationAccountingLocation::OrganismCytosolicSolutes;
const ATP_RESERVE: TransformationAccountingLocation =
    TransformationAccountingLocation::OrganismAtpReserve;

fn mat(id: &str) -> MaterialDefinitionReference {
    MaterialDefinitionReference::new(
        MaterialDefinitionId::new(id).expect("static material ID"),
        1,
    ).expect("static material reference")
}

fn input(id: &str, material: &str) -> TransformationInputPort {
    input_with_disposition(id, material, TransformationInputDisposition::Consumed)
}
fn atp_input(id: &str, material: &str) -> TransformationInputPort {
    TransformationInputPort::new(
        id, ATP_RESERVE, mat(material), MaterialQuantityBasis::AmountOfSubstance,
        true, TransformationInputDisposition::Consumed,
    ).expect("static ATP-reserve input")
}

fn retained(id: &str, material: &str) -> TransformationInputPort {
    input_with_disposition(id, material, TransformationInputDisposition::Retained)
}

fn input_with_disposition(
    id: &str,
    material: &str,
    disposition: TransformationInputDisposition,
) -> TransformationInputPort {
    TransformationInputPort::new(
        id, CYTOSOL, mat(material), MaterialQuantityBasis::AmountOfSubstance,
        true, disposition,
    ).expect("static pathway input")
}

fn output(id: &str, material: &str, kind: TransformationOutputKind) -> TransformationOutputPort {
    TransformationOutputPort::new(
        id, CYTOSOL, mat(material), MaterialQuantityBasis::AmountOfSubstance, true, kind,
    ).expect("static pathway output")
}

fn definition(
    profile: &ProfileId,
    id: &str,
    purpose: &str,
    inputs: Vec<TransformationInputPort>,
    outputs: Vec<TransformationOutputPort>,
) -> TransformationDefinition {
    TransformationDefinition::new(
        TransformationDefinitionId::new(id).expect("static transformation ID"),
        1, profile.clone(), TransformationFunctionalCategory::Synthesis, purpose,
        inputs, outputs, Vec::new(), TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::ConstituentBalancedConversion,
        TransformationAtpSpecification::Neutral,
    ).expect("static pathway definition")
}

fn definition_with_capabilities(
    profile: &ProfileId,
    id: &str,
    purpose: &str,
    inputs: Vec<TransformationInputPort>,
    outputs: Vec<TransformationOutputPort>,
    required_capabilities: Vec<(CapabilityId, u32)>,
) -> TransformationDefinition {
    TransformationDefinition::new(
        TransformationDefinitionId::new(id).expect("static transformation ID"),
        1, profile.clone(), TransformationFunctionalCategory::Synthesis, purpose,
        inputs, outputs, required_capabilities, TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::ConstituentBalancedConversion,
        TransformationAtpSpecification::Neutral,
    ).expect("static pathway definition")
}

fn enzyme_definition(
    profile: &ProfileId,
    id: &str,
    capability_id: &str,
    purpose: &str,
    inputs: Vec<TransformationInputPort>,
    outputs: Vec<TransformationOutputPort>,
) -> TransformationDefinition {
    definition_with_capabilities(
        profile, id, purpose, inputs, outputs,
        vec![(CapabilityId::new(capability_id).expect("static enzyme capability ID"), 1)],
    )
}

fn catalytic_capability(
    profile: &ProfileId,
    capability_id: &str,
    transformations: &[&str],
    source: &str,
) -> CatalyticCapabilityDefinition {
    catalytic_capability_with_class(
        profile,
        capability_id,
        transformations,
        source,
        FunctionalMachineryClass::Fm06ConstituentProcessing,
    )
}

fn catalytic_capability_with_class(
    profile: &ProfileId,
    capability_id: &str,
    transformations: &[&str],
    source: &str,
    machinery_class: FunctionalMachineryClass,
) -> CatalyticCapabilityDefinition {
    let references = transformations.iter().map(|id|
        CatalyticTransformationReference::new(
            TransformationDefinitionId::new(*id).expect("static transformation ID"), 1,
        ).expect("static transformation reference")
    ).collect();
    let provenance = ParameterProvenance::new(
        "transformation identity",
        source,
        "The enzyme is named in the curated pathway reaction definition; this capability binds it to the exact versioned transformation without asserting kinetics or flux.",
        profile.clone(),
    ).expect("static catalytic capability provenance");
    let evidence = EvidenceValue::new(
        ParameterStatus::Derived, Some(references), provenance, profile,
    ).expect("static catalytic capability evidence");
    CatalyticCapabilityDefinition::new(
        CapabilityId::new(capability_id).expect("static enzyme capability ID"),
        1, profile.clone(), machinery_class,
        evidence,
    ).expect("static catalytic capability definition")
}

/// Named enzyme-to-reaction mappings for the selected Glm and mDAP precursor
/// routes. This records pathway identity only; it does not calibrate kinetics,
/// establish enzyme abundance, or claim that any reaction has runtime flux.
pub fn m1_pg_catalytic_capabilities(profile: &ProfileId) -> Vec<CatalyticCapabilityDefinition> {
    vec![
        catalytic_capability(profile, "capability:m1.glms-catalysis",
            &["mvs.pg.glms_udp_glcnac_precursor"], "M1 PG pathway assignment; Rhea 13238 (GlmS)"),
        catalytic_capability(profile, "capability:m1.glmm-catalysis",
            &["mvs.pg.glmm_glucosamine_phosphate_mutase"], "M1 PG pathway assignment; reverse Rhea 23424 (GlmM)"),
        catalytic_capability(profile, "capability:m1.glmu-bifunctional-catalysis",
            &["mvs.pg.glmu_acetyltransferase", "mvs.pg.glmu_uridyltransferase"],
            "M1 PG pathway assignment; Rhea 13725 and Rhea 13509 (GlmU)"),
        catalytic_capability(profile, "capability:m1.lysc-catalysis",
            &["mvs.pg.lysc_aspartate_kinase"], "M1 mDAP pathway assignment; Rhea 23776 (LysC)"),
        catalytic_capability(profile, "capability:m1.asd-catalysis",
            &["mvs.pg.asd_aspartate_semialdehyde_dehydrogenase"], "Curated M1 mDAP pathway enzyme assignment (Asd)"),
        catalytic_capability(profile, "capability:m1.dapa-catalysis",
            &["mvs.pg.dapa_dipicolinate_synthase"], "Curated M1 mDAP pathway enzyme assignment (DapA)"),
        catalytic_capability(profile, "capability:m1.dapb-catalysis",
            &["mvs.pg.dapb_htpa_reductase"], "Curated M1 mDAP pathway enzyme assignment (DapB)"),
        catalytic_capability(profile, "capability:m1.dapd-catalysis",
            &["mvs.pg.dapd_succinyl_transfer"], "M1 mDAP pathway assignment; Rhea 17326 (DapD)"),
        catalytic_capability(profile, "capability:m1.dapc-catalysis",
            &["mvs.pg.dapc_succinyl_dap_aminotransfer"], "M1 mDAP pathway assignment; Rhea 11962 (DapC)"),
        catalytic_capability(profile, "capability:m1.dape-catalysis",
            &["mvs.pg.dape_n-succinyl-dap_desuccinylase"], "M1 mDAP pathway assignment; Rhea 22611 (DapE)"),
        catalytic_capability(profile, "capability:m1.dapf-catalysis",
            &["mvs.pg.dapf_ll_to_meso_dap_epimerization"], "Curated M1 mDAP pathway enzyme assignment (DapF)"),
    ]
}

/// Named enzyme-to-reaction mappings for the oxidative PPP route that
/// regenerates NADPH. These are identity contracts, not calibrated flux.
pub fn m1_oxppp_catalytic_capabilities(profile: &ProfileId) -> Vec<CatalyticCapabilityDefinition> {
    let class = FunctionalMachineryClass::Fm10NucleotideCofactorSupply;
    vec![
        catalytic_capability_with_class(
            profile, "capability:m1.glucokinase-catalysis",
            &["mvs.energy.glucokinase_glucose_6_phosphate"],
            "M1 oxidative PPP assignment; glucokinase initiates glucose-6-phosphate supply.",
            class,
        ),
        catalytic_capability_with_class(
            profile, "capability:m1.zwf-catalysis",
            &["mvs.energy.zwf_glucose_6_phosphate_dehydrogenase"],
            "M1 oxidative PPP assignment; ZWF produces the first NADPH equivalent.",
            class,
        ),
        catalytic_capability_with_class(
            profile, "capability:m1.pgl-catalysis",
            &["mvs.energy.pgl_6_phosphogluconolactonase"],
            "M1 oxidative PPP assignment; PGL performs the lactone hydrolysis step.",
            class,
        ),
        catalytic_capability_with_class(
            profile, "capability:m1.gnd-catalysis",
            &["mvs.energy.gnd_6_phosphogluconate_dehydrogenase"],
            "M1 oxidative PPP assignment; GND produces the second NADPH equivalent.",
            class,
        ),
    ]
}

fn with_catalytic_machinery(
    profile: ProfileDefinition,
    definitions: Vec<CatalyticCapabilityDefinition>,
) -> Result<ProfileDefinition, ProfileCatalogError> {
    let mut required = profile.required_capabilities().to_vec();
    for definition in &definitions {
        let requirement = CapabilityRequirement::new(
            definition.capability_id().clone(), definition.definition_version(),
        )?;
        if !required.contains(&requirement) {
            required.push(requirement);
        }
    }
    let mut classes = profile.required_machinery_classes().to_vec();
    for definition in &definitions {
        let class = definition.machinery_class();
        if !classes.contains(&class) {
            classes.push(class);
        }
    }
    profile.with_catalytic_capabilities(definitions)?
        .with_required_capabilities(required)?
        .with_required_machinery_classes(classes)
}

/// Four net reactions using the exact ChEBI/Rhea ionic participants in the PG identity register.
pub fn glm_udp_glcnac_transformations(profile: &ProfileId) -> Vec<TransformationDefinition> {
    let f6p = "material:chebi-61527-d-fructose-6-phosphate";
    let gln = "material:chebi-58359-l-glutamine";
    let g6p = "material:chebi-58725-d-glucosamine-6-phosphate";
    let glu = "material:chebi-29985-l-glutamate";
    let g1p = "material:chebi-58516-alpha-d-glucosamine-1-phosphate";
    let acetyl_coa = "material:chebi-57288-acetyl-coa";
    let nag1p = "material:chebi-57776-n-acetyl-alpha-d-glucosamine-1-phosphate";
    let coa = "material:chebi-57287-coa";
    let proton = "material:chebi-15378-proton";
    let utp = "material:chebi-46398-utp";
    let udp_glcnac = "material:chebi-57705-udp-n-acetyl-alpha-d-glucosamine";
    let diphosphate = "material:chebi-33019-diphosphate";
    vec![
        enzyme_definition(profile, "mvs.pg.glms_udp_glcnac_precursor", "capability:m1.glms-catalysis",
            "GlmS: fructose-6-phosphate + glutamine -> glucosamine-6-phosphate + glutamate (Rhea 13238).",
            vec![input("fructose-6-phosphate", f6p), input("glutamine", gln)],
            vec![output("glucosamine-6-phosphate", g6p, TransformationOutputKind::Intermediate),
                 output("glutamate", glu, TransformationOutputKind::Coproduct)]),
        enzyme_definition(profile, "mvs.pg.glmm_glucosamine_phosphate_mutase", "capability:m1.glmm-catalysis",
            "GlmM net pathway direction: glucosamine-6-phosphate -> alpha-D-glucosamine-1-phosphate (reverse of Rhea 23424).",
            vec![input("glucosamine-6-phosphate", g6p)],
            vec![output("glucosamine-1-phosphate", g1p, TransformationOutputKind::Intermediate)]),
        enzyme_definition(profile, "mvs.pg.glmu_acetyltransferase", "capability:m1.glmu-bifunctional-catalysis",
            "GlmU acetyltransferase: glucosamine-1-phosphate + acetyl-CoA -> N-acetyl-glucosamine-1-phosphate + CoA + H+ (Rhea 13725).",
            vec![input("glucosamine-1-phosphate", g1p), input("acetyl-coa", acetyl_coa)],
            vec![output("n-acetyl-glucosamine-1-phosphate", nag1p, TransformationOutputKind::Intermediate),
                 output("coa", coa, TransformationOutputKind::Coproduct),
                 output("proton", proton, TransformationOutputKind::Coproduct)]),
        enzyme_definition(profile, "mvs.pg.glmu_uridyltransferase", "capability:m1.glmu-bifunctional-catalysis",
            "GlmU uridyltransferase: N-acetyl-glucosamine-1-phosphate + UTP + H+ -> UDP-GlcNAc + diphosphate (Rhea 13509).",
            vec![input("n-acetyl-glucosamine-1-phosphate", nag1p), input("utp", utp), input("proton", proton)],
            vec![output("udp-glcnac", udp_glcnac, TransformationOutputKind::Product),
                 output("diphosphate", diphosphate, TransformationOutputKind::Coproduct)]),
    ]
}

/// DapD -> DapC -> DapE -> DapF succinylase route from S-THDPA to meso-DAP.
/// PLP and Zn are retained catalytic participants, not net reactants.
pub fn dap_succinylase_transformations(profile: &ProfileId) -> Vec<TransformationDefinition> {
    let thdpa = "material:chebi-16845-s-tetrahydrodipicolinate";
    let succinyl_coa = "material:chebi-57292-succinyl-coa";
    let water = "material:chebi-15377-water";
    let keto_succinyl = "material:chebi-15685-n-succinyl-2-amino-6-oxoheptanedioate";
    let coa = "material:chebi-57287-coa";
    let glutamate = "material:chebi-29985-l-glutamate";
    let plp = "material:chebi-597326-pyridoxal-5-phosphate-2-minus";
    let succinyl_ll_dap = "material:chebi-58087-n-succinyl-ll-dap";
    let oxoglutarate = "material:chebi-16810-2-oxoglutarate";
    let zinc = "material:chebi-29105-zinc-2-plus";
    let ll_dap = "material:chebi-57609-ll-dap";
    let succinate = "material:chebi-30031-succinate";
    let meso_dap = "material:chebi-57791-meso-dap-dizwitterion";
    vec![
        enzyme_definition(profile, "mvs.pg.dapd_succinyl_transfer", "capability:m1.dapd-catalysis",
            "DapD: S-THDPA + succinyl-CoA + water -> N-succinyl-2-amino-6-oxoheptanedioate + CoA (Rhea 17326).",
            vec![input("s-thdpa", thdpa), input("succinyl-coa", succinyl_coa), input("water", water)],
            vec![output("n-succinyl-keto-intermediate", keto_succinyl, TransformationOutputKind::Intermediate),
                 output("coa", coa, TransformationOutputKind::Coproduct)]),
        enzyme_definition(profile, "mvs.pg.dapc_succinyl_dap_aminotransfer", "capability:m1.dapc-catalysis",
            "DapC biosynthetic direction: N-succinyl-keto intermediate + L-glutamate -> N-succinyl-LL-DAP + 2-oxoglutarate; PLP retained (Rhea 11962).",
            vec![input("n-succinyl-keto-intermediate", keto_succinyl),
                 input("l-glutamate", glutamate), retained("plp-cofactor", plp)],
            vec![output("n-succinyl-ll-dap", succinyl_ll_dap, TransformationOutputKind::Intermediate),
                 output("2-oxoglutarate", oxoglutarate, TransformationOutputKind::Coproduct)]),
        enzyme_definition(profile, "mvs.pg.dape_n-succinyl-dap_desuccinylase", "capability:m1.dape-catalysis",
            "DapE: N-succinyl-LL-DAP + water -> LL-DAP + succinate; Zn2+ retained catalytic metal (Rhea 22611).",
            vec![input("n-succinyl-ll-dap", succinyl_ll_dap),
                 input("water", water), retained("zinc-cofactor", zinc)],
            vec![output("ll-dap", ll_dap, TransformationOutputKind::Intermediate),
                 output("succinate", succinate, TransformationOutputKind::Coproduct)]),
        enzyme_definition(profile, "mvs.pg.dapf_ll_to_meso_dap_epimerization", "capability:m1.dapf-catalysis",
            "DapF: LL-DAP <-> meso-DAP stereochemical epimerization; no net cofactor participant.",
            vec![input("ll-dap", ll_dap)],
            vec![output("meso-dap", meso_dap, TransformationOutputKind::Product)]),
    ]
}


/// The four-reaction LysC → Asd → DapA → DapB common spine selected for
/// first-profile mDAP synthesis. ATP use is explicit at LysC; NADPH is a
/// stoichiometric substrate at Asd and DapB. Mg2+ is retained at LysC.
pub fn dap_common_spine_transformations(profile: &ProfileId) -> Vec<TransformationDefinition> {
    let aspartate = "material:chebi-29991-l-aspartate";
    let atp = "material:chebi-30616-atp";
    let phosphoaspartate = "material:chebi-57535-4-phospho-l-aspartate";
    let adp = "material:chebi-456216-adp";
    let magnesium = "material:chebi-18420-magnesium-2-plus";
    let nadph = "material:chebi-57783-nadph";
    let proton = "material:chebi-15378-proton";
    let asa = "material:chebi-537519-l-aspartate-4-semialdehyde";
    let phosphate = "material:chebi-43474-phosphate";
    let nadp = "material:chebi-58349-nadp-plus";
    let pyruvate = "material:chebi-15361-pyruvate";
    let htpa = "material:chebi-67139-htpa";
    let water = "material:chebi-15377-water";
    let thdpa = "material:chebi-16845-s-tetrahydrodipicolinate";
    let atp_use = TransformationAtpSpecification::PerExtent {
        consumed: RationalCoefficient::new(1, 1).expect("one ATP per extent"),
        produced: RationalCoefficient::new(0, 1).expect("no ATP produced"),
    };
    let lysc = TransformationDefinition::new(
        TransformationDefinitionId::new("mvs.pg.lysc_aspartate_kinase").unwrap(),
        1, profile.clone(), TransformationFunctionalCategory::Synthesis,
        "LysC: L-aspartate + ATP -> 4-phospho-L-aspartate + ADP; Mg2+ retained (Rhea 23776).",
        vec![input("l-aspartate", aspartate), atp_input("atp", atp), retained("magnesium-cofactor", magnesium)],
        vec![output("4-phospho-l-aspartate", phosphoaspartate, TransformationOutputKind::Intermediate),
             output("adp", adp, TransformationOutputKind::Coproduct)],
        vec![(CapabilityId::new("capability:m1.lysc-catalysis").unwrap(), 1)],
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::ConstituentBalancedConversion, atp_use,
    ).expect("static LysC definition");
    vec![
        lysc,
        enzyme_definition(profile, "mvs.pg.asd_aspartate_semialdehyde_dehydrogenase", "capability:m1.asd-catalysis",
            "Asd: 4-phospho-L-aspartate + NADPH + H+ -> L-aspartate-4-semialdehyde + phosphate + NADP+.",
            vec![input("4-phospho-l-aspartate", phosphoaspartate),
                 input("nadph", nadph), input("proton", proton)],
            vec![output("l-aspartate-4-semialdehyde", asa, TransformationOutputKind::Intermediate),
                 output("phosphate", phosphate, TransformationOutputKind::Coproduct),
                 output("nadp-plus", nadp, TransformationOutputKind::Coproduct)]),
        enzyme_definition(profile, "mvs.pg.dapa_dipicolinate_synthase", "capability:m1.dapa-catalysis",
            "DapA profile convention: L-aspartate-4-semialdehyde + pyruvate -> HTPA + water + H+.",
            vec![input("l-aspartate-4-semialdehyde", asa), input("pyruvate", pyruvate)],
            vec![output("htpa", htpa, TransformationOutputKind::Intermediate),
                 output("water", water, TransformationOutputKind::Coproduct),
                 output("proton", proton, TransformationOutputKind::Coproduct)]),
        enzyme_definition(profile, "mvs.pg.dapb_htpa_reductase", "capability:m1.dapb-catalysis",
            "DapB reductive direction: HTPA + NADPH + H+ -> S-THDPA + NADP+ + water (reverse of Rhea 35331).",
            vec![input("htpa", htpa), input("nadph", nadph), input("proton", proton)],
            vec![output("s-thdpa", thdpa, TransformationOutputKind::Intermediate),
                 output("nadp-plus", nadp, TransformationOutputKind::Coproduct),
                 output("water", water, TransformationOutputKind::Coproduct)]),
    ]
}

/// Full selected mDAP precursor spine: LysC → Asd → DapA → DapB → DapD → DapC → DapE → DapF.
pub fn mdap_succinylase_precursor_transformations(profile: &ProfileId) -> Vec<TransformationDefinition> {
    let mut definitions = dap_common_spine_transformations(profile);
    definitions.extend(dap_succinylase_transformations(profile));
    definitions
}

/// Pin the eight-reaction mDAP precursor chain and all seven exact intermediate handoffs.
pub fn with_meso_dap_succinylase_precursor_pathway(
    profile: ProfileDefinition,
) -> Result<ProfileDefinition, ProfileCatalogError> {
    let profile_id = profile.id().clone();
    let definitions = mdap_succinylase_precursor_transformations(&profile_id);
    let catalytic = m1_pg_catalytic_capabilities(&profile_id).into_iter().skip(3).collect();
    let profile = with_catalytic_machinery(profile, catalytic)?;
    let requirements = definitions.iter()
        .map(|d| TransformationRequirement::new(d.id().clone(), d.version()).expect("v1"))
        .collect();
    let dependency = |producer: usize, output: &str, consumer: usize, input: &str| {
        TransformationDependency::new(
            definitions[producer].id().clone(), definitions[producer].version(), output,
            definitions[consumer].id().clone(), definitions[consumer].version(), input,
        ).expect("static mDAP precursor dependency")
    };
    let dependencies = vec![
        dependency(0, "4-phospho-l-aspartate", 1, "4-phospho-l-aspartate"),
        dependency(1, "l-aspartate-4-semialdehyde", 2, "l-aspartate-4-semialdehyde"),
        dependency(2, "htpa", 3, "htpa"),
        dependency(2, "proton", 3, "proton"),
        dependency(3, "s-thdpa", 4, "s-thdpa"),
        dependency(3, "water", 4, "water"),
        dependency(4, "n-succinyl-keto-intermediate", 5, "n-succinyl-keto-intermediate"),
        dependency(5, "n-succinyl-ll-dap", 6, "n-succinyl-ll-dap"),
        dependency(6, "ll-dap", 7, "ll-dap"),
    ];
    profile.with_transformations(definitions)?
        .with_required_transformations(requirements)?
        .with_required_transformation_dependencies(dependencies)
}


/// Glucose entry plus the oxidative pentose-phosphate branch, a profile-pinnable
/// NADPH regeneration candidate. It produces two NADPH per glucose-6-phosphate
/// across ZWF/PGL/GND; it does not select finite glucose/NADP(H) pools or capacity.
pub fn glucose_oxppp_nadph_transformations(profile: &ProfileId) -> Vec<TransformationDefinition> {
    let glucose = mat("material:glucose");
    let g6p = "material:chebi-61548-d-glucose-6-phosphate";
    let atp_use = TransformationAtpSpecification::PerExtent {
        consumed: RationalCoefficient::new(1, 1).expect("one ATP per extent"),
        produced: RationalCoefficient::new(0, 1).expect("no ATP produced"),
    };
    let glucokinase = TransformationDefinition::new(
        TransformationDefinitionId::new("mvs.energy.glucokinase_glucose_6_phosphate").unwrap(),
        1, profile.clone(), TransformationFunctionalCategory::Synthesis,
        "Glucokinase: D-glucose + ATP -> D-glucose-6-phosphate + ADP + H+.",
        vec![
            TransformationInputPort::new(
                "glucose", TransformationAccountingLocation::OrganismResourcePool(
                    InternalResourceType::UsableCarbohydrates,
                ), glucose, MaterialQuantityBasis::AmountOfSubstance, true,
                TransformationInputDisposition::Consumed,
            ).expect("static glucokinase glucose input"),
            atp_input("atp", "material:chebi-30616-atp"),
        ],
        vec![
            output("glucose-6-phosphate", g6p, TransformationOutputKind::Intermediate),
            output("adp", "material:chebi-456216-adp", TransformationOutputKind::Coproduct),
            output("proton", "material:chebi-15378-proton", TransformationOutputKind::Coproduct),
        ],
        vec![(CapabilityId::new("capability:m1.glucokinase-catalysis").unwrap(), 1)],
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::ConstituentBalancedConversion, atp_use,
    ).expect("static glucokinase definition");
    vec![
        glucokinase,
        enzyme_definition(profile, "mvs.energy.zwf_glucose_6_phosphate_dehydrogenase",
            "capability:m1.zwf-catalysis",
            "ZWF: glucose-6-phosphate + NADP+ -> 6-phosphoglucono-1,5-lactone + NADPH + H+.",
            vec![input("glucose-6-phosphate", g6p),
                 input("nadp-plus", "material:chebi-58349-nadp-plus")],
            vec![output("6-phosphogluono-1-5-lactone",
                        "material:chebi-57955-6-phospho-d-glucono-1-5-lactone",
                        TransformationOutputKind::Intermediate),
                 output("nadph", "material:chebi-57783-nadph", TransformationOutputKind::Coproduct),
                 output("proton", "material:chebi-15378-proton", TransformationOutputKind::Coproduct)]),
        enzyme_definition(profile, "mvs.energy.pgl_6_phosphogluconolactonase",
            "capability:m1.pgl-catalysis",
            "PGL: 6-phosphoglucono-1,5-lactone + water -> 6-phosphogluconate + H+.",
            vec![input("6-phosphogluono-1-5-lactone",
                       "material:chebi-57955-6-phospho-d-glucono-1-5-lactone"),
                 input("water", "material:chebi-15377-water")],
            vec![output("6-phosphogluconate", "material:chebi-58759-6-phospho-d-gluconate",
                        TransformationOutputKind::Intermediate),
                 output("proton", "material:chebi-15378-proton", TransformationOutputKind::Coproduct)]),
        enzyme_definition(profile, "mvs.energy.gnd_6_phosphogluconate_dehydrogenase",
            "capability:m1.gnd-catalysis",
            "GND: 6-phosphogluconate + NADP+ -> D-ribulose-5-phosphate + CO2 + NADPH.",
            vec![input("6-phosphogluconate", "material:chebi-58759-6-phospho-d-gluconate"),
                 input("nadp-plus", "material:chebi-58349-nadp-plus")],
            vec![output("ribulose-5-phosphate", "material:chebi-58121-d-ribulose-5-phosphate",
                        TransformationOutputKind::Product),
                 output("carbon-dioxide", "material:chebi-16526-carbon-dioxide",
                        TransformationOutputKind::Coproduct),
                 output("nadph", "material:chebi-57783-nadph", TransformationOutputKind::Coproduct)]),
    ]
}

/// Pin the glucose → oxidative PPP candidate as an explicit four-step NADPH
/// route. Profile inclusion is a route choice; finite pool quantities, glucose
/// allocation and catalytic capability remain separate runtime requirements.
pub fn with_glucose_oxppp_nadph_pathway(
    profile: ProfileDefinition,
) -> Result<ProfileDefinition, ProfileCatalogError> {
    let profile_id = profile.id().clone();
    let definitions = glucose_oxppp_nadph_transformations(&profile_id);
    let catalytic = m1_oxppp_catalytic_capabilities(&profile_id);
    let profile = with_catalytic_machinery(profile, catalytic)?;
    let mut requirements = profile.required_transformations().to_vec();
    requirements.extend(definitions.iter()
        .map(|d| TransformationRequirement::new(d.id().clone(), d.version()).expect("v1")));
    let dependency = |producer: usize, output: &str, consumer: usize, input: &str| {
        TransformationDependency::new(
            definitions[producer].id().clone(), definitions[producer].version(), output,
            definitions[consumer].id().clone(), definitions[consumer].version(), input,
        ).expect("static oxPPP pathway dependency")
    };
    let mut dependencies = profile.required_transformation_dependencies().to_vec();
    dependencies.extend(vec![
        dependency(0, "glucose-6-phosphate", 1, "glucose-6-phosphate"),
        dependency(1, "6-phosphogluono-1-5-lactone", 2, "6-phosphogluono-1-5-lactone"),
        dependency(2, "6-phosphogluconate", 3, "6-phosphogluconate"),
    ]);
    let mut all_transformations = profile.transformations().to_vec();
    all_transformations.extend(definitions);
    profile.with_transformations(all_transformations)?
        .with_required_transformations(requirements)?
        .with_required_transformation_dependencies(dependencies)
}

/// Add the complete selected Glm UDP-GlcNAc and eight-step mDAP precursor
/// pathways as one profile closure, including their exact enzyme capabilities.
/// This is a chemistry/machinery identity contract, not a kinetic or flux proof.
pub fn with_m1_pg_precursor_pathways(
    profile: ProfileDefinition,
) -> Result<ProfileDefinition, ProfileCatalogError> {
    let profile_id = profile.id().clone();
    let mut definitions = glm_udp_glcnac_transformations(&profile_id);
    definitions.extend(mdap_succinylase_precursor_transformations(&profile_id));
    let catalytic = m1_pg_catalytic_capabilities(&profile_id);
    let profile = with_catalytic_machinery(profile, catalytic)?;

    let mut required_transformations = profile.required_transformations().to_vec();
    required_transformations.extend(definitions.iter().map(|definition|
        TransformationRequirement::new(definition.id().clone(), definition.version()).expect("v1")
    ));
    let mut all_transformations = profile.transformations().to_vec();
    all_transformations.extend(definitions.iter().cloned());

    let dependency = |producer: usize, output: &str, consumer: usize, input: &str| {
        TransformationDependency::new(
            definitions[producer].id().clone(), definitions[producer].version(), output,
            definitions[consumer].id().clone(), definitions[consumer].version(), input,
        ).expect("static combined PG pathway dependency")
    };
    let mut dependencies = profile.required_transformation_dependencies().to_vec();
    dependencies.extend(vec![
        dependency(0, "glucosamine-6-phosphate", 1, "glucosamine-6-phosphate"),
        dependency(1, "glucosamine-1-phosphate", 2, "glucosamine-1-phosphate"),
        dependency(2, "n-acetyl-glucosamine-1-phosphate", 3, "n-acetyl-glucosamine-1-phosphate"),
        dependency(4, "4-phospho-l-aspartate", 5, "4-phospho-l-aspartate"),
        dependency(5, "l-aspartate-4-semialdehyde", 6, "l-aspartate-4-semialdehyde"),
        dependency(6, "htpa", 7, "htpa"),
        dependency(6, "proton", 7, "proton"),
        dependency(7, "s-thdpa", 8, "s-thdpa"),
        dependency(7, "water", 8, "water"),
        dependency(8, "n-succinyl-keto-intermediate", 9, "n-succinyl-keto-intermediate"),
        dependency(9, "n-succinyl-ll-dap", 10, "n-succinyl-ll-dap"),
        dependency(10, "ll-dap", 11, "ll-dap"),
    ]);
    profile.with_transformations(all_transformations)?
        .with_required_transformations(required_transformations)?
        .with_required_transformation_dependencies(dependencies)
}

/// Compose the selected Glm/mDAP precursor chain with the existing oxidative
/// PPP NADPH regeneration route and bind the three cross-pathway metabolite
/// handoffs. This closes route identity only; source pools, reaction extents,
/// enzyme abundance and physical timing remain separate runtime requirements.
pub fn with_m1_d6_precursor_and_nadph_regeneration_pathways(
    profile: ProfileDefinition,
) -> Result<ProfileDefinition, ProfileCatalogError> {
    let profile = with_m1_pg_precursor_pathways(profile)?;
    let profile = with_glucose_oxppp_nadph_pathway(profile)?;
    let mut dependencies = profile.required_transformation_dependencies().to_vec();
    dependencies.extend([
        TransformationDependency::new(
            TransformationDefinitionId::new("mvs.energy.zwf_glucose_6_phosphate_dehydrogenase").unwrap(),
            1,
            "nadph",
            TransformationDefinitionId::new("mvs.pg.asd_aspartate_semialdehyde_dehydrogenase").unwrap(),
            1,
            "nadph",
        ).expect("static D6 NADPH dependency"),
        TransformationDependency::new(
            TransformationDefinitionId::new("mvs.energy.gnd_6_phosphogluconate_dehydrogenase").unwrap(),
            1,
            "nadph",
            TransformationDefinitionId::new("mvs.pg.dapb_htpa_reductase").unwrap(),
            1,
            "nadph",
        ).expect("static D6 NADPH dependency"),
        TransformationDependency::new(
            TransformationDefinitionId::new("mvs.pg.glms_udp_glcnac_precursor").unwrap(),
            1,
            "glutamate",
            TransformationDefinitionId::new("mvs.pg.dapc_succinyl_dap_aminotransfer").unwrap(),
            1,
            "glutamate",
        ).expect("static D6 glutamate dependency"),
    ]);
    profile.with_required_transformation_dependencies(dependencies)
}

/// Add exact required Glm definitions and all three intermediate handoffs.
pub fn with_glm_udp_glcnac_pathway(profile: ProfileDefinition) -> Result<ProfileDefinition, ProfileCatalogError> {
    let profile_id = profile.id().clone();
    let definitions = glm_udp_glcnac_transformations(&profile_id);
    let catalytic = m1_pg_catalytic_capabilities(&profile_id).into_iter().take(3).collect();
    let profile = with_catalytic_machinery(profile, catalytic)?;
    let requirements = definitions.iter()
        .map(|d| TransformationRequirement::new(d.id().clone(), d.version()).expect("v1"))
        .collect();
    let dependency = |producer: usize, output: &str, consumer: usize, input: &str| {
        TransformationDependency::new(
            definitions[producer].id().clone(), definitions[producer].version(), output,
            definitions[consumer].id().clone(), definitions[consumer].version(), input,
        ).expect("static pathway dependency")
    };
    let dependencies = vec![
        dependency(0, "glucosamine-6-phosphate", 1, "glucosamine-6-phosphate"),
        dependency(1, "glucosamine-1-phosphate", 2, "glucosamine-1-phosphate"),
        dependency(2, "n-acetyl-glucosamine-1-phosphate", 3, "n-acetyl-glucosamine-1-phosphate"),
    ];
    profile.with_transformations(definitions)?
        .with_required_transformations(requirements)?
        .with_required_transformation_dependencies(dependencies)
}

/// Pin the four succinylase transformations and their three intermediate handoffs.
pub fn with_dap_succinylase_pathway(profile: ProfileDefinition) -> Result<ProfileDefinition, ProfileCatalogError> {
    let profile_id = profile.id().clone();
    let definitions = dap_succinylase_transformations(&profile_id);
    let catalytic = m1_pg_catalytic_capabilities(&profile_id).into_iter().skip(7).collect();
    let profile = with_catalytic_machinery(profile, catalytic)?;
    let requirements = definitions.iter()
        .map(|d| TransformationRequirement::new(d.id().clone(), d.version()).expect("v1"))
        .collect();
    let dependency = |producer: usize, output: &str, consumer: usize, input: &str| {
        TransformationDependency::new(
            definitions[producer].id().clone(), definitions[producer].version(), output,
            definitions[consumer].id().clone(), definitions[consumer].version(), input,
        ).expect("static pathway dependency")
    };
    let dependencies = vec![
        dependency(0, "n-succinyl-keto-intermediate", 1, "n-succinyl-keto-intermediate"),
        dependency(1, "n-succinyl-ll-dap", 2, "n-succinyl-ll-dap"),
        dependency(2, "ll-dap", 3, "ll-dap"),
    ];
    profile.with_transformations(definitions)?
        .with_required_transformations(requirements)?
        .with_required_transformation_dependencies(dependencies)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{identity::CatalogVersionId, profile::ProfileCatalog};


    #[test]
    fn mdap_succinylase_common_spine_pins_atp_redox_and_all_eight_reactions() {
        let profile = ProfileId::new("profile:mdap-precursor-test").unwrap();
        let definitions = mdap_succinylase_precursor_transformations(&profile);
        assert_eq!(definitions.len(), 8);
        let lysc = &definitions[0];
        assert_eq!(lysc.atp(), TransformationAtpSpecification::PerExtent {
            consumed: RationalCoefficient::new(1, 1).unwrap(),
            produced: RationalCoefficient::new(0, 1).unwrap(),
        });
        assert_eq!(lysc.inputs().iter().find(|p| p.id() == "magnesium-cofactor").unwrap().disposition(),
            TransformationInputDisposition::Retained);
        assert_eq!(definitions[3].outputs().iter().find(|p| p.id() == "s-thdpa").unwrap().material().material_id().as_str(),
            "material:chebi-16845-s-tetrahydrodipicolinate");
        assert!(definitions[1].inputs().iter().any(|p| p.material().material_id().as_str() == "material:chebi-57783-nadph"));
        assert!(definitions[3].inputs().iter().any(|p| p.material().material_id().as_str() == "material:chebi-57783-nadph"));
    }

    #[test]
    fn profile_pins_full_mdp_succinylase_precursor_chain_and_seven_handoffs() {
        let profile = ProfileId::new("profile:mdap-precursor-test").unwrap();
        let profile = with_meso_dap_succinylase_precursor_pathway(
            ProfileDefinition::new(profile, 1, Vec::new()).unwrap(),
        ).unwrap();
        assert_eq!(profile.required_transformations().len(), 8);
        assert_eq!(profile.required_transformation_dependencies().len(), 9);
        assert_eq!(profile.catalytic_capabilities().len(), 8);
        assert_eq!(profile.required_capabilities().len(), 8);
        assert!(profile.transformations().iter().all(|definition| definition.required_capabilities().len() == 1));
        let catalog = ProfileCatalog::new(
            CatalogVersionId::new("catalog:mdap-precursor-test").unwrap(), vec![profile],
        ).unwrap();
        assert_eq!(catalog.profiles()[0].transformations().len(), 8);
    }


    #[test]
    fn all_meso_dap_precursor_ports_resolve_in_the_canonical_m1_material_catalog() {
        let material_catalog = crate::m1_catalog::build_m1_reference_material_catalog(
            CatalogVersionId::new("catalog:mdap-pathway-port-resolution").unwrap(),
        ).unwrap();
        let profile = ProfileId::new("profile:mdap-pathway-port-resolution").unwrap();
        for definition in mdap_succinylase_precursor_transformations(&profile) {
            for port in definition.inputs() {
                assert!(
                    material_catalog.resolve_definition(
                        port.material().material_id(),
                        port.material().material_version(),
                    ).is_some(),
                    "unresolved input material port {} in transformation {}",
                    port.id(),
                    definition.id().as_str(),
                );
            }
            for port in definition.outputs() {
                assert!(
                    material_catalog.resolve_definition(
                        port.material().material_id(),
                        port.material().material_version(),
                    ).is_some(),
                    "unresolved output material port {} in transformation {}",
                    port.id(),
                    definition.id().as_str(),
                );
            }
        }
    }


    #[test]
    fn glucose_oxppp_pathway_pins_four_steps_and_three_intermediate_handoffs() {
        let profile_id = ProfileId::new("profile:oxppp-nadph-test").unwrap();
        let definitions = glucose_oxppp_nadph_transformations(&profile_id);
        assert_eq!(definitions.len(), 4);
        assert_eq!(definitions[0].atp(), TransformationAtpSpecification::PerExtent {
            consumed: RationalCoefficient::new(1, 1).unwrap(),
            produced: RationalCoefficient::new(0, 1).unwrap(),
        });
        assert_eq!(definitions[0].inputs()[0].location(),
            TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates));
        assert_eq!(definitions[1].outputs().iter().filter(|p| p.id() == "nadph").count(), 1);
        assert_eq!(definitions[3].outputs().iter().filter(|p| p.id() == "nadph").count(), 1);
        let profile = with_glucose_oxppp_nadph_pathway(
            ProfileDefinition::new(profile_id, 1, Vec::new()).unwrap(),
        ).unwrap();
        assert_eq!(profile.required_transformations().len(), 4);
        assert_eq!(profile.required_transformation_dependencies().len(), 3);
        assert_eq!(profile.catalytic_capabilities().len(), 4);
        assert_eq!(profile.required_capabilities().len(), 4);
        assert_eq!(
            profile.required_machinery_classes(),
            &[FunctionalMachineryClass::Fm10NucleotideCofactorSupply]
        );
    }

    #[test]
    fn oxppp_pathway_ports_resolve_in_the_canonical_m1_material_catalog() {
        let catalog = crate::m1_catalog::build_m1_reference_material_catalog(
            CatalogVersionId::new("catalog:oxppp-port-resolution").unwrap(),
        ).unwrap();
        let profile = ProfileId::new("profile:oxppp-port-resolution").unwrap();
        for definition in glucose_oxppp_nadph_transformations(&profile) {
            for port in definition.inputs().iter() {
                assert!(catalog.resolve_definition(
                    port.material().material_id(), port.material().material_version(),
                ).is_some(), "unresolved input {} in {}", port.id(), definition.id().as_str());
            }
            for port in definition.outputs().iter() {
                assert!(catalog.resolve_definition(
                    port.material().material_id(), port.material().material_version(),
                ).is_some(), "unresolved output {} in {}", port.id(), definition.id().as_str());
            }
        }
    }

    #[test]
    fn glm_definitions_include_every_reactant_and_coproduct() {
        let profile = ProfileId::new("profile:glm-test").unwrap();
        let definitions = glm_udp_glcnac_transformations(&profile);
        assert_eq!(definitions.len(), 4);
        assert_eq!(definitions.iter().map(|d| d.inputs().len()).sum::<usize>(), 8);
        assert_eq!(definitions.iter().map(|d| d.outputs().len()).sum::<usize>(), 8);
        assert!(definitions.iter().all(|d|
            d.accounting() == TransformationAccountingRule::ConstituentBalancedConversion
                && d.atp() == TransformationAtpSpecification::Neutral
        ));
    }

    #[test]
    fn profile_pins_all_four_glm_steps_and_three_handoffs() {
        let profile = ProfileId::new("profile:glm-test").unwrap();
        let profile = with_glm_udp_glcnac_pathway(ProfileDefinition::new(profile, 1, Vec::new()).unwrap()).unwrap();
        assert_eq!(profile.required_transformations().len(), 4);
        assert_eq!(profile.required_transformation_dependencies().len(), 3);
        assert_eq!(profile.catalytic_capabilities().len(), 3);
        assert_eq!(profile.required_capabilities().len(), 3);
        assert!(profile.transformations().iter().all(|definition| definition.required_capabilities().len() == 1));
        let catalog = ProfileCatalog::new(CatalogVersionId::new("catalog:glm-test").unwrap(), vec![profile]).unwrap();
        assert_eq!(catalog.profiles()[0].transformations().len(), 4);
    }

    #[test]
    fn combined_m1_pg_pathways_bind_all_twelve_reactions_to_eleven_enzyme_capabilities() {
        let profile_id = ProfileId::new("profile:m1-combined-pg").unwrap();
        let profile = with_m1_pg_precursor_pathways(
            ProfileDefinition::new(profile_id, 1, Vec::new()).unwrap(),
        ).unwrap();
        assert_eq!(profile.transformations().len(), 12);
        assert_eq!(profile.required_transformations().len(), 12);
        assert_eq!(profile.required_transformation_dependencies().len(), 12);
        assert_eq!(profile.catalytic_capabilities().len(), 11);
        assert_eq!(profile.required_capabilities().len(), 11);
        assert!(profile.transformations().iter().all(|definition|
            definition.required_capabilities().len() == 1
        ));
        let catalog = ProfileCatalog::new(
            CatalogVersionId::new("catalog:m1-combined-pg").unwrap(), vec![profile],
        ).unwrap();
        assert_eq!(catalog.profiles()[0].required_machinery_classes(),
            &[FunctionalMachineryClass::Fm06ConstituentProcessing]);
    }

    #[test]
    fn dap_succinylase_definitions_preserve_retained_cofactors_and_complete_material_handoffs() {
        let profile = ProfileId::new("profile:dap-succinylase-test").unwrap();
        let definitions = dap_succinylase_transformations(&profile);
        assert_eq!(definitions.len(), 4);
        assert_eq!(definitions.iter().map(|d| d.inputs().len()).sum::<usize>(), 10);
        assert_eq!(definitions.iter().map(|d| d.outputs().len()).sum::<usize>(), 7);
        assert_eq!(definitions[1].inputs().iter().find(|p| p.id() == "plp-cofactor").unwrap().disposition(),
            TransformationInputDisposition::Retained);
        assert_eq!(definitions[2].inputs().iter().find(|p| p.id() == "zinc-cofactor").unwrap().disposition(),
            TransformationInputDisposition::Retained);
        assert!(definitions.iter().all(|d|
            d.accounting() == TransformationAccountingRule::ConstituentBalancedConversion
                && d.atp() == TransformationAtpSpecification::Neutral
        ));
    }

    #[test]
    fn profile_pins_succinylase_route_and_three_exact_intermediate_handoffs() {
        let profile = ProfileId::new("profile:dap-succinylase-test").unwrap();
        let profile = with_dap_succinylase_pathway(ProfileDefinition::new(profile, 1, Vec::new()).unwrap()).unwrap();
        assert_eq!(profile.required_transformations().len(), 4);
        assert_eq!(profile.required_transformation_dependencies().len(), 3);
        assert_eq!(profile.catalytic_capabilities().len(), 4);
        assert_eq!(profile.required_capabilities().len(), 4);
        assert!(profile.transformations().iter().all(|definition| definition.required_capabilities().len() == 1));
        let catalog = ProfileCatalog::new(CatalogVersionId::new("catalog:dap-succinylase-test").unwrap(), vec![profile]).unwrap();
        assert_eq!(catalog.profiles()[0].transformations().len(), 4);
    }
    #[test]
    fn combined_m1_d6_profile_closes_nadph_and_glutamate_handoffs() {
        let profile_id = ProfileId::new("profile:m1-d6-closed-route").unwrap();
        let profile = with_m1_d6_precursor_and_nadph_regeneration_pathways(
            ProfileDefinition::new(profile_id, 1, Vec::new()).unwrap(),
        ).unwrap();

        assert_eq!(profile.transformations().len(), 16);
        assert_eq!(profile.required_transformations().len(), 16);
        assert_eq!(profile.required_transformation_dependencies().len(), 18);
        assert_eq!(profile.catalytic_capabilities().len(), 15);
        assert_eq!(profile.required_capabilities().len(), 15);
        assert!(profile.required_machinery_classes().contains(
            &FunctionalMachineryClass::Fm06ConstituentProcessing
        ));
        assert!(profile.required_machinery_classes().contains(
            &FunctionalMachineryClass::Fm10NucleotideCofactorSupply
        ));

        let catalog = ProfileCatalog::new(
            CatalogVersionId::new("catalog:m1-d6-closed-route").unwrap(),
            vec![profile],
        ).unwrap();
        let profile = &catalog.profiles()[0];
        assert!(profile.required_transformation_dependencies().iter().any(|edge|
            edge.producer_id().as_str() == "mvs.energy.zwf_glucose_6_phosphate_dehydrogenase"
                && edge.output_port_id() == "nadph"
                && edge.consumer_id().as_str() == "mvs.pg.asd_aspartate_semialdehyde_dehydrogenase"
                && edge.input_port_id() == "nadph"
        ));
        assert!(profile.required_transformation_dependencies().iter().any(|edge|
            edge.producer_id().as_str() == "mvs.energy.gnd_6_phosphogluconate_dehydrogenase"
                && edge.output_port_id() == "nadph"
                && edge.consumer_id().as_str() == "mvs.pg.dapb_htpa_reductase"
                && edge.input_port_id() == "nadph"
        ));
        assert!(profile.required_transformation_dependencies().iter().any(|edge|
            edge.producer_id().as_str() == "mvs.pg.glms_udp_glcnac_precursor"
                && edge.output_port_id() == "glutamate"
                && edge.consumer_id().as_str() == "mvs.pg.dapc_succinyl_dap_aminotransfer"
                && edge.input_port_id() == "glutamate"
        ));
    }

}
