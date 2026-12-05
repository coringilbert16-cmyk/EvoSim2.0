//! Founder-to-profile-catalog compatibility validation.
//!
//! This is a pre-publication validation gate. It checks the selected founder
//! profile against the exact pinned profile version and verifies every typed
//! capability instance resolves to the exact definition version in that
//! profile. It does not publish or mutate founder/runtime state.

use crate::{
    founder::FounderSeedEnvelope,
    identity::CatalogVersionId,
    profile::ProfileCatalog,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FounderProfileError {
    ProfileCatalogNotRetained,
    ProfileVersionNotPinned,
    CatalogVersionMismatch,
    ProfileVersionNotFound,
    EnvelopeProfileMismatch,
    MissingGenomeProfileBinding,
    GenomeProfileMismatch,
    CapabilityInstanceProfileMismatch,
    CapabilityDefinitionNotFound,
    RequiredCapabilityMissing,
    RequiredMachineryClassMissing,
}

impl std::fmt::Display for FounderProfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ProfileCatalogNotRetained => f.write_str("run does not retain a profile catalog"),
            Self::ProfileVersionNotPinned => f.write_str("run configuration has no explicit profile version pin"),
            Self::CatalogVersionMismatch => f.write_str("profile catalog version does not match the run's pinned catalog version"),
            Self::ProfileVersionNotFound => f.write_str("selected profile ID/version is absent from the pinned profile catalog"),
            Self::EnvelopeProfileMismatch => f.write_str("founder seed envelope profile does not match the resolved catalog profile"),
            Self::MissingGenomeProfileBinding => f.write_str("founder has no explicit genome/profile binding"),
            Self::GenomeProfileMismatch => f.write_str("founder genome/profile binding does not match the resolved catalog profile"),
            Self::CapabilityInstanceProfileMismatch => f.write_str("founder capability instance is scoped to a different profile"),
            Self::CapabilityDefinitionNotFound => f.write_str("founder capability instance definition/version is absent from the resolved profile"),
            Self::RequiredCapabilityMissing => f.write_str("founder is missing a capability definition required by the resolved profile"),\n            Self::RequiredMachineryClassMissing => f.write_str("founder is missing a machinery class required by the resolved profile"),
        }
    }
}

impl std::error::Error for FounderProfileError {}

/// Validate a founder seed envelope against an exact profile version in the
/// run's pinned profile catalog. No fallback to another version is permitted.
pub fn validate_founder_profile(
    envelope: &FounderSeedEnvelope,
    catalog: &ProfileCatalog,
    expected_catalog_version: &CatalogVersionId,
    profile_version: u32,
) -> Result<(), FounderProfileError> {
    if catalog.catalog_version() != expected_catalog_version {
        return Err(FounderProfileError::CatalogVersionMismatch);
    }
    let profile = catalog
        .resolve_profile(envelope.profile_id(), profile_version)
        .ok_or(FounderProfileError::ProfileVersionNotFound)?;

    if envelope.profile_id() != profile.id() {
        return Err(FounderProfileError::EnvelopeProfileMismatch);
    }

    let genome_binding = envelope
        .organism()
        .information()
        .profile_binding()
        .ok_or(FounderProfileError::MissingGenomeProfileBinding)?;
    if genome_binding.profile_id() != profile.id() {
        return Err(FounderProfileError::GenomeProfileMismatch);
    }

    let instances = envelope.organism().machinery().capability_instances();
    for instance in instances {
        if instance.profile_id() != profile.id() {
            return Err(FounderProfileError::CapabilityInstanceProfileMismatch);
        }
        if profile
            .resolve_capability(instance.capability_id(), instance.definition_version())
            .is_none()
        {
            return Err(FounderProfileError::CapabilityDefinitionNotFound);
        }
    }

    for required_class in profile.required_machinery_classes() {\n        let class_present = match envelope.organism().machinery().contents() {\n            crate::organism::FunctionalMachineryContents::Present(realizers) =>\n                realizers.iter().any(|realizer| realizer.class() == *required_class),\n            crate::organism::FunctionalMachineryContents::Unresolved => false,\n        };\n        if !class_present {\n            return Err(FounderProfileError::RequiredMachineryClassMissing);\n        }\n    }\n\n    for required in profile.required_capabilities() {
        if !instances.iter().any(|instance| {
            instance.capability_id() == required.capability_id()
                && instance.definition_version() == required.definition_version()
                && instance.profile_id() == profile.id()
        }) {
            return Err(FounderProfileError::RequiredCapabilityMissing);
        }
    }

    Ok(())
}
