//! Profile-scoped peptidoglycan precursor pathway definitions.
//!
//! These definitions pin balanced net transformations and intermediate
//! handoffs. They do not assert calibrated kinetics, enzyme abundance,
//! cofactor occupancy, substrate availability, or successful runtime flux.
use crate::{
    identity::{MaterialDefinitionId, ProfileId, TransformationDefinitionId},
    organism::MaterialDefinitionReference,
    profile::{ProfileCatalogError, ProfileDefinition, TransformationDependency, TransformationRequirement},
    quantity::MaterialQuantityBasis,
    transformation::{
        TransformationAccountingLocation, TransformationAccountingRule,
        TransformationAtpSpecification, TransformationDefinition,
        TransformationFunctionalCategory, TransformationInputDisposition,
        TransformationInputPort, TransformationKineticSpecification,
        TransformationOutputKind, TransformationOutputPort,
    },
};

const CYTOSOL: TransformationAccountingLocation =
    TransformationAccountingLocation::OrganismCytosolicSolutes;

fn mat(id: &str) -> MaterialDefinitionReference {
    MaterialDefinitionReference::new(
        MaterialDefinitionId::new(id).expect("static material ID"),
        1,
    ).expect("static material reference")
}

fn input(id: &str, material: &str) -> TransformationInputPort {
    input_with_disposition(id, material, TransformationInputDisposition::Consumed)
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
        definition(profile, "mvs.pg.glms_udp_glcnac_precursor",
            "GlmS: fructose-6-phosphate + glutamine -> glucosamine-6-phosphate + glutamate (Rhea 13238).",
            vec![input("fructose-6-phosphate", f6p), input("glutamine", gln)],
            vec![output("glucosamine-6-phosphate", g6p, TransformationOutputKind::Intermediate),
                 output("glutamate", glu, TransformationOutputKind::Coproduct)]),
        definition(profile, "mvs.pg.glmm_glucosamine_phosphate_mutase",
            "GlmM net pathway direction: glucosamine-6-phosphate -> alpha-D-glucosamine-1-phosphate (reverse of Rhea 23424).",
            vec![input("glucosamine-6-phosphate", g6p)],
            vec![output("glucosamine-1-phosphate", g1p, TransformationOutputKind::Intermediate)]),
        definition(profile, "mvs.pg.glmu_acetyltransferase",
            "GlmU acetyltransferase: glucosamine-1-phosphate + acetyl-CoA -> N-acetyl-glucosamine-1-phosphate + CoA + H+ (Rhea 13725).",
            vec![input("glucosamine-1-phosphate", g1p), input("acetyl-coa", acetyl_coa)],
            vec![output("n-acetyl-glucosamine-1-phosphate", nag1p, TransformationOutputKind::Intermediate),
                 output("coa", coa, TransformationOutputKind::Coproduct),
                 output("proton", proton, TransformationOutputKind::Coproduct)]),
        definition(profile, "mvs.pg.glmu_uridyltransferase",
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
        definition(profile, "mvs.pg.dapd_succinyl_transfer",
            "DapD: S-THDPA + succinyl-CoA + water -> N-succinyl-2-amino-6-oxoheptanedioate + CoA (Rhea 17326).",
            vec![input("s-thdpa", thdpa), input("succinyl-coa", succinyl_coa), input("water", water)],
            vec![output("n-succinyl-keto-intermediate", keto_succinyl, TransformationOutputKind::Intermediate),
                 output("coa", coa, TransformationOutputKind::Coproduct)]),
        definition(profile, "mvs.pg.dapc_succinyl_dap_aminotransfer",
            "DapC biosynthetic direction: N-succinyl-keto intermediate + L-glutamate -> N-succinyl-LL-DAP + 2-oxoglutarate; PLP retained (Rhea 11962).",
            vec![input("n-succinyl-keto-intermediate", keto_succinyl),
                 input("l-glutamate", glutamate), retained("plp-cofactor", plp)],
            vec![output("n-succinyl-ll-dap", succinyl_ll_dap, TransformationOutputKind::Intermediate),
                 output("2-oxoglutarate", oxoglutarate, TransformationOutputKind::Coproduct)]),
        definition(profile, "mvs.pg.dape_n-succinyl-dap_desuccinylase",
            "DapE: N-succinyl-LL-DAP + water -> LL-DAP + succinate; Zn2+ retained catalytic metal (Rhea 22611).",
            vec![input("n-succinyl-ll-dap", succinyl_ll_dap),
                 input("water", water), retained("zinc-cofactor", zinc)],
            vec![output("ll-dap", ll_dap, TransformationOutputKind::Intermediate),
                 output("succinate", succinate, TransformationOutputKind::Coproduct)]),
        definition(profile, "mvs.pg.dapf_ll_to_meso_dap_epimerization",
            "DapF: LL-DAP <-> meso-DAP stereochemical epimerization; no net cofactor participant.",
            vec![input("ll-dap", ll_dap)],
            vec![output("meso-dap", meso_dap, TransformationOutputKind::Product)]),
    ]
}

/// Add exact required Glm definitions and all three intermediate handoffs.
pub fn with_glm_udp_glcnac_pathway(profile: ProfileDefinition) -> Result<ProfileDefinition, ProfileCatalogError> {
    let profile_id = profile.id().clone();
    let definitions = glm_udp_glcnac_transformations(&profile_id);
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
        let catalog = ProfileCatalog::new(CatalogVersionId::new("catalog:glm-test").unwrap(), vec![profile]).unwrap();
        assert_eq!(catalog.profiles()[0].transformations().len(), 4);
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
        let catalog = ProfileCatalog::new(CatalogVersionId::new("catalog:dap-succinylase-test").unwrap(), vec![profile]).unwrap();
        assert_eq!(catalog.profiles()[0].transformations().len(), 4);
    }
}
