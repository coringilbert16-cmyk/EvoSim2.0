//! Canonical M1 founder profile assembly.
//!
//! The factory composes the already-curated PG precursor pathway and the
//! approved founder structure/machinery requirements. Non-PG capabilities are
//! supplied by the caller as exact, profile-scoped, execution-ready definitions;
//! this module never invents transport laws, substrates, or machinery identity.

use crate::{
    capability::{CapabilityRealizerDefinition},
    founder::M1BaselineRequirements,
    identity::{CapabilityId, CatalogVersionId, ProfileId},
    organism::{FunctionalMachineryClass, StructureArchitecture, StructureKind},
    pg_pathway::with_m1_pg_precursor_pathways,
    profile::{
        CapabilityRequirement, ProfileCatalog, ProfileCatalogError,
        ProfileDefinition, ProfileStructureDeclaration,
    },
};

#[derive(Debug)]
pub enum M1FounderProfileBuildError {
    MissingMachineryCapability(FunctionalMachineryClass),
    UnexpectedFm06TransportCapability(CapabilityId),
    CapabilityEvidenceNotExecutionReady(CapabilityId),
    Profile(ProfileCatalogError),
}

impl std::fmt::Display for M1FounderProfileBuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingMachineryCapability(class) =>
                write!(f, "M1 profile requires an evidence-backed capability for {class:?}"),
            Self::UnexpectedFm06TransportCapability(id) =>
                write!(f, "FM06 constituent processing is assembled from the curated catalytic pathway; unexpected transport capability {id}"),
            Self::CapabilityEvidenceNotExecutionReady(id) =>
                write!(f, "M1 capability {id} does not have approved or derived substrate and response-law evidence"),
            Self::Profile(error) => write!(f, "M1 profile catalog assembly failed: {error}"),
        }
    }
}

impl std::error::Error for M1FounderProfileBuildError {}

impl From<ProfileCatalogError> for M1FounderProfileBuildError {
    fn from(error: ProfileCatalogError) -> Self { Self::Profile(error) }
}

/// Build the single canonical M1 profile catalog entry.
///
/// The caller must supply every non-FM06 capability as a complete typed
/// definition. FM06 is populated by the curated 11-enzyme/12-transformation PG
/// precursor pathway. This function establishes profile closure only: it does
/// not create organism machinery instances, genome, material stock, startup
/// ATP, or prove bootstrap feasibility.
pub fn build_m1_founder_profile_catalog(
    catalog_version: CatalogVersionId,
    profile_id: ProfileId,
    profile_version: u32,
    non_pg_capabilities: Vec<CapabilityRealizerDefinition>,
) -> Result<ProfileCatalog, M1FounderProfileBuildError> {
    for capability in &non_pg_capabilities {
        if capability.machinery_class() == FunctionalMachineryClass::Fm06ConstituentProcessing {
            return Err(M1FounderProfileBuildError::UnexpectedFm06TransportCapability(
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

    for required in M1BaselineRequirements::required_machinery_classes() {
        if *required == FunctionalMachineryClass::Fm06ConstituentProcessing {
            continue;
        }
        if !non_pg_capabilities.iter().any(|capability|
            capability.machinery_class() == *required
        ) {
            return Err(M1FounderProfileBuildError::MissingMachineryCapability(*required));
        }
    }

    let requirements = non_pg_capabilities.iter().map(|capability|
        CapabilityRequirement::new(
            capability.capability_id().clone(),
            capability.definition_version(),
        )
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

    let profile = ProfileDefinition::new(
        profile_id,
        profile_version,
        non_pg_capabilities,
    )?
    .with_required_capabilities(requirements)?
    .with_required_machinery_classes(
        M1BaselineRequirements::required_machinery_classes().to_vec(),
    )?
    .with_structure_declarations(structures)?;

    let profile = with_m1_pg_precursor_pathways(profile)?;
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
    fn canonical_profile_factory_fails_closed_on_missing_non_pg_machinery() {
        let result = build_m1_founder_profile_catalog(
            CatalogVersionId::new("catalog:test:m1-profile").unwrap(),
            ProfileId::new("profile:test:m1-founder").unwrap(),
            1,
            Vec::new(),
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
        let non_pg = M1BaselineRequirements::required_machinery_classes().iter()
            .copied()
            .filter(|class| *class != FunctionalMachineryClass::Fm06ConstituentProcessing)
            .enumerate()
            .map(|(index, class)| capability(&profile_id, index, class))
            .collect();

        let catalog = build_m1_founder_profile_catalog(
            CatalogVersionId::new("catalog:test:m1-profile").unwrap(),
            profile_id.clone(),
            1,
            non_pg,
        ).unwrap();
        let profile = catalog.resolve_profile(&profile_id, 1).unwrap();

        assert_eq!(
            profile.required_machinery_classes(),
            M1BaselineRequirements::required_machinery_classes(),
        );
        assert_eq!(profile.structure_declarations().len(), 3);
        assert_eq!(profile.catalytic_capabilities().len(), 11);
        assert_eq!(profile.required_transformations().len(), 12);
        assert_eq!(profile.required_capabilities().len(), 22);
    }
}
