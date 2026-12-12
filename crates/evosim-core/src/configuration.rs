//! Immutable configuration provenance and parameter-status contracts.
//!
//! This layer records which approved model/catalog/schema and environment
//! configuration a run uses. It does not assign defaults to unresolved values
//! or provide a persistence/serialization format.
//! Scientific traceability: EVO-CONFIG-001, EVO-WORLD-001, EVO-MAT-001,
//! EVO-ENER-001 and EVO-ENV-001. Environmental energy-source fields remain
//! an open schema item; no source-specific defaults are introduced here.
//! See `docs/DECISION-STATUS-REGISTER.md`.

use crate::{
    environment::{EnvironmentalConditions, PatchPhaseVolumes, World},
    identity::{
        CatalogVersionId, ConfigurationId, ConfigurationVersionId, MaterialDefinitionId,
        ModelVersionId, ParameterId, PatchId, ProfileId, RunId, SchemaVersion,
    },
    material::{MaterialCatalog, MaterialInventoryEntry},
    quantity::{MaterialQuantity, MaterialQuantityBasis, MaterialQuantityInterval, UnitTagged},
};
use std::{collections::HashSet, fmt};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterStatus {
    Approved,
    Derived,
    Provisional,
    Unresolved,
}

/// Approved families for generating initial patch-local material allocations.
///
/// This classifies configuration-time recipe intent only. It does not define
/// recipe parameters, spatial equations, stochastic distributions, allocation
/// algorithms, or runtime environmental transport laws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaterialDistributionRecipeFamily {
    /// Allocate the selected material evenly across the recipe's selected patches.
    Uniform,
    /// Generate a gradual spatial variation; the gradient law remains profile-defined.
    SpatialGradient,
    /// Place material in selected patches or regions.
    LocalizedDeposit,
    /// Specify material quantities explicitly for individual patches.
    ExplicitPatchAllocation,
    /// Generate a randomized allocation with reproducibility controlled by a seed.
    SeededStochastic,
}

impl MaterialDistributionRecipeFamily {
    /// Stable, human-readable family key for configuration and GUI clients.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Uniform => "uniform",
            Self::SpatialGradient => "spatial_gradient",
            Self::LocalizedDeposit => "localized_deposit",
            Self::ExplicitPatchAllocation => "explicit_patch_allocation",
            Self::SeededStochastic => "seeded_stochastic",
        }
    }
}

/// A configuration may select multiple initial material-distribution recipe
/// families for the same material allocation.
///
/// The stored sequence contains recipe-family layers. Additive layering is
/// established: each layer contributes to the combined distribution, and
/// contributions accumulate rather than replacing or taking precedence over
/// earlier contributions. Stored sequence order is for configuration/provenance
/// and does not imply evaluation precedence. This type does not execute layers
/// or define contribution formulas, quantity reconciliation, total constraints,
/// blending, or family-specific algorithms. Those details require contracts.
/// Repeated families are retained rather than silently deduplicated because
/// distinct configured instances may carry different parameters.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MaterialDistributionRecipePlan {
    families: Vec<MaterialDistributionRecipeFamily>,
}

impl MaterialDistributionRecipePlan {
    /// Records the ordered recipe-family layers without executing them or
    /// assigning an operation to any layer.
    pub fn new(families: Vec<MaterialDistributionRecipeFamily>) -> Self {
        Self { families }
    }

    /// Returns the recipe-family layers in their stored configuration order.
    pub fn layers(&self) -> &[MaterialDistributionRecipeFamily] {
        &self.families
    }
}

/// Provenance and dimensional metadata for one typed configuration parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParameterProvenance {
    unit_symbol: String,
    source: String,
    rationale: String,
    profile_scope: ProfileId,
}

impl ParameterProvenance {
    pub fn new(
        unit_symbol: impl Into<String>,
        source: impl Into<String>,
        rationale: impl Into<String>,
        profile_scope: ProfileId,
    ) -> Result<Self, ConfigurationError> {
        let unit_symbol = unit_symbol.into();
        let source = source.into();
        let rationale = rationale.into();
        if unit_symbol.trim().is_empty() {
            return Err(ConfigurationError::EmptyUnit);
        }
        if source.trim().is_empty() {
            return Err(ConfigurationError::EmptySource);
        }
        if rationale.trim().is_empty() {
            return Err(ConfigurationError::EmptyRationale);
        }
        Ok(Self {
            unit_symbol,
            source,
            rationale,
            profile_scope,
        })
    }

    pub fn unit_symbol(&self) -> &str {
        &self.unit_symbol
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn rationale(&self) -> &str {
        &self.rationale
    }

    pub fn profile_scope(&self) -> &ProfileId {
        &self.profile_scope
    }
}

/// A parameter retains its approval state and provenance even when its value
/// is unresolved. Resolved statuses require a value; Unresolved forbids one.
#[derive(Debug, Clone, PartialEq)]
pub struct ConfigurationParameter<T> {
    id: ParameterId,
    status: ParameterStatus,
    value: Option<T>,
    provenance: ParameterProvenance,
    required: bool,
}

impl<T> ConfigurationParameter<T> {
    pub fn new(
        id: ParameterId,
        status: ParameterStatus,
        value: Option<T>,
        provenance: ParameterProvenance,
        required: bool,
    ) -> Result<Self, ConfigurationError>
    where
        T: UnitTagged,
    {
        if provenance.unit_symbol() != T::UNIT_SYMBOL {
            return Err(ConfigurationError::UnitValueMismatch {
                declared: provenance.unit_symbol().to_owned(),
                value: T::UNIT_SYMBOL.to_owned(),
            });
        }
        match (status, value.is_some()) {
            (ParameterStatus::Unresolved, true) => {
                return Err(ConfigurationError::UnresolvedParameterHasValue);
            }
            (ParameterStatus::Unresolved, false) => {}
            (_, false) => return Err(ConfigurationError::ResolvedParameterMissingValue),
            (_, true) => {}
        }
        Ok(Self {
            id,
            status,
            value,
            provenance,
            required,
        })
    }

    pub fn id(&self) -> &ParameterId {
        &self.id
    }

    pub const fn status(&self) -> ParameterStatus {
        self.status
    }

    pub fn value(&self) -> Option<&T> {
        self.value.as_ref()
    }

    pub fn provenance(&self) -> &ParameterProvenance {
        &self.provenance
    }

    pub const fn is_required(&self) -> bool {
        self.required
    }

    pub fn validate_for_run(&self) -> Result<(), ConfigurationError> {
        if self.required && self.status == ParameterStatus::Unresolved {
            return Err(ConfigurationError::UnresolvedRequiredParameter(
                self.id.clone(),
            ));
        }
        Ok(())
    }
}

/// Environmental field whose initial value is stored by the patch while
/// its configuration status/provenance is retained by the immutable config.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PatchConditionField {
    Temperature,
    Ph,
    Pressure,
}

impl PatchConditionField {
    pub const fn unit_symbol(self) -> &'static str {
        match self {
            Self::Temperature => "K",
            Self::Ph => "1",
            Self::Pressure => "Pa",
        }
    }

    fn has_value(self, conditions: EnvironmentalConditions) -> bool {
        match self {
            Self::Temperature => true,
            Self::Ph => true,
            Self::Pressure => conditions.pressure().is_some(),
        }
    }
}

/// Status and provenance for one patch-local environmental condition.
///
/// The numeric value remains owned by the patch's EnvironmentalConditions;
/// this record deliberately stores no duplicate value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchConditionMetadata {
    patch_id: PatchId,
    field: PatchConditionField,
    status: ParameterStatus,
    provenance: ParameterProvenance,
    required: bool,
}

impl PatchConditionMetadata {
    pub fn new(
        patch_id: PatchId,
        field: PatchConditionField,
        status: ParameterStatus,
        provenance: ParameterProvenance,
        required: bool,
    ) -> Result<Self, ConfigurationError> {
        if provenance.unit_symbol() != field.unit_symbol() {
            return Err(ConfigurationError::UnitValueMismatch {
                declared: provenance.unit_symbol().to_owned(),
                value: field.unit_symbol().to_owned(),
            });
        }
        Ok(Self {
            patch_id,
            field,
            status,
            provenance,
            required,
        })
    }

    pub fn patch_id(&self) -> &PatchId {
        &self.patch_id
    }

    pub const fn field(&self) -> PatchConditionField {
        self.field
    }

    pub const fn status(&self) -> ParameterStatus {
        self.status
    }

    pub fn provenance(&self) -> &ParameterProvenance {
        &self.provenance
    }

    pub const fn is_required(&self) -> bool {
        self.required
    }

    fn validate_against(
        &self,
        conditions: EnvironmentalConditions,
    ) -> Result<(), ConfigurationError> {
        let has_value = self.field.has_value(conditions);
        match (self.status, has_value) {
            (ParameterStatus::Unresolved, true)
            | (
                ParameterStatus::Approved | ParameterStatus::Derived | ParameterStatus::Provisional,
                false,
            ) => Err(ConfigurationError::PatchConditionStatusValueMismatch {
                patch_id: self.patch_id.clone(),
                field: self.field,
            }),
            (ParameterStatus::Unresolved, false) if self.required => {
                Err(ConfigurationError::UnresolvedRequiredPatchCondition {
                    patch_id: self.patch_id.clone(),
                    field: self.field,
                })
            }
            _ => Ok(()),
        }
    }
}

/// Phase-volume component whose status/provenance is recorded separately from
/// the optional resolved values owned by each patch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PatchPhaseVolumeField {
    Aqueous,
    MineralSolid,
    OrganicParticles,
    OtherOccupied,
    UnoccupiedNonLiquid,
}

impl PatchPhaseVolumeField {
    pub const fn unit_symbol(self) -> &'static str {
        "m^3"
    }

    fn has_value(self, volumes: Option<&PatchPhaseVolumes>) -> bool {
        match (self, volumes) {
            (
                Self::Aqueous | Self::MineralSolid | Self::OrganicParticles | Self::OtherOccupied,
                Some(_),
            ) => true,
            (Self::UnoccupiedNonLiquid, Some(volumes)) => volumes.unoccupied_non_liquid().is_some(),
            _ => false,
        }
    }
}

/// Status/provenance for one patch-local phase-volume component. This sidecar
/// never duplicates the volume value and does not decide profile requiredness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchPhaseVolumeMetadata {
    patch_id: PatchId,
    field: PatchPhaseVolumeField,
    status: ParameterStatus,
    provenance: ParameterProvenance,
    required: bool,
}

impl PatchPhaseVolumeMetadata {
    pub fn new(
        patch_id: PatchId,
        field: PatchPhaseVolumeField,
        status: ParameterStatus,
        provenance: ParameterProvenance,
        required: bool,
    ) -> Result<Self, ConfigurationError> {
        if provenance.unit_symbol() != field.unit_symbol() {
            return Err(ConfigurationError::UnitValueMismatch {
                declared: provenance.unit_symbol().to_owned(),
                value: field.unit_symbol().to_owned(),
            });
        }
        Ok(Self {
            patch_id,
            field,
            status,
            provenance,
            required,
        })
    }

    pub fn patch_id(&self) -> &PatchId {
        &self.patch_id
    }
    pub const fn field(&self) -> PatchPhaseVolumeField {
        self.field
    }
    pub const fn status(&self) -> ParameterStatus {
        self.status
    }
    pub fn provenance(&self) -> &ParameterProvenance {
        &self.provenance
    }
    pub const fn is_required(&self) -> bool {
        self.required
    }

    fn validate_against(
        &self,
        volumes: Option<&PatchPhaseVolumes>,
    ) -> Result<(), ConfigurationError> {
        let has_value = self.field.has_value(volumes);
        match (self.status, has_value) {
            (ParameterStatus::Unresolved, true)
            | (
                ParameterStatus::Approved | ParameterStatus::Derived | ParameterStatus::Provisional,
                false,
            ) => Err(ConfigurationError::PatchPhaseVolumeStatusValueMismatch {
                patch_id: self.patch_id.clone(),
                field: self.field,
            }),
            (ParameterStatus::Unresolved, false) if self.required => {
                Err(ConfigurationError::UnresolvedRequiredPatchPhaseVolume {
                    patch_id: self.patch_id.clone(),
                    field: self.field,
                })
            }
            _ => Ok(()),
        }
    }
}

/// State of one profile-admitted patch/material inventory field.
/// Present includes an explicit zero quantity; absence and unresolved are
/// separate configuration states and neither is converted to zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialInventoryState {
    Present,
    ExplicitlyAbsent,
    Unresolved,
}

/// Classification of a material's source or accounting role in a profile.
/// This does not imply that an inventory exists or is biologically accessible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialSourceClass {
    EnvironmentalStock,
    FounderSeededPool,
    InternalProductionCandidate,
    RetainedCatalyticCofactor,
    AqueousSolvent,
    ReactionProductOrCoproduct,
    Unresolved,
}

/// Status and provenance for one profile-admitted patch/material inventory
/// field. The actual quantity remains owned by the patch inventory entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchMaterialInventoryMetadata {
    patch_id: PatchId,
    material_id: MaterialDefinitionId,
    material_version: u32,
    quantity_basis: MaterialQuantityBasis,
    source_class: MaterialSourceClass,
    state: MaterialInventoryState,
    status: ParameterStatus,
    provenance: ParameterProvenance,
    required: bool,
}

/// Constructor input for one patch/material inventory metadata record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchMaterialInventoryMetadataInput {
    pub patch_id: PatchId,
    pub material_id: MaterialDefinitionId,
    pub material_version: u32,
    pub quantity_basis: MaterialQuantityBasis,
    pub source_class: MaterialSourceClass,
    pub state: MaterialInventoryState,
    pub status: ParameterStatus,
    pub provenance: ParameterProvenance,
    pub required: bool,
}

impl PatchMaterialInventoryMetadata {
    pub fn new(input: PatchMaterialInventoryMetadataInput) -> Result<Self, ConfigurationError> {
        let PatchMaterialInventoryMetadataInput {
            patch_id,
            material_id,
            material_version,
            quantity_basis,
            source_class,
            state,
            status,
            provenance,
            required,
        } = input;
        if material_version == 0 {
            return Err(ConfigurationError::ZeroMaterialVersion);
        }
        let expected_unit = match quantity_basis {
            MaterialQuantityBasis::AmountOfSubstance => "mol",
            MaterialQuantityBasis::Mass => "kg",
            MaterialQuantityBasis::Count => "count",
        };
        if provenance.unit_symbol() != expected_unit {
            return Err(ConfigurationError::UnitValueMismatch {
                declared: provenance.unit_symbol().to_owned(),
                value: expected_unit.to_owned(),
            });
        }
        match (state, status) {
            (MaterialInventoryState::Unresolved, ParameterStatus::Unresolved)
            | (
                MaterialInventoryState::Present | MaterialInventoryState::ExplicitlyAbsent,
                ParameterStatus::Approved | ParameterStatus::Derived | ParameterStatus::Provisional,
            ) => {}
            _ => return Err(ConfigurationError::PatchMaterialInventoryStateStatusMismatch),
        }
        Ok(Self {
            patch_id,
            material_id,
            material_version,
            quantity_basis,
            source_class,
            state,
            status,
            provenance,
            required,
        })
    }

    pub fn patch_id(&self) -> &PatchId {
        &self.patch_id
    }

    pub fn material_id(&self) -> &MaterialDefinitionId {
        &self.material_id
    }

    pub const fn material_version(&self) -> u32 {
        self.material_version
    }

    pub const fn quantity_basis(&self) -> MaterialQuantityBasis {
        self.quantity_basis
    }

    pub const fn source_class(&self) -> MaterialSourceClass {
        self.source_class
    }

    pub const fn state(&self) -> MaterialInventoryState {
        self.state
    }

    pub const fn status(&self) -> ParameterStatus {
        self.status
    }

    pub fn provenance(&self) -> &ParameterProvenance {
        &self.provenance
    }

    pub const fn is_required(&self) -> bool {
        self.required
    }

    fn validate_against(
        &self,
        inventory: &[MaterialInventoryEntry],
    ) -> Result<(), ConfigurationError> {
        let entry = inventory.iter().find(|entry| {
            entry.material_id() == &self.material_id
                && entry.material_version() == self.material_version
        });
        match (self.state, entry) {
            (MaterialInventoryState::Present, Some(entry))
                if entry.quantity().basis() == self.quantity_basis => Ok(()),
            (MaterialInventoryState::ExplicitlyAbsent | MaterialInventoryState::Unresolved, None) => {
                if self.state == MaterialInventoryState::Unresolved && self.required {
                    Err(ConfigurationError::UnresolvedRequiredPatchMaterialInventory {
                        patch_id: self.patch_id.clone(),
                        material_id: self.material_id.clone(),
                        material_version: self.material_version,
                    })
                } else {
                    Ok(())
                }
            }
            _ => Err(ConfigurationError::PatchMaterialInventoryStateValueMismatch {
                patch_id: self.patch_id.clone(),
                material_id: self.material_id.clone(),
                material_version: self.material_version,
            }),
        }
    }
}


/// Evidence class retained with a profile-scoped biological parameter range.
/// This describes the support for the bounds; it does not imply confidence,
/// probability weighting, or functional viability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParameterEvidence {
    DirectMeasurement { method: String, conditions: String },
    LiteratureComparator { organism_or_source_scope: String, conditions: String, transfer_limitations: String },
    ModelDerived { derivation: String, assumptions: String },
    ProvisionalEstimate { rationale: String, uncertainty: String },
}

impl ParameterEvidence {
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        let nonempty = |value: &str| !value.trim().is_empty();
        let valid = match self {
            Self::DirectMeasurement { method, conditions } =>
                nonempty(method) && nonempty(conditions),
            Self::LiteratureComparator { organism_or_source_scope, conditions, transfer_limitations } =>
                nonempty(organism_or_source_scope) && nonempty(conditions) && nonempty(transfer_limitations),
            Self::ModelDerived { derivation, assumptions } =>
                nonempty(derivation) && nonempty(assumptions),
            Self::ProvisionalEstimate { rationale, uncertainty } =>
                nonempty(rationale) && nonempty(uncertainty),
        };
        if valid { Ok(()) } else { Err(ConfigurationError::IncompleteParameterEvidence) }
    }
}

/// A profile-scoped interval bound to one exact material identity/version.
/// The owner is the existing structure/resource field that contains the
/// MaterialInventoryEntry; this type does not create a second owner registry.
/// It reuses MaterialQuantityInterval rather than introducing another
/// quantity/range representation. The interval is not a distribution and
/// membership does not establish functional viability.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialQuantityParameterRange {
    id: ParameterId,
    material_id: MaterialDefinitionId,
    material_version: u32,
    interval: MaterialQuantityInterval,
    provenance: ParameterProvenance,
    evidence: ParameterEvidence,
    required: bool,
}

impl MaterialQuantityParameterRange {
    pub fn new(
        id: ParameterId,
        material_id: MaterialDefinitionId,
        material_version: u32,
        interval: MaterialQuantityInterval,
        provenance: ParameterProvenance,
        evidence: ParameterEvidence,
        required: bool,
    ) -> Result<Self, ConfigurationError> {
        if material_version == 0 {
            return Err(ConfigurationError::ZeroMaterialVersion);
        }
        let expected_unit = match interval.minimum().basis() {
            MaterialQuantityBasis::AmountOfSubstance => "mol",
            MaterialQuantityBasis::Mass => "kg",
            MaterialQuantityBasis::Count => "count",
        };
        if provenance.unit_symbol() != expected_unit {
            return Err(ConfigurationError::UnitValueMismatch {
                declared: provenance.unit_symbol().to_owned(),
                value: expected_unit.to_owned(),
            });
        }
        evidence.validate()?;
        Ok(Self { id, material_id, material_version, interval, provenance, evidence, required })
    }

    pub fn id(&self) -> &ParameterId { &self.id }
    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn interval(&self) -> MaterialQuantityInterval { self.interval }
    pub fn provenance(&self) -> &ParameterProvenance { &self.provenance }
    pub fn evidence(&self) -> &ParameterEvidence { &self.evidence }
    pub const fn is_required(&self) -> bool { self.required }

    /// Validate the actual owner inventory entry against this parameter's
    /// exact material identity/version and configured quantity interval.
    /// The caller supplies the entry from the relevant existing owner.
    pub fn validate_inventory_entry(
        &self,
        entry: &MaterialInventoryEntry,
    ) -> Result<(), ConfigurationError> {
        if entry.material_id() != &self.material_id {
            return Err(ConfigurationError::MaterialParameterIdentityMismatch {
                parameter_id: self.id.clone(),
                expected: self.material_id.clone(),
                actual: entry.material_id().clone(),
            });
        }
        if entry.material_version() != self.material_version {
            return Err(ConfigurationError::MaterialParameterVersionMismatch {
                parameter_id: self.id.clone(),
                expected: self.material_version,
                actual: entry.material_version(),
            });
        }
        if !self.contains(entry.quantity())? {
            return Err(ConfigurationError::MaterialParameterValueOutsideRange(
                self.id.clone(),
            ));
        }
        Ok(())
    }

    /// Check a concrete value's dimensional basis and interval membership.
    /// This is a configuration-bound check, not a viability test.
    pub fn contains(&self, value: MaterialQuantity) -> Result<bool, ConfigurationError> {
        if value.basis() != self.interval.minimum().basis() {
            return Err(ConfigurationError::UnitValueMismatch {
                declared: self.provenance.unit_symbol().to_owned(),
                value: match value.basis() {
                    MaterialQuantityBasis::AmountOfSubstance => "mol",
                    MaterialQuantityBasis::Mass => "kg",
                    MaterialQuantityBasis::Count => "count",
                }.to_owned(),
            });
        }
        let above_minimum = value.checked_sub(self.interval.minimum())
            .map(|_| true)
            .unwrap_or(false);
        let below_maximum = self.interval.maximum().checked_sub(value)
            .map(|_| true)
            .unwrap_or(false);
        Ok(above_minimum && below_maximum)
    }

    /// Validate this declared parameter's evidence for a run.
    ///
    /// This cannot detect an omitted required declaration: the selected
    /// profile must compare its expected parameter IDs with the supplied set.
    /// The required flag is retained as declaration metadata until that
    /// profile-level completeness contract is connected.
    pub fn validate_for_run(&self) -> Result<(), ConfigurationError> {
        self.evidence.validate()?;
        Ok(())
    }
}

/// A profile-specific parameter set validates every required parameter before
/// it can be used to initialize a run.
pub trait RunParameterSet {
    fn profile_id(&self) -> Result<&ProfileId, ConfigurationError>;
    fn validate_for_run(&self) -> Result<(), ConfigurationError>;
}

impl RunParameterSet for MaterialQuantityParameterRange {
    fn profile_id(&self) -> Result<&ProfileId, ConfigurationError> {
        Ok(self.provenance.profile_scope())
    }
    fn validate_for_run(&self) -> Result<(), ConfigurationError> {
        MaterialQuantityParameterRange::validate_for_run(self)
    }
}

impl RunParameterSet for Vec<MaterialQuantityParameterRange> {
    fn profile_id(&self) -> Result<&ProfileId, ConfigurationError> {
        let first = self.first().ok_or(ConfigurationError::EmptyParameterSet)?;
        let profile = first.provenance().profile_scope();
        let mut ids = HashSet::with_capacity(self.len());
        for parameter in self {
            if !ids.insert(parameter.id().clone()) {
                return Err(ConfigurationError::DuplicateParameterId(parameter.id().clone()));
            }
            if parameter.provenance().profile_scope() != profile {
                return Err(ConfigurationError::ProfileScopeMismatch);
            }
        }
        Ok(profile)
    }
    fn validate_for_run(&self) -> Result<(), ConfigurationError> {
        self.profile_id()?;
        for parameter in self { parameter.validate_for_run()?; }
        Ok(())
    }
}

impl<T> RunParameterSet for ConfigurationParameter<T> {
    fn profile_id(&self) -> Result<&ProfileId, ConfigurationError> {
        Ok(self.provenance().profile_scope())
    }

    fn validate_for_run(&self) -> Result<(), ConfigurationError> {
        ConfigurationParameter::validate_for_run(self)
    }
}

impl<T> RunParameterSet for Vec<ConfigurationParameter<T>> {
    fn profile_id(&self) -> Result<&ProfileId, ConfigurationError> {
        let first = self.first().ok_or(ConfigurationError::EmptyParameterSet)?;
        let profile = first.provenance().profile_scope();
        let mut parameter_ids = HashSet::with_capacity(self.len());
        for parameter in self {
            if !parameter_ids.insert(parameter.id().clone()) {
                return Err(ConfigurationError::DuplicateParameterId(
                    parameter.id().clone(),
                ));
            }
            if parameter.provenance().profile_scope() != profile {
                return Err(ConfigurationError::ProfileScopeMismatch);
            }
        }
        Ok(profile)
    }

    fn validate_for_run(&self) -> Result<(), ConfigurationError> {
        self.profile_id()?;
        for parameter in self {
            parameter.validate_for_run()?;
        }
        Ok(())
    }
}

/// Immutable identity and schema pins for one environment configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvironmentConfigurationMetadata {
    id: ConfigurationId,
    version_id: ConfigurationVersionId,
    model_version_id: ModelVersionId,
    catalog_version_id: CatalogVersionId,
    schema_version: SchemaVersion,
    profile_id: ProfileId,
    profile_version: Option<u32>,
}

impl EnvironmentConfigurationMetadata {
    pub fn new(
        id: ConfigurationId,
        version_id: ConfigurationVersionId,
        model_version_id: ModelVersionId,
        catalog_version_id: CatalogVersionId,
        schema_version: SchemaVersion,
        profile_id: ProfileId,
    ) -> Result<Self, ConfigurationError> {
        if schema_version.value() == 0 {
            return Err(ConfigurationError::ZeroSchemaVersion);
        }
        Ok(Self {
            id,
            version_id,
            model_version_id,
            catalog_version_id,
            schema_version,
            profile_id,
            profile_version: None,
        })
    }

    /// Pin an exact organism profile version. None remains an explicit legacy/unresolved pin.
    pub fn with_profile_version(mut self, profile_version: u32) -> Result<Self, ConfigurationError> {
        if profile_version == 0 { return Err(ConfigurationError::ZeroProfileVersion); }
        self.profile_version = Some(profile_version);
        Ok(self)
    }

    pub fn profile_version(&self) -> Option<u32> { self.profile_version }
}

/// A versioned, immutable environment definition. Editing an environment
/// creates a new configuration version; existing runs retain their pins.
#[derive(Debug, Clone, PartialEq)]
pub struct EnvironmentConfiguration<P> {
    metadata: EnvironmentConfigurationMetadata,
    parameters: P,
    initial_world: World,
    patch_condition_metadata: Vec<PatchConditionMetadata>,
    patch_phase_volume_metadata: Vec<PatchPhaseVolumeMetadata>,
    patch_material_inventory_metadata: Vec<PatchMaterialInventoryMetadata>,
}

impl<P> EnvironmentConfiguration<P> {
    pub fn new(
        metadata: EnvironmentConfigurationMetadata,
        parameters: P,
        initial_world: World,
    ) -> Self {
        Self {
            metadata,
            parameters,
            initial_world,
            patch_condition_metadata: Vec::new(),
            patch_phase_volume_metadata: Vec::new(),
            patch_material_inventory_metadata: Vec::new(),
        }
    }

    /// Attach per-patch condition status/provenance without duplicating the
    /// values already owned by the initial World.
    pub fn with_patch_condition_metadata(mut self, metadata: Vec<PatchConditionMetadata>) -> Self {
        self.patch_condition_metadata = metadata;
        self
    }

    /// Attach patch/field status and provenance for optional phase-volume ledgers.
    pub fn with_patch_phase_volume_metadata(
        mut self,
        metadata: Vec<PatchPhaseVolumeMetadata>,
    ) -> Self {
        self.patch_phase_volume_metadata = metadata;
        self
    }

    /// Attach profile-scoped status/provenance for admitted patch/material fields.
    pub fn with_patch_material_inventory_metadata(
        mut self,
        metadata: Vec<PatchMaterialInventoryMetadata>,
    ) -> Self {
        self.patch_material_inventory_metadata = metadata;
        self
    }

    pub fn patch_material_inventory_metadata(&self) -> &[PatchMaterialInventoryMetadata] {
        &self.patch_material_inventory_metadata
    }

    pub fn id(&self) -> &ConfigurationId {
        &self.metadata.id
    }

    pub fn version_id(&self) -> &ConfigurationVersionId {
        &self.metadata.version_id
    }

    pub fn model_version_id(&self) -> &ModelVersionId {
        &self.metadata.model_version_id
    }

    pub fn catalog_version_id(&self) -> &CatalogVersionId {
        &self.metadata.catalog_version_id
    }

    pub const fn schema_version(&self) -> SchemaVersion {
        self.metadata.schema_version
    }

    pub fn profile_id(&self) -> &ProfileId {
        &self.metadata.profile_id
    }

    pub const fn profile_version(&self) -> Option<u32> {
        self.metadata.profile_version
    }

    pub fn metadata(&self) -> &EnvironmentConfigurationMetadata {
        &self.metadata
    }

    pub fn parameters(&self) -> &P {
        &self.parameters
    }

    pub fn initial_world(&self) -> &World {
        &self.initial_world
    }

    pub fn patch_condition_metadata(&self) -> &[PatchConditionMetadata] {
        &self.patch_condition_metadata
    }

    pub fn patch_phase_volume_metadata(&self) -> &[PatchPhaseVolumeMetadata] {
        &self.patch_phase_volume_metadata
    }

    pub fn validate_for_run(&self) -> Result<(), ConfigurationError>
    where
        P: RunParameterSet,
    {
        if self.parameters.profile_id()? != self.profile_id() {
            return Err(ConfigurationError::ProfileScopeMismatch);
        }
        self.parameters.validate_for_run()?;
        self.validate_patch_condition_metadata()?;
        self.validate_patch_phase_volume_metadata()?;
        self.validate_patch_material_inventory_metadata()
    }

    fn validate_patch_condition_metadata(&self) -> Result<(), ConfigurationError> {
        let mut seen = HashSet::with_capacity(self.patch_condition_metadata.len());
        for metadata in &self.patch_condition_metadata {
            let patch = self
                .initial_world
                .patches()
                .iter()
                .find(|patch| patch.id() == metadata.patch_id())
                .ok_or_else(|| ConfigurationError::UnknownPatchConditionMetadataPatch {
                    patch_id: metadata.patch_id().clone(),
                })?;
            if metadata.provenance().profile_scope() != self.profile_id() {
                return Err(ConfigurationError::PatchConditionProfileScopeMismatch {
                    patch_id: metadata.patch_id().clone(),
                    field: metadata.field(),
                });
            }
            let key = (metadata.patch_id().clone(), metadata.field());
            if !seen.insert(key) {
                return Err(ConfigurationError::DuplicatePatchConditionMetadata {
                    patch_id: metadata.patch_id().clone(),
                    field: metadata.field(),
                });
            }
            metadata.validate_against(patch.conditions())?;
        }

        for patch in self.initial_world.patches() {
            for field in [
                PatchConditionField::Temperature,
                PatchConditionField::Ph,
                PatchConditionField::Pressure,
            ] {
                if !seen.contains(&(patch.id().clone(), field)) {
                    return Err(ConfigurationError::MissingPatchConditionMetadata {
                        patch_id: patch.id().clone(),
                        field,
                    });
                }
            }
        }
        Ok(())
    }

    fn validate_patch_phase_volume_metadata(&self) -> Result<(), ConfigurationError> {
        let mut seen = HashSet::with_capacity(self.patch_phase_volume_metadata.len());
        for metadata in &self.patch_phase_volume_metadata {
            let patch = self
                .initial_world
                .patches()
                .iter()
                .find(|patch| patch.id() == metadata.patch_id())
                .ok_or_else(
                    || ConfigurationError::UnknownPatchPhaseVolumeMetadataPatch {
                        patch_id: metadata.patch_id().clone(),
                    },
                )?;
            if metadata.provenance().profile_scope() != self.profile_id() {
                return Err(ConfigurationError::PatchPhaseVolumeProfileScopeMismatch {
                    patch_id: metadata.patch_id().clone(),
                    field: metadata.field(),
                });
            }
            let key = (metadata.patch_id().clone(), metadata.field());
            if !seen.insert(key) {
                return Err(ConfigurationError::DuplicatePatchPhaseVolumeMetadata {
                    patch_id: metadata.patch_id().clone(),
                    field: metadata.field(),
                });
            }
            metadata.validate_against(patch.phase_volumes())?;
        }

        for patch in self.initial_world.patches() {
            for field in [
                PatchPhaseVolumeField::Aqueous,
                PatchPhaseVolumeField::MineralSolid,
                PatchPhaseVolumeField::OrganicParticles,
                PatchPhaseVolumeField::OtherOccupied,
                PatchPhaseVolumeField::UnoccupiedNonLiquid,
            ] {
                if !seen.contains(&(patch.id().clone(), field)) {
                    return Err(ConfigurationError::MissingPatchPhaseVolumeMetadata {
                        patch_id: patch.id().clone(),
                        field,
                    });
                }
            }
        }
        Ok(())
    }

    fn validate_patch_material_inventory_metadata(&self) -> Result<(), ConfigurationError> {
        let mut seen = HashSet::with_capacity(self.patch_material_inventory_metadata.len());
        for metadata in &self.patch_material_inventory_metadata {
            let patch = self
                .initial_world
                .patches()
                .iter()
                .find(|patch| patch.id() == metadata.patch_id())
                .ok_or_else(|| ConfigurationError::UnknownPatchMaterialInventoryMetadataPatch {
                    patch_id: metadata.patch_id().clone(),
                })?;
            if metadata.provenance().profile_scope() != self.profile_id() {
                return Err(ConfigurationError::PatchMaterialInventoryProfileScopeMismatch {
                    patch_id: metadata.patch_id().clone(),
                    material_id: metadata.material_id().clone(),
                    material_version: metadata.material_version(),
                });
            }
            let key = (
                metadata.patch_id().clone(),
                metadata.material_id().clone(),
                metadata.material_version(),
            );
            if !seen.insert(key) {
                return Err(ConfigurationError::DuplicatePatchMaterialInventoryMetadata {
                    patch_id: metadata.patch_id().clone(),
                    material_id: metadata.material_id().clone(),
                    material_version: metadata.material_version(),
                });
            }
            metadata.validate_against(patch.material_inventories())?;
        }

        for patch in self.initial_world.patches() {
            for entry in patch.material_inventories() {
                let key = (
                    patch.id().clone(),
                    entry.material_id().clone(),
                    entry.material_version(),
                );
                if !seen.contains(&key) {
                    return Err(ConfigurationError::MissingPatchMaterialInventoryMetadata {
                        patch_id: patch.id().clone(),
                        material_id: entry.material_id().clone(),
                        material_version: entry.material_version(),
                    });
                }
            }
        }
        Ok(())
    }

    /// Validate every patch-local material reference against the exact
    /// version-pinned catalog selected by this configuration.
    pub fn validate_against_catalog(
        &self,
        catalog: &MaterialCatalog,
    ) -> Result<(), ConfigurationError> {
        if catalog.version_id() != &self.metadata.catalog_version_id {
            return Err(ConfigurationError::CatalogVersionMismatch {
                expected: self.metadata.catalog_version_id.clone(),
                actual: catalog.version_id().clone(),
            });
        }

        for patch in self.initial_world.patches() {
            for entry in patch.material_inventories() {
                if catalog
                    .resolve_definition(entry.material_id(), entry.material_version())
                    .is_none()
                {
                    return Err(ConfigurationError::UnknownMaterialReference {
                        patch_id: patch.id().clone(),
                        material_id: entry.material_id().clone(),
                        material_version: entry.material_version(),
                    });
                }
            }
        }
        for metadata in &self.patch_material_inventory_metadata {
            if catalog
                .resolve_definition(metadata.material_id(), metadata.material_version())
                .is_none()
            {
                return Err(ConfigurationError::UnknownMaterialReference {
                    patch_id: metadata.patch_id().clone(),
                    material_id: metadata.material_id().clone(),
                    material_version: metadata.material_version(),
                });
            }
        }
        Ok(())
    }
}

/// Exact run-time pins for a simulation. The configuration values themselves
/// remain in the immutable EnvironmentConfiguration record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunConfiguration {
    run_id: RunId,
    seed: u64,
    configuration_id: ConfigurationId,
    configuration_version_id: ConfigurationVersionId,
    model_version_id: ModelVersionId,
    catalog_version_id: CatalogVersionId,
    environment_schema_version: SchemaVersion,
    profile_id: ProfileId,
    profile_version: Option<u32>,
}

impl RunConfiguration {
    pub fn new<P: RunParameterSet>(
        run_id: RunId,
        seed: u64,
        environment: &EnvironmentConfiguration<P>,
    ) -> Result<Self, ConfigurationError> {
        environment.validate_for_run()?;
        Ok(Self {
            run_id,
            seed,
            configuration_id: environment.id().clone(),
            configuration_version_id: environment.version_id().clone(),
            model_version_id: environment.model_version_id().clone(),
            catalog_version_id: environment.catalog_version_id().clone(),
            environment_schema_version: environment.schema_version(),
            profile_id: environment.profile_id().clone(),
            profile_version: environment.profile_version(),
        })
    }

    pub fn run_id(&self) -> &RunId {
        &self.run_id
    }

    pub const fn seed(&self) -> u64 {
        self.seed
    }

    pub fn configuration_id(&self) -> &ConfigurationId {
        &self.configuration_id
    }

    pub fn configuration_version_id(&self) -> &ConfigurationVersionId {
        &self.configuration_version_id
    }

    pub fn model_version_id(&self) -> &ModelVersionId {
        &self.model_version_id
    }

    pub fn catalog_version_id(&self) -> &CatalogVersionId {
        &self.catalog_version_id
    }

    pub const fn environment_schema_version(&self) -> SchemaVersion {
        self.environment_schema_version
    }

    pub fn profile_id(&self) -> &ProfileId {
        &self.profile_id
    }

    pub const fn profile_version(&self) -> Option<u32> { self.profile_version }

    pub fn matches_environment<P>(&self, environment: &EnvironmentConfiguration<P>) -> bool {
        self.configuration_id == *environment.id()
            && self.configuration_version_id == *environment.version_id()
            && self.model_version_id == *environment.model_version_id()
            && self.catalog_version_id == *environment.catalog_version_id()
            && self.environment_schema_version == environment.schema_version()
            && self.profile_id == *environment.profile_id()
            && self.profile_version == environment.profile_version()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigurationError {
    EmptyUnit,
    EmptySource,
    EmptyRationale,
    IncompleteParameterEvidence,
    MaterialParameterIdentityMismatch {
        parameter_id: ParameterId,
        expected: MaterialDefinitionId,
        actual: MaterialDefinitionId,
    },
    MaterialParameterVersionMismatch {
        parameter_id: ParameterId,
        expected: u32,
        actual: u32,
    },
    MaterialParameterValueOutsideRange(ParameterId),
    UnitValueMismatch {
        declared: String,
        value: String,
    },
    UnresolvedParameterHasValue,
    ResolvedParameterMissingValue,
    UnresolvedRequiredParameter(ParameterId),
    EmptyParameterSet,
    DuplicateParameterId(ParameterId),
    ProfileScopeMismatch,
    CatalogVersionMismatch {
        expected: CatalogVersionId,
        actual: CatalogVersionId,
    },
    UnknownMaterialReference {
        patch_id: PatchId,
        material_id: MaterialDefinitionId,
        material_version: u32,
    },
    UnknownPatchMaterialInventoryMetadataPatch {
        patch_id: PatchId,
    },
    MissingPatchMaterialInventoryMetadata {
        patch_id: PatchId,
        material_id: MaterialDefinitionId,
        material_version: u32,
    },
    DuplicatePatchMaterialInventoryMetadata {
        patch_id: PatchId,
        material_id: MaterialDefinitionId,
        material_version: u32,
    },
    PatchMaterialInventoryProfileScopeMismatch {
        patch_id: PatchId,
        material_id: MaterialDefinitionId,
        material_version: u32,
    },
    PatchMaterialInventoryStateStatusMismatch,
    PatchMaterialInventoryStateValueMismatch {
        patch_id: PatchId,
        material_id: MaterialDefinitionId,
        material_version: u32,
    },
    UnresolvedRequiredPatchMaterialInventory {
        patch_id: PatchId,
        material_id: MaterialDefinitionId,
        material_version: u32,
    },
    ZeroMaterialVersion,
    UnknownPatchConditionMetadataPatch {
        patch_id: PatchId,
    },
    MissingPatchConditionMetadata {
        patch_id: PatchId,
        field: PatchConditionField,
    },
    DuplicatePatchConditionMetadata {
        patch_id: PatchId,
        field: PatchConditionField,
    },
    PatchConditionProfileScopeMismatch {
        patch_id: PatchId,
        field: PatchConditionField,
    },
    PatchConditionStatusValueMismatch {
        patch_id: PatchId,
        field: PatchConditionField,
    },
    UnresolvedRequiredPatchCondition {
        patch_id: PatchId,
        field: PatchConditionField,
    },
    UnknownPatchPhaseVolumeMetadataPatch {
        patch_id: PatchId,
    },
    MissingPatchPhaseVolumeMetadata {
        patch_id: PatchId,
        field: PatchPhaseVolumeField,
    },
    DuplicatePatchPhaseVolumeMetadata {
        patch_id: PatchId,
        field: PatchPhaseVolumeField,
    },
    PatchPhaseVolumeProfileScopeMismatch {
        patch_id: PatchId,
        field: PatchPhaseVolumeField,
    },
    PatchPhaseVolumeStatusValueMismatch {
        patch_id: PatchId,
        field: PatchPhaseVolumeField,
    },
    UnresolvedRequiredPatchPhaseVolume {
        patch_id: PatchId,
        field: PatchPhaseVolumeField,
    },
    ZeroSchemaVersion,
    ZeroProfileVersion,
}

impl fmt::Display for ConfigurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyUnit => f.write_str("configuration parameter unit must not be empty"),
            Self::EmptySource => f.write_str("configuration parameter source must not be empty"),
            Self::EmptyRationale => {
                f.write_str("configuration parameter rationale must not be empty")
            }
            Self::IncompleteParameterEvidence => {
                f.write_str("parameter evidence record is incomplete")
            }
            Self::MaterialParameterIdentityMismatch { parameter_id, expected, actual } => write!(
                f,
                "parameter {parameter_id} expects material {expected}, but inventory contains {actual}"
            ),
            Self::MaterialParameterVersionMismatch { parameter_id, expected, actual } => write!(
                f,
                "parameter {parameter_id} expects material version {expected}, but inventory contains version {actual}"
            ),
            Self::MaterialParameterValueOutsideRange(id) => write!(
                f,
                "inventory quantity for material parameter {id} is outside its configured interval"
            ),
            Self::UnitValueMismatch { declared, value } => write!(
                f,
                "declared unit {declared} does not match parameter value unit {value}"
            ),
            Self::UnresolvedParameterHasValue => {
                f.write_str("an unresolved parameter must not contain a value")
            }
            Self::ResolvedParameterMissingValue => {
                f.write_str("a resolved parameter must contain a value")
            }
            Self::UnresolvedRequiredParameter(id) => {
                write!(f, "required configuration parameter {id} is unresolved")
            }
            Self::EmptyParameterSet => f.write_str("a run parameter set must not be empty"),
            Self::DuplicateParameterId(id) => {
                write!(f, "configuration parameter identifier {id} is duplicated")
            }
            Self::ProfileScopeMismatch => {
                f.write_str("parameter provenance does not match the selected profile")
            }
            Self::CatalogVersionMismatch { expected, actual } => write!(
                f,
                "configuration pins catalog version {expected}, but supplied catalog is {actual}"
            ),
            Self::UnknownMaterialReference {
                patch_id,
                material_id,
                material_version,
            } => write!(
                f,
                "patch {patch_id} references unknown material {material_id} version {material_version}"
            ),
            Self::UnknownPatchMaterialInventoryMetadataPatch { patch_id } => write!(f, "material inventory metadata references unknown patch {patch_id}"),
            Self::MissingPatchMaterialInventoryMetadata { patch_id, material_id, material_version } => write!(f, "patch {patch_id} is missing status/provenance for material {material_id} version {material_version}"),
            Self::DuplicatePatchMaterialInventoryMetadata { patch_id, material_id, material_version } => write!(f, "patch {patch_id} has duplicate status/provenance for material {material_id} version {material_version}"),
            Self::PatchMaterialInventoryProfileScopeMismatch { patch_id, material_id, material_version } => write!(f, "patch {patch_id} material {material_id} version {material_version} provenance does not match the selected profile"),
            Self::PatchMaterialInventoryStateStatusMismatch => f.write_str("material inventory state does not match its approval status"),
            Self::PatchMaterialInventoryStateValueMismatch { patch_id, material_id, material_version } => write!(f, "patch {patch_id} material {material_id} version {material_version} state does not match inventory presence or quantity basis"),
            Self::UnresolvedRequiredPatchMaterialInventory { patch_id, material_id, material_version } => write!(f, "patch {patch_id} has unresolved required material {material_id} version {material_version}"),
            Self::ZeroMaterialVersion => f.write_str("material definition version must be greater than zero"),
            Self::UnknownPatchConditionMetadataPatch { patch_id } => write!(
                f,
                "condition metadata references unknown patch {patch_id}"
            ),
            Self::MissingPatchConditionMetadata { patch_id, field } => write!(
                f,
                "patch {patch_id} is missing {field:?} condition metadata"
            ),
            Self::DuplicatePatchConditionMetadata { patch_id, field } => write!(
                f,
                "patch {patch_id} has duplicate {field:?} condition metadata"
            ),
            Self::PatchConditionProfileScopeMismatch { patch_id, field } => write!(
                f,
                "patch {patch_id} {field:?} condition provenance does not match the selected profile"
            ),
            Self::PatchConditionStatusValueMismatch { patch_id, field } => write!(
                f,
                "patch {patch_id} {field:?} condition status does not match value presence"
            ),
            Self::UnresolvedRequiredPatchCondition { patch_id, field } => write!(
                f,
                "patch {patch_id} has unresolved required {field:?} condition"
            ),
            Self::UnknownPatchPhaseVolumeMetadataPatch { patch_id } => write!(f, "phase-volume metadata references unknown patch {patch_id}"),
            Self::MissingPatchPhaseVolumeMetadata { patch_id, field } => write!(f, "patch {patch_id} is missing {field:?} phase-volume metadata"),
            Self::DuplicatePatchPhaseVolumeMetadata { patch_id, field } => write!(f, "patch {patch_id} has duplicate {field:?} phase-volume metadata"),
            Self::PatchPhaseVolumeProfileScopeMismatch { patch_id, field } => write!(f, "patch {patch_id} {field:?} phase-volume provenance does not match the selected profile"),
            Self::PatchPhaseVolumeStatusValueMismatch { patch_id, field } => write!(f, "patch {patch_id} {field:?} phase-volume status does not match value presence"),
            Self::UnresolvedRequiredPatchPhaseVolume { patch_id, field } => write!(f, "patch {patch_id} has unresolved required {field:?} phase volume"),
            Self::ZeroSchemaVersion => f.write_str("schema version must be greater than zero"),
            Self::ZeroProfileVersion => f.write_str("profile version must be greater than zero"),
        }
    }
}

impl std::error::Error for ConfigurationError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        environment::{
            BoundaryCondition, EnvironmentalConditions, Patch, PatchCoordinate, PatchPhaseVolumes,
            World, WorldGeometry, WorldOrigin,
        },
        identity::{CatalogVersionId, PatchId, WorldId},
        material::{MaterialCatalog, MaterialDefinition, MaterialInventoryEntry},
        quantity::{
            AmountOfSubstanceMol, ConcentrationMolPerCubicMetre, LengthMetre, MaterialQuantity,
            PhValue, PressurePascal, TemperatureKelvin, VolumeCubicMetre,
        },
    };

 
    #[test]
    fn material_parameter_ranges_reuse_typed_intervals_and_require_explicit_evidence() {
        let profile = ProfileId::new("profile:m1-range-test").unwrap();
        let provenance = || ParameterProvenance::new(
            "mol", "model-derived fixture", "bounded test quantity", profile.clone()
        ).unwrap();
        let interval = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
        ).unwrap();
        let range = MaterialQuantityParameterRange::new(
            ParameterId::new("parameter:pg-material-range").unwrap(),
            MaterialDefinitionId::new("material:pg-repeat").unwrap(),
            1,
            interval,
            provenance(),
            ParameterEvidence::ModelDerived {
                derivation: "fixture mass-balance calculation".into(),
                assumptions: "test-only assumptions".into(),
            },
            true,
        ).unwrap();
        assert!(range.contains(MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap())).unwrap());
        assert!(!range.contains(MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap())).unwrap());
        assert!(MaterialQuantityParameterRange::new(
            ParameterId::new("parameter:missing-evidence").unwrap(),
            MaterialDefinitionId::new("material:pg-repeat").unwrap(),
            1,
            interval,
            provenance(),
            ParameterEvidence::ProvisionalEstimate {
                rationale: "temporary fixture".into(),
                uncertainty: "not experimentally established".into(),
            },
            true,
        ).is_ok());
        assert_eq!(MaterialQuantityParameterRange::new(
            ParameterId::new("parameter:incomplete-evidence").unwrap(),
            MaterialDefinitionId::new("material:pg-repeat").unwrap(),
            1,
            interval,
            provenance(),
            ParameterEvidence::ProvisionalEstimate {
                rationale: "temporary fixture".into(),
                uncertainty: " ".into(),
            },
            true,
        ).unwrap_err(), ConfigurationError::IncompleteParameterEvidence);
    }

    #[test]
    fn material_parameter_ranges_reject_basis_mismatch() {
        let profile = ProfileId::new("profile:m1-range-basis-test").unwrap();
        let interval = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
        ).unwrap();
        let provenance = ParameterProvenance::new(
            "kg", "fixture", "basis mismatch test", profile
        ).unwrap();
        assert!(matches!(MaterialQuantityParameterRange::new(
            ParameterId::new("parameter:wrong-unit").unwrap(),
            MaterialDefinitionId::new("material:pg-repeat").unwrap(),
            1,
            interval,
            provenance,
            ParameterEvidence::ModelDerived {
                derivation: "test".into(), assumptions: "test".into(),
            },
            true,
        ), Err(ConfigurationError::UnitValueMismatch { .. })));
    }

    #[derive(Debug, Clone, PartialEq)]
    struct InitialWorldParameters {
        glucose_concentration: ConfigurationParameter<ConcentrationMolPerCubicMetre>,
    }

    impl RunParameterSet for InitialWorldParameters {
        fn profile_id(&self) -> Result<&ProfileId, ConfigurationError> {
            Ok(self.glucose_concentration.provenance().profile_scope())
        }

        fn validate_for_run(&self) -> Result<(), ConfigurationError> {
            self.glucose_concentration.validate_for_run()
        }
    }

    fn patch_condition_metadata(profile_id: &ProfileId) -> Vec<PatchConditionMetadata> {
        let patch_id = PatchId::new("patch-0-0").unwrap();
        [
            (PatchConditionField::Temperature, "K"),
            (PatchConditionField::Ph, "1"),
            (PatchConditionField::Pressure, "Pa"),
        ]
        .into_iter()
        .map(|(field, unit)| {
            PatchConditionMetadata::new(
                patch_id.clone(),
                field,
                ParameterStatus::Provisional,
                ParameterProvenance::new(
                    unit,
                    "test fixture",
                    "test-only patch condition value",
                    profile_id.clone(),
                )
                .unwrap(),
                true,
            )
            .unwrap()
        })
        .collect()
    }

    fn patch_phase_volume_metadata(
        profile_id: &ProfileId,
        volumes: Option<&PatchPhaseVolumes>,
    ) -> Vec<PatchPhaseVolumeMetadata> {
        let patch_id = PatchId::new("patch-0-0").unwrap();
        [
            PatchPhaseVolumeField::Aqueous,
            PatchPhaseVolumeField::MineralSolid,
            PatchPhaseVolumeField::OrganicParticles,
            PatchPhaseVolumeField::OtherOccupied,
            PatchPhaseVolumeField::UnoccupiedNonLiquid,
        ]
        .into_iter()
        .map(|field| {
            let has_value = field.has_value(volumes);
            PatchPhaseVolumeMetadata::new(
                patch_id.clone(),
                field,
                if has_value {
                    ParameterStatus::Provisional
                } else {
                    ParameterStatus::Unresolved
                },
                ParameterProvenance::new(
                    "m^3",
                    "test fixture",
                    "test-only phase-volume presence and provenance",
                    profile_id.clone(),
                )
                .unwrap(),
                false,
            )
            .unwrap()
        })
        .collect()
    }

    fn environment_configuration(
        required_glucose: bool,
    ) -> EnvironmentConfiguration<InitialWorldParameters> {
        let geometry = WorldGeometry::new(
            LengthMetre::new(0.5e-6).unwrap(),
            LengthMetre::new(5.0e-6).unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
        )
        .unwrap();
        let patch = Patch::new(
            PatchId::new("patch-0-0").unwrap(),
            PatchCoordinate::new(0, 0),
            Vec::new(),
            EnvironmentalConditions::new(
                TemperatureKelvin::new(293.15).unwrap(),
                PhValue::new(7.2).unwrap(),
                Some(PressurePascal::new(101_325.0).unwrap()),
            ),
        )
        .unwrap();
        let world = World::new(
            WorldId::new("world-1").unwrap(),
            geometry,
            BoundaryCondition::Closed,
            vec![patch],
        )
        .unwrap();
        let parameters = InitialWorldParameters {
            glucose_concentration: ConfigurationParameter::new(
                ParameterId::new("parameter:glucose-concentration").unwrap(),
                ParameterStatus::Unresolved,
                None,
                ParameterProvenance::new(
                    "mol/m^3",
                    "approved developmental board Step 7.11B.3P",
                    "initial glucose concentration remains uncalibrated",
                    ProfileId::new("profile:initial-world").unwrap(),
                )
                .unwrap(),
                required_glucose,
            )
            .unwrap(),
        };
        let profile_id = ProfileId::new("profile:initial-world").unwrap();
        EnvironmentConfiguration::new(
            EnvironmentConfigurationMetadata::new(
                ConfigurationId::new("environment:baseline").unwrap(),
                ConfigurationVersionId::new("environment:baseline:v1").unwrap(),
                ModelVersionId::new("model:v1").unwrap(),
                CatalogVersionId::new("catalog:v1").unwrap(),
                SchemaVersion::new(1),
                profile_id.clone(),
            )
            .unwrap(),
            parameters,
            world,
        )
        .with_patch_condition_metadata(patch_condition_metadata(&profile_id))
        .with_patch_phase_volume_metadata(patch_phase_volume_metadata(&profile_id, None))
    }

    fn environment_configuration_with_inventory(
        material_id: &str,
        material_version: u32,
    ) -> EnvironmentConfiguration<InitialWorldParameters> {
        let base = environment_configuration(false);
        let entry = MaterialInventoryEntry::new(
            MaterialDefinitionId::new(material_id).unwrap(),
            material_version,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        )
        .unwrap();
        let base_patch = &base.initial_world().patches()[0];
        let patch = Patch::new(
            PatchId::new("patch-0-0").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![entry],
            base_patch.conditions(),
        )
        .unwrap();
        let world = World::new(
            WorldId::new("world-with-material").unwrap(),
            base.initial_world().geometry(),
            BoundaryCondition::Closed,
            vec![patch],
        )
        .unwrap();
        let profile_id = base.profile_id().clone();
        let inventory_metadata = PatchMaterialInventoryMetadata::new(PatchMaterialInventoryMetadataInput {
            patch_id: PatchId::new("patch-0-0").unwrap(),
            material_id: MaterialDefinitionId::new(material_id).unwrap(),
            material_version,
            quantity_basis: MaterialQuantityBasis::AmountOfSubstance,
            source_class: MaterialSourceClass::EnvironmentalStock,
            state: MaterialInventoryState::Present,
            status: ParameterStatus::Approved,
            provenance: ParameterProvenance::new(
                "mol",
                "test fixture",
                "explicit patch-local inventory amount",
                profile_id,
            )
            .unwrap(),
            required: true,
        })
        .unwrap();
        EnvironmentConfiguration::new(base.metadata().clone(), base.parameters().clone(), world)
            .with_patch_condition_metadata(base.patch_condition_metadata().to_vec())
            .with_patch_phase_volume_metadata(base.patch_phase_volume_metadata().to_vec())
            .with_patch_material_inventory_metadata(vec![inventory_metadata])
    }

    fn provenance() -> ParameterProvenance {
        ParameterProvenance::new(
            "m",
            "approved developmental board",
            "reference patch width",
            ProfileId::new("profile:initial-world").unwrap(),
        )
        .unwrap()
    }

    fn concentration_provenance() -> ParameterProvenance {
        ParameterProvenance::new(
            "mol/m^3",
            "approved developmental board Step 7.11B.3P",
            "initial glucose concentration remains uncalibrated",
            ProfileId::new("profile:initial-world").unwrap(),
        )
        .unwrap()
    }

    fn environment_configuration_with_absent_pressure(
        pressure_required: bool,
    ) -> EnvironmentConfiguration<InitialWorldParameters> {
        let base = environment_configuration(false);
        let original = &base.initial_world().patches()[0];
        let patch = Patch::new(
            original.id().clone(),
            original.coordinate(),
            original.material_inventories().to_vec(),
            EnvironmentalConditions::new(
                original.conditions().temperature(),
                original.conditions().ph(),
                None,
            ),
        )
        .unwrap();
        let world = World::new(
            base.initial_world().id().clone(),
            base.initial_world().geometry(),
            BoundaryCondition::Closed,
            vec![patch],
        )
        .unwrap();
        let profile_id = base.profile_id().clone();
        let mut metadata = patch_condition_metadata(&profile_id);
        metadata[2] = PatchConditionMetadata::new(
            PatchId::new("patch-0-0").unwrap(),
            PatchConditionField::Pressure,
            ParameterStatus::Unresolved,
            ParameterProvenance::new(
                "Pa",
                "test fixture",
                "pressure is intentionally absent in this test",
                profile_id,
            )
            .unwrap(),
            pressure_required,
        )
        .unwrap();
        EnvironmentConfiguration::new(base.metadata().clone(), base.parameters().clone(), world)
            .with_patch_condition_metadata(metadata)
            .with_patch_phase_volume_metadata(base.patch_phase_volume_metadata().to_vec())
    }

    fn environment_configuration_with_phase_volumes(
        volumes: PatchPhaseVolumes,
    ) -> EnvironmentConfiguration<InitialWorldParameters> {
        let base = environment_configuration(false);
        let original = &base.initial_world().patches()[0];
        let patch = Patch::new(
            original.id().clone(),
            original.coordinate(),
            original.material_inventories().to_vec(),
            original.conditions(),
        )
        .unwrap()
        .with_phase_volumes(volumes);
        let world = World::new(
            base.initial_world().id().clone(),
            base.initial_world().geometry(),
            BoundaryCondition::Closed,
            vec![patch],
        )
        .unwrap();
        let profile_id = base.profile_id().clone();
        let patch_volumes = world.patches()[0].phase_volumes().copied();
        EnvironmentConfiguration::new(base.metadata().clone(), base.parameters().clone(), world)
            .with_patch_condition_metadata(base.patch_condition_metadata().to_vec())
            .with_patch_phase_volume_metadata(patch_phase_volume_metadata(
                &profile_id,
                patch_volumes.as_ref(),
            ))
    }

    #[test]
    fn absent_phase_volume_ledger_is_distinct_from_explicit_zero_ledger() {
        let absent = environment_configuration(false);
        assert!(absent.initial_world().patches()[0]
            .phase_volumes()
            .is_none());
        assert!(absent.validate_for_run().is_ok());
        assert!(absent
            .patch_phase_volume_metadata()
            .iter()
            .all(|item| { item.status() == ParameterStatus::Unresolved && !item.is_required() }));

        let zero = PatchPhaseVolumes::new(
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            None,
        )
        .unwrap();
        let explicit_zero = environment_configuration_with_phase_volumes(zero);
        let ledger = explicit_zero.initial_world().patches()[0]
            .phase_volumes()
            .unwrap();
        assert_eq!(ledger.aqueous().value(), 0.0);
        assert_eq!(ledger.unoccupied_non_liquid(), None);
        assert!(explicit_zero.validate_for_run().is_ok());
        assert!(explicit_zero
            .patch_phase_volume_metadata()
            .iter()
            .filter(|item| { item.field() != PatchPhaseVolumeField::UnoccupiedNonLiquid })
            .all(|item| item.status() == ParameterStatus::Provisional));
    }

    #[test]
    fn explicit_zero_unoccupied_volume_is_not_treated_as_absent() {
        let volumes = PatchPhaseVolumes::new(
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            Some(VolumeCubicMetre::new(0.0).unwrap()),
        )
        .unwrap();
        let configuration = environment_configuration_with_phase_volumes(volumes);
        let unoccupied = configuration
            .patch_phase_volume_metadata()
            .iter()
            .find(|item| item.field() == PatchPhaseVolumeField::UnoccupiedNonLiquid)
            .unwrap();
        assert_eq!(unoccupied.status(), ParameterStatus::Provisional);
        assert!(configuration.validate_for_run().is_ok());
    }

    #[test]
    fn required_unresolved_phase_volume_blocks_run_configuration() {
        let mut configuration = environment_configuration(false);
        let mut metadata = configuration.patch_phase_volume_metadata().to_vec();
        metadata[0] = PatchPhaseVolumeMetadata::new(
            PatchId::new("patch-0-0").unwrap(),
            PatchPhaseVolumeField::Aqueous,
            ParameterStatus::Unresolved,
            ParameterProvenance::new(
                "m^3",
                "test fixture",
                "requiredness is supplied by this test profile fixture",
                configuration.profile_id().clone(),
            )
            .unwrap(),
            true,
        )
        .unwrap();
        configuration = configuration.with_patch_phase_volume_metadata(metadata);
        assert_eq!(
            configuration.validate_for_run(),
            Err(ConfigurationError::UnresolvedRequiredPatchPhaseVolume {
                patch_id: PatchId::new("patch-0-0").unwrap(),
                field: PatchPhaseVolumeField::Aqueous,
            })
        );
    }

    #[test]
    fn phase_volume_metadata_rejects_missing_and_duplicate_patch_fields() {
        let mut configuration = environment_configuration(false);
        let mut missing = configuration.patch_phase_volume_metadata().to_vec();
        missing.pop();
        configuration = configuration.with_patch_phase_volume_metadata(missing);
        assert_eq!(
            configuration.validate_for_run(),
            Err(ConfigurationError::MissingPatchPhaseVolumeMetadata {
                patch_id: PatchId::new("patch-0-0").unwrap(),
                field: PatchPhaseVolumeField::UnoccupiedNonLiquid,
            })
        );

        let mut duplicate = environment_configuration(false);
        let mut metadata = duplicate.patch_phase_volume_metadata().to_vec();
        metadata.push(metadata[0].clone());
        duplicate = duplicate.with_patch_phase_volume_metadata(metadata);
        assert_eq!(
            duplicate.validate_for_run(),
            Err(ConfigurationError::DuplicatePatchPhaseVolumeMetadata {
                patch_id: PatchId::new("patch-0-0").unwrap(),
                field: PatchPhaseVolumeField::Aqueous,
            })
        );
    }

    #[test]
    fn phase_volume_metadata_rejects_wrong_unit_and_profile_scope() {
        assert_eq!(
            PatchPhaseVolumeMetadata::new(
                PatchId::new("patch-0-0").unwrap(),
                PatchPhaseVolumeField::Aqueous,
                ParameterStatus::Unresolved,
                ParameterProvenance::new(
                    "L",
                    "test fixture",
                    "wrong unit test",
                    ProfileId::new("profile:initial-world").unwrap(),
                )
                .unwrap(),
                false,
            )
            .unwrap_err(),
            ConfigurationError::UnitValueMismatch {
                declared: "L".to_owned(),
                value: "m^3".to_owned(),
            }
        );

        let mut configuration = environment_configuration(false);
        let mut metadata = configuration.patch_phase_volume_metadata().to_vec();
        metadata[0] = PatchPhaseVolumeMetadata::new(
            PatchId::new("patch-0-0").unwrap(),
            PatchPhaseVolumeField::Aqueous,
            ParameterStatus::Unresolved,
            ParameterProvenance::new(
                "m^3",
                "test fixture",
                "wrong profile scope test",
                ProfileId::new("profile:other").unwrap(),
            )
            .unwrap(),
            false,
        )
        .unwrap();
        configuration = configuration.with_patch_phase_volume_metadata(metadata);
        assert_eq!(
            configuration.validate_for_run(),
            Err(ConfigurationError::PatchPhaseVolumeProfileScopeMismatch {
                patch_id: PatchId::new("patch-0-0").unwrap(),
                field: PatchPhaseVolumeField::Aqueous,
            })
        );
    }

    #[test]
    fn phase_volume_status_must_match_value_presence() {
        let volumes = PatchPhaseVolumes::new(
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            VolumeCubicMetre::new(0.0).unwrap(),
            None,
        )
        .unwrap();
        let mut configuration = environment_configuration_with_phase_volumes(volumes);
        let mut metadata = configuration.patch_phase_volume_metadata().to_vec();
        metadata[0] = PatchPhaseVolumeMetadata::new(
            PatchId::new("patch-0-0").unwrap(),
            PatchPhaseVolumeField::Aqueous,
            ParameterStatus::Unresolved,
            ParameterProvenance::new(
                "m^3",
                "test fixture",
                "resolved zero volume with unresolved metadata",
                configuration.profile_id().clone(),
            )
            .unwrap(),
            false,
        )
        .unwrap();
        configuration = configuration.with_patch_phase_volume_metadata(metadata);
        assert_eq!(
            configuration.validate_for_run(),
            Err(ConfigurationError::PatchPhaseVolumeStatusValueMismatch {
                patch_id: PatchId::new("patch-0-0").unwrap(),
                field: PatchPhaseVolumeField::Aqueous,
            })
        );
    }

    #[test]
    fn run_configuration_requires_status_and_provenance_for_each_patch_condition() {
        let mut configuration = environment_configuration(false);
        let mut metadata = configuration.patch_condition_metadata().to_vec();
        metadata.pop();
        configuration = configuration.with_patch_condition_metadata(metadata);

        assert_eq!(
            configuration.validate_for_run(),
            Err(ConfigurationError::MissingPatchConditionMetadata {
                patch_id: PatchId::new("patch-0-0").unwrap(),
                field: PatchConditionField::Pressure,
            })
        );
    }

    #[test]
    fn patch_condition_metadata_rejects_duplicate_patch_field_records() {
        let mut configuration = environment_configuration(false);
        let mut metadata = configuration.patch_condition_metadata().to_vec();
        metadata.push(metadata[0].clone());
        configuration = configuration.with_patch_condition_metadata(metadata);

        assert_eq!(
            configuration.validate_for_run(),
            Err(ConfigurationError::DuplicatePatchConditionMetadata {
                patch_id: PatchId::new("patch-0-0").unwrap(),
                field: PatchConditionField::Temperature,
            })
        );
    }

    #[test]
    fn patch_condition_metadata_must_match_configuration_profile() {
        let mut configuration = environment_configuration(false);
        let mut metadata = configuration.patch_condition_metadata().to_vec();
        metadata[0] = PatchConditionMetadata::new(
            PatchId::new("patch-0-0").unwrap(),
            PatchConditionField::Temperature,
            ParameterStatus::Provisional,
            ParameterProvenance::new(
                "K",
                "test fixture",
                "wrong profile scope test",
                ProfileId::new("profile:other").unwrap(),
            )
            .unwrap(),
            true,
        )
        .unwrap();
        configuration = configuration.with_patch_condition_metadata(metadata);

        assert_eq!(
            configuration.validate_for_run(),
            Err(ConfigurationError::PatchConditionProfileScopeMismatch {
                patch_id: PatchId::new("patch-0-0").unwrap(),
                field: PatchConditionField::Temperature,
            })
        );
    }

    #[test]
    fn optional_unresolved_patch_condition_is_allowed_when_value_is_absent() {
        let configuration = environment_configuration_with_absent_pressure(false);
        assert!(configuration.validate_for_run().is_ok());
    }

    #[test]
    fn required_unresolved_patch_condition_blocks_run_configuration() {
        let configuration = environment_configuration_with_absent_pressure(true);
        assert_eq!(
            configuration.validate_for_run(),
            Err(ConfigurationError::UnresolvedRequiredPatchCondition {
                patch_id: PatchId::new("patch-0-0").unwrap(),
                field: PatchConditionField::Pressure,
            })
        );
    }

    #[test]
    fn patch_condition_status_must_match_value_presence() {
        let mut configuration = environment_configuration_with_absent_pressure(false);
        let mut metadata = configuration.patch_condition_metadata().to_vec();
        metadata[2] = PatchConditionMetadata::new(
            PatchId::new("patch-0-0").unwrap(),
            PatchConditionField::Pressure,
            ParameterStatus::Approved,
            ParameterProvenance::new(
                "Pa",
                "test fixture",
                "resolved pressure metadata without a pressure value",
                ProfileId::new("profile:initial-world").unwrap(),
            )
            .unwrap(),
            false,
        )
        .unwrap();
        configuration = configuration.with_patch_condition_metadata(metadata);

        assert_eq!(
            configuration.validate_for_run(),
            Err(ConfigurationError::PatchConditionStatusValueMismatch {
                patch_id: PatchId::new("patch-0-0").unwrap(),
                field: PatchConditionField::Pressure,
            })
        );
    }

    #[test]
    fn patch_condition_metadata_rejects_wrong_units() {
        assert_eq!(
            PatchConditionMetadata::new(
                PatchId::new("patch-0-0").unwrap(),
                PatchConditionField::Temperature,
                ParameterStatus::Provisional,
                ParameterProvenance::new(
                    "C",
                    "test fixture",
                    "wrong unit test",
                    ProfileId::new("profile:initial-world").unwrap(),
                )
                .unwrap(),
                true,
            )
            .unwrap_err(),
            ConfigurationError::UnitValueMismatch {
                declared: "C".to_owned(),
                value: "K".to_owned(),
            }
        );
    }

    #[test]
    fn configuration_validates_material_references_against_exact_catalog_version() {
        let configuration = environment_configuration_with_inventory("material:glucose", 2);
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:v1").unwrap(),
            vec![MaterialDefinition::new(
                MaterialDefinitionId::new("material:glucose").unwrap(),
                2,
                "Glucose",
            )
            .unwrap()],
            Vec::new(),
        )
        .unwrap();

        assert!(configuration.validate_against_catalog(&catalog).is_ok());
    }

    #[test]
    fn configuration_rejects_a_catalog_version_mismatch() {
        let configuration = environment_configuration_with_inventory("material:glucose", 2);
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:v2").unwrap(),
            vec![MaterialDefinition::new(
                MaterialDefinitionId::new("material:glucose").unwrap(),
                2,
                "Glucose",
            )
            .unwrap()],
            Vec::new(),
        )
        .unwrap();

        assert_eq!(
            configuration.validate_against_catalog(&catalog),
            Err(ConfigurationError::CatalogVersionMismatch {
                expected: CatalogVersionId::new("catalog:v1").unwrap(),
                actual: CatalogVersionId::new("catalog:v2").unwrap(),
            })
        );
    }

    #[test]
    fn configuration_rejects_unknown_patch_material_references() {
        let configuration = environment_configuration_with_inventory("material:glucose", 2);
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:v1").unwrap(),
            Vec::new(),
            Vec::new(),
        )
        .unwrap();

        assert_eq!(
            configuration.validate_against_catalog(&catalog),
            Err(ConfigurationError::UnknownMaterialReference {
                patch_id: PatchId::new("patch-0-0").unwrap(),
                material_id: MaterialDefinitionId::new("material:glucose").unwrap(),
                material_version: 2,
            })
        );
    }

    #[test]
    fn unresolved_parameters_remain_explicitly_without_values() {
        let parameter = ConfigurationParameter::<ConcentrationMolPerCubicMetre>::new(
            ParameterId::new("parameter:glucose-concentration").unwrap(),
            ParameterStatus::Unresolved,
            None,
            concentration_provenance(),
            true,
        )
        .unwrap();
        assert_eq!(parameter.status(), ParameterStatus::Unresolved);
        assert!(parameter.value().is_none());
    }

    #[test]
    fn optional_unresolved_parameters_do_not_block_run_configuration() {
        let parameter = ConfigurationParameter::<LengthMetre>::new(
            ParameterId::new("parameter:optional-reserve").unwrap(),
            ParameterStatus::Unresolved,
            None,
            provenance(),
            false,
        )
        .unwrap();
        assert!(parameter.validate_for_run().is_ok());
    }

    #[test]
    fn resolved_parameter_statuses_require_values() {
        for status in [
            ParameterStatus::Approved,
            ParameterStatus::Derived,
            ParameterStatus::Provisional,
        ] {
            let parameter = ConfigurationParameter::new(
                ParameterId::new(format!("parameter:{status:?}")).unwrap(),
                status,
                Some(LengthMetre::new(0.5).unwrap()),
                provenance(),
                true,
            )
            .unwrap();
            assert_eq!(parameter.value(), Some(&LengthMetre::new(0.5).unwrap()));
        }
    }

    #[test]
    fn rejects_values_on_unresolved_parameters_and_missing_resolved_values() {
        assert_eq!(
            ConfigurationParameter::new(
                ParameterId::new("parameter:unresolved").unwrap(),
                ParameterStatus::Unresolved,
                Some(ConcentrationMolPerCubicMetre::new(1.0).unwrap()),
                ParameterProvenance::new(
                    "mol/m^3",
                    "unit test",
                    "concentration value for constructor validation",
                    ProfileId::new("profile:initial-world").unwrap(),
                )
                .unwrap(),
                true,
            )
            .unwrap_err(),
            ConfigurationError::UnresolvedParameterHasValue
        );
        assert_eq!(
            ConfigurationParameter::<LengthMetre>::new(
                ParameterId::new("parameter:approved").unwrap(),
                ParameterStatus::Approved,
                None,
                provenance(),
                true,
            )
            .unwrap_err(),
            ConfigurationError::ResolvedParameterMissingValue
        );
    }

    #[test]
    fn parameter_value_type_must_match_declared_unit() {
        let error = ConfigurationParameter::new(
            ParameterId::new("parameter:wrong-unit").unwrap(),
            ParameterStatus::Approved,
            Some(LengthMetre::new(1.0).unwrap()),
            ParameterProvenance::new(
                "mol/m^3",
                "unit test",
                "deliberately incompatible declared unit",
                ProfileId::new("profile:initial-world").unwrap(),
            )
            .unwrap(),
            true,
        )
        .unwrap_err();
        assert_eq!(
            error,
            ConfigurationError::UnitValueMismatch {
                declared: "mol/m^3".into(),
                value: "m".into(),
            }
        );
    }

    #[test]
    fn provenance_requires_units_source_rationale_and_profile_scope() {
        assert_eq!(
            ParameterProvenance::new(
                " ",
                "board",
                "reason",
                ProfileId::new("profile:test").unwrap(),
            )
            .unwrap_err(),
            ConfigurationError::EmptyUnit
        );
        assert_eq!(
            ParameterProvenance::new("m", " ", "reason", ProfileId::new("profile:test").unwrap(),)
                .unwrap_err(),
            ConfigurationError::EmptySource
        );
        assert_eq!(
            ParameterProvenance::new("m", "board", " ", ProfileId::new("profile:test").unwrap(),)
                .unwrap_err(),
            ConfigurationError::EmptyRationale
        );
    }

    #[test]
    fn patch_material_inventory_metadata_preserves_present_absent_and_unresolved_states() {
        let profile = ProfileId::new("profile:initial-world").unwrap();
        let material = MaterialDefinitionId::new("material:test").unwrap();
        let provenance = || {
            ParameterProvenance::new(
                "mol",
                "test fixture",
                "inventory field state test",
                profile.clone(),
            )
            .unwrap()
        };
        let present = PatchMaterialInventoryMetadata::new(PatchMaterialInventoryMetadataInput {
            patch_id: PatchId::new("patch-0-0").unwrap(),
            material_id: material.clone(),
            material_version: 1,
            quantity_basis: MaterialQuantityBasis::AmountOfSubstance,
            source_class: MaterialSourceClass::EnvironmentalStock,
            state: MaterialInventoryState::Present,
            status: ParameterStatus::Approved,
            provenance: provenance(),
            required: true,
        })
        .unwrap();
        let absent = PatchMaterialInventoryMetadata::new(PatchMaterialInventoryMetadataInput {
            patch_id: PatchId::new("patch-0-0").unwrap(),
            material_id: material.clone(),
            material_version: 1,
            quantity_basis: MaterialQuantityBasis::AmountOfSubstance,
            source_class: MaterialSourceClass::EnvironmentalStock,
            state: MaterialInventoryState::ExplicitlyAbsent,
            status: ParameterStatus::Approved,
            provenance: provenance(),
            required: false,
        })
        .unwrap();
        let unresolved = PatchMaterialInventoryMetadata::new(PatchMaterialInventoryMetadataInput {
            patch_id: PatchId::new("patch-0-0").unwrap(),
            material_id: material,
            material_version: 1,
            quantity_basis: MaterialQuantityBasis::AmountOfSubstance,
            source_class: MaterialSourceClass::Unresolved,
            state: MaterialInventoryState::Unresolved,
            status: ParameterStatus::Unresolved,
            provenance: provenance(),
            required: false,
        })
        .unwrap();
        assert_eq!(present.state(), MaterialInventoryState::Present);
        assert_eq!(absent.state(), MaterialInventoryState::ExplicitlyAbsent);
        assert_eq!(unresolved.state(), MaterialInventoryState::Unresolved);
        assert_eq!(
            PatchMaterialInventoryMetadata::new(PatchMaterialInventoryMetadataInput {
                patch_id: PatchId::new("patch-0-0").unwrap(),
                material_id: MaterialDefinitionId::new("material:test").unwrap(),
                material_version: 1,
                quantity_basis: MaterialQuantityBasis::AmountOfSubstance,
                source_class: MaterialSourceClass::Unresolved,
                state: MaterialInventoryState::Unresolved,
                status: ParameterStatus::Approved,
                provenance: provenance(),
                required: false,
            }),
            Err(ConfigurationError::PatchMaterialInventoryStateStatusMismatch)
        );
    }

    #[test]
    fn patch_material_inventory_metadata_requires_matching_entry_and_basis() {
        let environment = environment_configuration_with_inventory("material:test", 1);
        assert!(environment.validate_for_run().is_ok());
        let without_metadata = EnvironmentConfiguration::new(
            environment.metadata().clone(),
            environment.parameters().clone(),
            environment.initial_world().clone(),
        )
        .with_patch_condition_metadata(environment.patch_condition_metadata().to_vec())
        .with_patch_phase_volume_metadata(environment.patch_phase_volume_metadata().to_vec());
        assert!(matches!(
            without_metadata.validate_for_run(),
            Err(ConfigurationError::MissingPatchMaterialInventoryMetadata { .. })
        ));
    }

    #[test]
    fn environment_configuration_pins_immutable_versions_and_world() {
        let environment = environment_configuration(true);
        assert_eq!(environment.id().as_str(), "environment:baseline");
        assert_eq!(environment.version_id().as_str(), "environment:baseline:v1");
        assert_eq!(environment.schema_version().value(), 1);
        assert_eq!(environment.initial_world().patches().len(), 1);
        assert_eq!(
            environment.parameters().glucose_concentration.status(),
            ParameterStatus::Unresolved
        );
        assert!(environment
            .parameters()
            .glucose_concentration
            .value()
            .is_none());
        assert_eq!(
            environment.validate_for_run(),
            Err(ConfigurationError::UnresolvedRequiredParameter(
                ParameterId::new("parameter:glucose-concentration").unwrap()
            ))
        );
    }

    #[test]
    fn run_configuration_pins_exact_environment_model_catalog_and_schema_versions() {
        let environment = environment_configuration(false);
        let run = RunConfiguration::new(RunId::new("run:001").unwrap(), 42, &environment).unwrap();
        assert_eq!(run.run_id().as_str(), "run:001");
        assert_eq!(run.seed(), 42);
        assert_eq!(
            run.configuration_version_id().as_str(),
            "environment:baseline:v1"
        );
        assert_eq!(run.model_version_id().as_str(), "model:v1");
        assert_eq!(run.catalog_version_id().as_str(), "catalog:v1");
        assert_eq!(run.environment_schema_version().value(), 1);
    }

    #[test]
    fn unresolved_required_parameter_blocks_run_initialization() {
        let environment = environment_configuration(true);
        assert_eq!(
            crate::SimulationConfig::new(RunId::new("blocked-run").unwrap(), 1, &environment,)
                .unwrap_err(),
            crate::SimulationError::InvalidConfiguration(
                ConfigurationError::UnresolvedRequiredParameter(
                    ParameterId::new("parameter:glucose-concentration").unwrap()
                )
            )
        );
    }

    #[test]
    fn run_configuration_rejects_each_changed_environment_version_pin() {
        let environment = environment_configuration(false);
        let run =
            RunConfiguration::new(RunId::new("pin-matrix-run").unwrap(), 11, &environment).unwrap();

        let variants = [
            EnvironmentConfiguration::new(
                EnvironmentConfigurationMetadata::new(
                    ConfigurationId::new("environment:other").unwrap(),
                    environment.version_id().clone(),
                    environment.model_version_id().clone(),
                    environment.catalog_version_id().clone(),
                    environment.schema_version(),
                    environment.profile_id().clone(),
                )
                .unwrap(),
                environment.parameters().clone(),
                environment.initial_world().clone(),
            ),
            EnvironmentConfiguration::new(
                EnvironmentConfigurationMetadata::new(
                    environment.id().clone(),
                    ConfigurationVersionId::new("environment:baseline:v2").unwrap(),
                    environment.model_version_id().clone(),
                    environment.catalog_version_id().clone(),
                    environment.schema_version(),
                    environment.profile_id().clone(),
                )
                .unwrap(),
                environment.parameters().clone(),
                environment.initial_world().clone(),
            ),
            EnvironmentConfiguration::new(
                EnvironmentConfigurationMetadata::new(
                    environment.id().clone(),
                    environment.version_id().clone(),
                    ModelVersionId::new("model:v2").unwrap(),
                    environment.catalog_version_id().clone(),
                    environment.schema_version(),
                    environment.profile_id().clone(),
                )
                .unwrap(),
                environment.parameters().clone(),
                environment.initial_world().clone(),
            ),
            EnvironmentConfiguration::new(
                EnvironmentConfigurationMetadata::new(
                    environment.id().clone(),
                    environment.version_id().clone(),
                    environment.model_version_id().clone(),
                    CatalogVersionId::new("catalog:v2").unwrap(),
                    environment.schema_version(),
                    environment.profile_id().clone(),
                )
                .unwrap(),
                environment.parameters().clone(),
                environment.initial_world().clone(),
            ),
            EnvironmentConfiguration::new(
                EnvironmentConfigurationMetadata::new(
                    environment.id().clone(),
                    environment.version_id().clone(),
                    environment.model_version_id().clone(),
                    environment.catalog_version_id().clone(),
                    SchemaVersion::new(2),
                    environment.profile_id().clone(),
                )
                .unwrap(),
                environment.parameters().clone(),
                environment.initial_world().clone(),
            ),
            EnvironmentConfiguration::new(
                EnvironmentConfigurationMetadata::new(
                    environment.id().clone(),
                    environment.version_id().clone(),
                    environment.model_version_id().clone(),
                    environment.catalog_version_id().clone(),
                    environment.schema_version(),
                    ProfileId::new("profile:other").unwrap(),
                )
                .unwrap(),
                environment.parameters().clone(),
                environment.initial_world().clone(),
            ),
        ];

        assert!(run.matches_environment(&environment));
        for variant in variants {
            assert!(!run.matches_environment(&variant));
        }
    }

    #[test]
    fn selected_profile_must_match_every_parameter_provenance_scope() {
        let environment = environment_configuration(false);
        let mismatched = EnvironmentConfiguration::new(
            EnvironmentConfigurationMetadata::new(
                environment.id().clone(),
                environment.version_id().clone(),
                environment.model_version_id().clone(),
                environment.catalog_version_id().clone(),
                environment.schema_version(),
                ProfileId::new("profile:another-world").unwrap(),
            )
            .unwrap(),
            environment.parameters().clone(),
            environment.initial_world().clone(),
        );
        assert_eq!(
            mismatched.validate_for_run(),
            Err(ConfigurationError::ProfileScopeMismatch)
        );
    }

    #[test]
    fn vector_parameter_sets_reject_mixed_provenance_profiles() {
        let first = ConfigurationParameter::new(
            ParameterId::new("parameter:first-profile").unwrap(),
            ParameterStatus::Approved,
            Some(LengthMetre::new(1.0).unwrap()),
            provenance(),
            true,
        )
        .unwrap();
        let second = ConfigurationParameter::new(
            ParameterId::new("parameter:second-profile").unwrap(),
            ParameterStatus::Approved,
            Some(LengthMetre::new(2.0).unwrap()),
            ParameterProvenance::new(
                "m",
                "approved developmental board",
                "second profile's independent reference length",
                ProfileId::new("profile:other").unwrap(),
            )
            .unwrap(),
            true,
        )
        .unwrap();

        assert_eq!(
            vec![first, second].profile_id(),
            Err(ConfigurationError::ProfileScopeMismatch)
        );
    }

    #[test]
    fn parameter_sets_reject_duplicate_parameter_ids() {
        let id = ParameterId::new("parameter:duplicate").unwrap();
        let first = ConfigurationParameter::new(
            id.clone(),
            ParameterStatus::Approved,
            Some(LengthMetre::new(1.0).unwrap()),
            provenance(),
            true,
        )
        .unwrap();
        let second = ConfigurationParameter::new(
            id.clone(),
            ParameterStatus::Derived,
            Some(LengthMetre::new(2.0).unwrap()),
            provenance(),
            true,
        )
        .unwrap();
        let parameters = vec![first, second];
        assert_eq!(
            parameters.profile_id(),
            Err(ConfigurationError::DuplicateParameterId(id))
        );
    }

    #[test]
    fn empty_parameter_sets_cannot_initialize_a_run() {
        let environment = environment_configuration(false);
        let empty = EnvironmentConfiguration::new(
            environment.metadata().clone(),
            Vec::<ConfigurationParameter<()>>::new(),
            environment.initial_world().clone(),
        );
        assert_eq!(
            empty.validate_for_run(),
            Err(ConfigurationError::EmptyParameterSet)
        );
    }

    #[test]
    fn rejects_zero_schema_version() {
        let environment = environment_configuration(true);
        assert_eq!(
            EnvironmentConfigurationMetadata::new(
                environment.id().clone(),
                environment.version_id().clone(),
                environment.model_version_id().clone(),
                environment.catalog_version_id().clone(),
                SchemaVersion::new(0),
                environment.profile_id().clone(),
            )
            .unwrap_err(),
            ConfigurationError::ZeroSchemaVersion
        );
    }

    #[test]
    fn initial_material_distribution_recipe_families_have_distinct_stable_keys() {
        use super::MaterialDistributionRecipeFamily as Family;

        let families = [
            Family::Uniform,
            Family::SpatialGradient,
            Family::LocalizedDeposit,
            Family::ExplicitPatchAllocation,
            Family::SeededStochastic,
        ];
        let keys: HashSet<_> = families.into_iter().map(Family::key).collect();
        assert_eq!(keys.len(), 5);
        assert_eq!(Family::Uniform.key(), "uniform");
        assert_eq!(Family::SpatialGradient.key(), "spatial_gradient");
        assert_eq!(Family::LocalizedDeposit.key(), "localized_deposit");
        assert_eq!(
            Family::ExplicitPatchAllocation.key(),
            "explicit_patch_allocation"
        );
        assert_eq!(Family::SeededStochastic.key(), "seeded_stochastic");
    }

    #[test]
    fn material_distribution_recipe_plan_preserves_configured_layer_sequence() {
        use super::{MaterialDistributionRecipeFamily as Family, MaterialDistributionRecipePlan};

        let plan = MaterialDistributionRecipePlan::new(vec![
            Family::Uniform,
            Family::LocalizedDeposit,
            Family::SeededStochastic,
        ]);

        assert_eq!(
            plan.layers(),
            &[
                Family::Uniform,
                Family::LocalizedDeposit,
                Family::SeededStochastic,
            ]
        );
    }

    #[test]
    fn material_distribution_recipe_plan_preserves_repeated_family_instances() {
        use super::{MaterialDistributionRecipeFamily as Family, MaterialDistributionRecipePlan};

        let plan = MaterialDistributionRecipePlan::new(vec![
            Family::Uniform,
            Family::LocalizedDeposit,
            Family::Uniform,
        ]);

        assert_eq!(
            plan.layers(),
            &[Family::Uniform, Family::LocalizedDeposit, Family::Uniform]
        );
    }
}
