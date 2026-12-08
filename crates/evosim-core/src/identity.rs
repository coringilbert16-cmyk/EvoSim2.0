//! Opaque, strongly typed persistent identifiers.
//!
//! Identifier allocation and global uniqueness are owned by the domain that
//! creates an entity. These wrappers validate representation only; they do
//! not infer identity from an ID's contents or generate IDs themselves.
//! Architectural traceability: EVO-SW-001. See
//! `docs/DECISION-STATUS-REGISTER.md`.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidId;

impl fmt::Display for InvalidId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("identifier must not be empty or contain only whitespace")
    }
}

impl std::error::Error for InvalidId {}

macro_rules! define_id {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Result<Self, InvalidId> {
                let value = value.into();
                if value.trim().is_empty() {
                    return Err(InvalidId);
                }
                Ok(Self(value))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $name {
            type Error = InvalidId;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                Self::new(value)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

define_id!(RunId);
define_id!(ConfigurationId);
define_id!(ConfigurationVersionId);
define_id!(WorldId);
define_id!(PatchId);
define_id!(OrganismId);
define_id!(GenomeId);
define_id!(GenomeVersionId);
define_id!(CapabilityId);
define_id!(StructureId);
define_id!(CompartmentId);
define_id!(MaterialDefinitionId);
define_id!(EnergySourceDefinitionId);
define_id!(TransformationDefinitionId);
define_id!(ProcessDefinitionId);
define_id!(ProcessInstanceId);
define_id!(ProcessExecutionId);
define_id!(ExecutionAttemptId);
define_id!(OperationRequestId);
define_id!(OperationExecutionId);
define_id!(SnapshotId);
define_id!(RequestId);
define_id!(EvaluationId);
define_id!(TransactionId);
define_id!(EventId);
define_id!(CheckpointId);
define_id!(PopulationId);
define_id!(PopulationMembershipId);
define_id!(ModelVersionId);
define_id!(CatalogVersionId);
define_id!(BoundaryDefinitionId);
define_id!(ParameterId);
define_id!(ProfileId);

/// Version of a persisted or exchanged schema, distinct from entity,
/// model/catalog, and engine package versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SchemaVersion(u32);

impl SchemaVersion {
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    pub const fn value(self) -> u32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_reject_empty_and_whitespace_values() {
        assert!(RunId::new("").is_err());
        assert!(RunId::new("  \t ").is_err());
    }

    #[test]
    fn every_persistent_identifier_domain_rejects_blank_values() {
        macro_rules! assert_blank_rejected {
            ($($identifier:ident),+ $(,)?) => {
                $(
                    assert!($identifier::new("").is_err());
                    assert!($identifier::new(" \t\n ").is_err());
                )+
            };
        }

        assert_blank_rejected!(
            RunId,
            ConfigurationId,
            ConfigurationVersionId,
            WorldId,
            PatchId,
            OrganismId,
            GenomeId,
            GenomeVersionId,
            CapabilityId,
            StructureId,
            CompartmentId,
            MaterialDefinitionId,
            EnergySourceDefinitionId,
            TransformationDefinitionId,
            ProcessDefinitionId,
            ProcessInstanceId,
            ProcessExecutionId,
            ExecutionAttemptId,
            OperationRequestId,
            OperationExecutionId,
            SnapshotId,
            RequestId,
            EvaluationId,
            TransactionId,
            EventId,
            CheckpointId,
            PopulationId,
            PopulationMembershipId,
            ModelVersionId,
            CatalogVersionId,
            BoundaryDefinitionId,
            ParameterId,
            ProfileId,
        );
    }

    #[test]
    fn identifiers_preserve_nonblank_opaque_values_without_normalizing_them() {
        let id = PatchId::new(" patch:alpha/01 ").unwrap();
        assert_eq!(id.as_str(), " patch:alpha/01 ");
    }

    #[test]
    fn identifiers_preserve_opaque_contents() {
        let id = OrganismId::new("org:alpha/0007").unwrap();
        assert_eq!(id.as_str(), "org:alpha/0007");
        assert_eq!(id.to_string(), "org:alpha/0007");
    }

    #[test]
    fn different_id_domains_are_distinct_types() {
        fn accepts_run_id(_: RunId) {}
        accepts_run_id(RunId::new("run-1").unwrap());
        let patch = PatchId::new("patch-1").unwrap();
        assert_eq!(patch.as_str(), "patch-1");
    }

    #[test]
    fn schema_version_is_not_an_entity_identifier() {
        let version = SchemaVersion::new(3);
        assert_eq!(version.value(), 3);
    }
}
