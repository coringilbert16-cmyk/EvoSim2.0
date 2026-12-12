//! Canonical M1 founder profile assembly.
//!
//! The factory composes the approved founder structure/machinery requirements,
//! canonical ATP-neutral D1 glucose transfer, and the curated FM06 PG precursor
//! plus FM10 oxidative-PPP NADPH-supply pathways. Other machinery definitions
//! are supplied by the caller as exact, profile-scoped transport and/or
//! catalytic capabilities. Missing classes or unresolved evidence fail closed.

use crate::{
    capability::{
        m1_d1_passive_glucose_capability, CapabilityRealizerDefinition,
        CatalyticCapabilityDefinition,
    },
    founder::M1BaselineRequirements,
    identity::{CapabilityId, CatalogVersionId, MaterialDefinitionId, ProfileId, TransformationDefinitionId},
    material::MaterialDefinitionReference,
    organism::{FunctionalMachineryClass, InternalResourceType, StructureArchitecture, StructureKind},
    quantity::MaterialQuantityBasis,
    pg_pathway::with_m1_d6_precursor_and_nadph_regeneration_pathways,
    m1_catalog::mreb_reference::MrebProfileBinding,
    profile::{
        CapabilityRequirement, ProfileCatalog, ProfileCatalogError,
        ProfileDefinition, ProfileStructureDeclaration, TransformationDependency,
        TransformationRequirement,
    },
    transformation::{
        TransformationAccountingLocation, TransformationAccountingRule, TransformationAtpSpecification,
        TransformationDefinition, TransformationFunctionalCategory, TransformationInputDisposition,
        TransformationInputPort, TransformationKineticSpecification, TransformationOutputKind,
        TransformationOutputPort,
    },
};

#[derive(Debug, Default)]
pub struct M1FounderProfileInputs {
    /// Transport capabilities other than the canonical FM02 D1 and curated
    /// FM06 PG/FM10 NADPH pathway machinery, each with execution-ready evidence.
    pub transport_capabilities: Vec<CapabilityRealizerDefinition>,
    /// Catalytic capabilities other than the curated FM06 PG and FM10 NADPH
    /// pathway machinery. Their exact transformation definitions must be included in transformations.
    pub catalytic_capabilities: Vec<CatalyticCapabilityDefinition>,
    /// Caller-supplied exact transformation definitions; all are made required
    /// by this M1 profile factory.
    pub transformations: Vec<TransformationDefinition>,
    /// Exact transformation handoffs between the supplied transformations.
    pub transformation_dependencies: Vec<TransformationDependency>,
    /// Exact profile-scoped MreB reference. Its unresolved scaffold fields remain unresolved;
    /// this binding does not assign scaffold abundance or mechanical strength.
    pub mreb_profile_binding: Option<MrebProfileBinding>,
}

#[derive(Debug)]
pub enum M1FounderProfileBuildError {
    MissingMachineryCapability(FunctionalMachineryClass),
    MissingMrebProfileBinding,
    UnexpectedFm02Capability(CapabilityId),
    UnexpectedD1Transformation(TransformationDefinitionId),
    UnexpectedFm06Capability(CapabilityId),
    UnexpectedFm10Capability(CapabilityId),
    CapabilityEvidenceNotExecutionReady(CapabilityId),
    CatalyticEvidenceNotExecutionReady(CapabilityId),
    Profile(ProfileCatalogError),
}

impl std::fmt::Display for M1FounderProfileBuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingMrebProfileBinding => f.write_str("M1 profile requires an exact profile-scoped MreB evidence binding"),
            Self::MissingMachineryCapability(class) =>
                write!(f, "M1 profile requires an evidence-backed capability for {class:?}"),
            Self::UnexpectedFm02Capability(id) =>
                write!(f, "FM02 glucose acquisition is assembled from the canonical passive D1 definition; unexpected additional capability {id}"),
            Self::UnexpectedD1Transformation(id) =>
                write!(f, "D1 glucose uptake transformation {id} is assembled canonically by the M1 profile factory; caller-supplied duplicate is not allowed"),
            Self::UnexpectedFm06Capability(id) =>
                write!(f, "FM06 constituent processing is assembled from the curated PG pathway; unexpected additional capability {id}"),
            Self::UnexpectedFm10Capability(id) =>
                write!(f, "FM10 nucleotide-cofactor supply is assembled from the curated oxidative PPP pathway; unexpected additional capability {id}"),
            Self::CapabilityEvidenceNotExecutionReady(id) =>
                write!(f, "M1 transport capability {id} does not have approved or derived substrate and response-law evidence"),
            Self::CatalyticEvidenceNotExecutionReady(id) =>
                write!(f, "M1 catalytic capability {id} does not have approved or derived reaction evidence"),
            Self::Profile(error) => write!(f, "M1 profile catalog assembly failed: {error}"),
        }
    }
}

impl std::error::Error for M1FounderProfileBuildError {}

impl From<ProfileCatalogError> for M1FounderProfileBuildError {
    fn from(error: ProfileCatalogError) -> Self { Self::Profile(error) }
}

/// Canonical D1 material transfer: free glucose moves from the finite
/// environmental patch stock into the organism's existing R6 pool unchanged.
fn m1_d1_passive_glucose_transformation(profile: &ProfileId) -> TransformationDefinition {
    let glucose = MaterialDefinitionReference::new(
        MaterialDefinitionId::new("material:glucose")
            .expect("canonical M1 glucose material identity"),
        1,
    ).expect("canonical M1 glucose material reference");
    TransformationDefinition::new(
        TransformationDefinitionId::new("mvs.glucose.selective_passive_uptake")
            .expect("canonical M1 D1 transformation identity"),
        1,
        profile.clone(),
        TransformationFunctionalCategory::AcquisitionAndRelease,
        "Move compatible environmental free glucose into R6 by ATP-neutral passive/facilitated transport without chemical conversion.",
        vec![TransformationInputPort::new(
            "environment-glucose",
            TransformationAccountingLocation::EnvironmentalMaterial,
            glucose.clone(),
            MaterialQuantityBasis::AmountOfSubstance,
            true,
            TransformationInputDisposition::Transferred,
        ).expect("canonical M1 D1 environmental input port")],
        vec![TransformationOutputPort::new(
            "r6-glucose",
            TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
            glucose,
            MaterialQuantityBasis::AmountOfSubstance,
            true,
            TransformationOutputKind::TransferredMaterial,
        ).expect("canonical M1 D1 R6 output port")],
        vec![(CapabilityId::new("capability:d1-passive-glucose")
            .expect("canonical M1 D1 capability identity"), 1)],
        TransformationKineticSpecification::EvidenceBoundExtent,
        TransformationAccountingRule::IdentityPreservingTransfer,
        TransformationAtpSpecification::Neutral,
    ).expect("canonical M1 D1 transformation definition")
}

/// Build the single canonical M1 profile catalog entry.
///
/// The caller supplies every non-FM02/FM06/FM10 capability as a typed
/// transport and/or catalytic definition. D1, FM06 and FM10 are supplied by
/// the canonical passive-glucose and curated 15-enzyme/16-transformation
/// PG-precursor plus NADPH-regeneration closures.
/// This establishes profile closure only: it does not
/// create organism machinery instances, genome, material stock, startup ATP,
/// or prove bootstrap feasibility.
pub fn build_m1_founder_profile_catalog(
    catalog_version: CatalogVersionId,
    profile_id: ProfileId,
    profile_version: u32,
    inputs: M1FounderProfileInputs,
) -> Result<ProfileCatalog, M1FounderProfileBuildError> {
    if inputs.mreb_profile_binding.is_none() {
        return Err(M1FounderProfileBuildError::MissingMrebProfileBinding);
    }

    let d1_transformation_id = TransformationDefinitionId::new(
        "mvs.glucose.selective_passive_uptake",
    ).expect("canonical M1 D1 transformation identity");
    if inputs.transformations.iter().any(|definition| definition.id() == &d1_transformation_id) {
        return Err(M1FounderProfileBuildError::UnexpectedD1Transformation(d1_transformation_id));
    }

    for capability in &inputs.transport_capabilities {
        if capability.machinery_class() == FunctionalMachineryClass::Fm02GlucoseAcquisition {
            return Err(M1FounderProfileBuildError::UnexpectedFm02Capability(
                capability.capability_id().clone(),
            ));
        }
        if capability.machinery_class() == FunctionalMachineryClass::Fm06ConstituentProcessing {
            return Err(M1FounderProfileBuildError::UnexpectedFm06Capability(
                capability.capability_id().clone(),
            ));
        }
        if capability.machinery_class() == FunctionalMachineryClass::Fm10NucleotideCofactorSupply {
            return Err(M1FounderProfileBuildError::UnexpectedFm10Capability(
                capability.capability_id().clone(),
            ));
        }
        if !capability.accepted_substrates().is_execution_ready()
            || !capability.response_law().is_execution_ready()
        {
            return Err(M1FounderProfileBuildError::CapabilityEvidenceNotExecutionReady(
                capability.capability_id().clone(),
            ));
        }
    }
    for capability in &inputs.catalytic_capabilities {
        if capability.machinery_class() == FunctionalMachineryClass::Fm06ConstituentProcessing {
            return Err(M1FounderProfileBuildError::UnexpectedFm06Capability(
                capability.capability_id().clone(),
            ));
        }
        if capability.machinery_class() == FunctionalMachineryClass::Fm10NucleotideCofactorSupply {
            return Err(M1FounderProfileBuildError::UnexpectedFm10Capability(
                capability.capability_id().clone(),
            ));
        }
        if !capability.catalyzed_transformations().is_execution_ready() {
            return Err(M1FounderProfileBuildError::CatalyticEvidenceNotExecutionReady(
                capability.capability_id().clone(),
            ));
        }
    }

    for required in M1BaselineRequirements::required_machinery_classes() {
        if *required == FunctionalMachineryClass::Fm02GlucoseAcquisition
            || *required == FunctionalMachineryClass::Fm06ConstituentProcessing
            || *required == FunctionalMachineryClass::Fm10NucleotideCofactorSupply
        {
            continue;
        }
        let has_transport = inputs.transport_capabilities.iter()
            .any(|capability| capability.machinery_class() == *required);
        let has_catalytic = inputs.catalytic_capabilities.iter()
            .any(|capability| capability.machinery_class() == *required);
        if !has_transport && !has_catalytic {
            return Err(M1FounderProfileBuildError::MissingMachineryCapability(*required));
        }
    }

    let d1_capability = m1_d1_passive_glucose_capability(&profile_id);
    let mut requirements = inputs.transport_capabilities.iter().map(|capability|
        CapabilityRequirement::new(
            capability.capability_id().clone(),
            capability.definition_version(),
        )
    ).collect::<Result<Vec<_>, _>>()?;
    requirements.push(CapabilityRequirement::new(
        d1_capability.capability_id().clone(),
        d1_capability.definition_version(),
    )?);
    requirements.extend(inputs.catalytic_capabilities.iter().map(|capability|
        CapabilityRequirement::new(
            capability.capability_id().clone(),
            capability.definition_version(),
        )
    ).collect::<Result<Vec<_>, _>>()?);

    let d1_transformation = m1_d1_passive_glucose_transformation(&profile_id);
    let mut transformations = inputs.transformations;
    transformations.push(d1_transformation);
    let transformation_requirements = transformations.iter().map(|definition|
        TransformationRequirement::new(definition.id().clone(), definition.version())
    ).collect::<Result<Vec<_>, _>>()?;

    let structures = vec![
        ProfileStructureDeclaration::new(
            StructureKind::CytoplasmicMembrane,
            StructureArchitecture::CytoplasmicMembraneBilayer,
        )?,
        ProfileStructureDeclaration::new(
            StructureKind::PeptidoglycanSacculus,
            StructureArchitecture::PeptidoglycanSacculusShell,
        )?,
        ProfileStructureDeclaration::new(
            StructureKind::InternalAssembly,
            StructureArchitecture::MreBLikeCorticalFilamentNetwork,
        )?,
    ];

    let mut transport_capabilities = inputs.transport_capabilities;
    transport_capabilities.push(d1_capability);
    let profile = ProfileDefinition::new(
        profile_id,
        profile_version,
        transport_capabilities,
    )?
    .with_catalytic_capabilities(inputs.catalytic_capabilities)?
    .with_required_capabilities(requirements)?
    .with_required_machinery_classes(
        M1BaselineRequirements::required_machinery_classes().to_vec(),
    )?
    .with_structure_declarations(structures)?
    .with_mreb_profile_binding(inputs.mreb_profile_binding.expect("validated above"))?
    .with_transformations(transformations)?
    .with_required_transformations(transformation_requirements)?
    .with_required_transformation_dependencies(inputs.transformation_dependencies)?;

    let profile = with_m1_d6_precursor_and_nadph_regeneration_pathways(profile)?;
    Ok(ProfileCatalog::new(catalog_version, vec![profile])?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        capability::{
            CapabilitySubstrateReference, EvidenceValue, TransportResponseLawReference,
        },
        configuration::{ParameterProvenance, ParameterStatus},
        identity::MaterialDefinitionId,
        m1_catalog::mreb_reference::{EcoliK12MrebProfileReference, MrebProfileBinding},
    };

    fn capability(
        profile_id: &ProfileId,
        index: usize,
        class: FunctionalMachineryClass,
    ) -> CapabilityRealizerDefinition {
        let id = CapabilityId::new(format!("capability:test.m1.non-pg-{index}")).unwrap();
        let substrate_provenance = ParameterProvenance::new(
            "material identity",
            "test fixture only",
            "Exercises profile assembly; it is not a production biological assignment.",
            profile_id.clone(),
        ).unwrap();
        let substrates = EvidenceValue::new(
            ParameterStatus::Approved,
            Some(vec![CapabilitySubstrateReference::new(
                MaterialDefinitionId::new(format!("material:test.substrate-{index}")).unwrap(),
                1,
            ).unwrap()]),
            substrate_provenance,
            profile_id,
        ).unwrap();
        let law_provenance = ParameterProvenance::new(
            "response law",
            "test fixture only",
            "Exercises profile assembly; it is not an executable production transport law.",
            profile_id.clone(),
        ).unwrap();
        let law = EvidenceValue::new(
            ParameterStatus::Approved,
            Some(TransportResponseLawReference::new(
                format!("law:test.m1.non-pg-{index}"),
                1,
                "test-only domain",
            ).unwrap()),
            law_provenance,
            profile_id,
        ).unwrap();
        CapabilityRealizerDefinition::new(
            id, 1, profile_id.clone(), class, substrates, law,
        ).unwrap()
    }

    #[test]
    fn canonical_profile_factory_fails_closed_when_mreb_binding_is_missing() {
        let result = build_m1_founder_profile_catalog(
            CatalogVersionId::new("catalog:test:m1-profile").unwrap(),
            ProfileId::new("profile:test:m1-founder").unwrap(),
            1,
            M1FounderProfileInputs::default(),
        );
        assert!(matches!(result, Err(M1FounderProfileBuildError::MissingMrebProfileBinding)));
    }

    #[test]
    fn canonical_profile_factory_fails_closed_on_missing_non_pg_machinery() {
        let result = build_m1_founder_profile_catalog(
            CatalogVersionId::new("catalog:test:m1-profile").unwrap(),
            ProfileId::new("profile:test:m1-founder").unwrap(),
            1,
            M1FounderProfileInputs {
                mreb_profile_binding: Some(MrebProfileBinding::new(
                    ProfileId::new("profile:test:m1-founder").unwrap(),
                    1,
                    EcoliK12MrebProfileReference::slow_growth_founder_reference(),
                ).unwrap()),
                ..M1FounderProfileInputs::default()
            },
        );
        assert!(matches!(
            result,
            Err(M1FounderProfileBuildError::MissingMachineryCapability(
                FunctionalMachineryClass::Fm01BoundaryPassiveExchange
            ))
        ));
    }

    #[test]
    fn canonical_profile_factory_composes_exact_founder_structure_and_pg_pathway_closure() {
        let profile_id = ProfileId::new("profile:test:m1-founder").unwrap();
        let transport_capabilities = M1BaselineRequirements::required_machinery_classes().iter()
            .copied()
            .filter(|class| *class != FunctionalMachineryClass::Fm02GlucoseAcquisition
                && *class != FunctionalMachineryClass::Fm06ConstituentProcessing
                && *class != FunctionalMachineryClass::Fm10NucleotideCofactorSupply)
            .enumerate()
            .map(|(index, class)| capability(&profile_id, index, class))
            .collect();

        let catalog = build_m1_founder_profile_catalog(
            CatalogVersionId::new("catalog:test:m1-profile").unwrap(),
            profile_id.clone(),
            1,
            M1FounderProfileInputs {
                transport_capabilities,
                mreb_profile_binding: Some(MrebProfileBinding::new(
                    profile_id.clone(), 1, EcoliK12MrebProfileReference::slow_growth_founder_reference(),
                ).unwrap()),
                ..M1FounderProfileInputs::default()
            },
        ).unwrap();
        let profile = catalog.resolve_profile(&profile_id, 1).unwrap();

        assert_eq!(
            profile.required_machinery_classes(),
            M1BaselineRequirements::required_machinery_classes(),
        );
        assert_eq!(profile.structure_declarations().len(), 3);
        assert_eq!(profile.catalytic_capabilities().len(), 15);
        assert_eq!(profile.required_transformations().len(), 16);
        assert_eq!(profile.required_capabilities().len(), 25);
        let mreb = profile.mreb_profile_binding().expect("exact MreB profile binding");
        let reference = mreb.resolve_exact(&profile_id, 1).unwrap();
        assert_eq!(reference.total_pool().molecules_per_cell(), 17_000);
        assert_eq!(reference.scaffold_fraction(), None);
        assert!(!reference.mechanical_geometry_is_resolved());
    }
    #[test]
    fn canonical_profile_factory_rejects_caller_supplied_fm02_d1_capability() {
        let profile_id = ProfileId::new("profile:test:m1-founder").unwrap();
        let result = build_m1_founder_profile_catalog(
            CatalogVersionId::new("catalog:test:m1-profile").unwrap(),
            profile_id.clone(),
            1,
            M1FounderProfileInputs {
                transport_capabilities: vec![
                    m1_d1_passive_glucose_capability(&profile_id),
                ],
                mreb_profile_binding: Some(MrebProfileBinding::new(
                    profile_id, 1,
                    EcoliK12MrebProfileReference::slow_growth_founder_reference(),
                ).unwrap()),
                ..M1FounderProfileInputs::default()
            },
        );

        assert!(matches!(
            result,
            Err(M1FounderProfileBuildError::UnexpectedFm02Capability(_))
        ));
    }

    #[test]
    fn canonical_profile_factory_rejects_caller_supplied_d1_transformation() {
        let profile_id = ProfileId::new("profile:test:m1-founder").unwrap();
        let result = build_m1_founder_profile_catalog(
            CatalogVersionId::new("catalog:test:m1-profile").unwrap(),
            profile_id.clone(),
            1,
            M1FounderProfileInputs {
                transformations: vec![
                    m1_d1_passive_glucose_transformation(&profile_id),
                ],
                mreb_profile_binding: Some(MrebProfileBinding::new(
                    profile_id, 1,
                    EcoliK12MrebProfileReference::slow_growth_founder_reference(),
                ).unwrap()),
                ..M1FounderProfileInputs::default()
            },
        );

        assert!(matches!(
            result,
            Err(M1FounderProfileBuildError::UnexpectedD1Transformation(_))
        ));
    }

}
