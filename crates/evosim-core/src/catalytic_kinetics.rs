//! Evidence-bearing catalytic kinetic contracts.
//!
//! This module records the mechanism class, measured turnover/affinity
//! parameters, and the conditions under which they were measured. It does not
//! calculate flux. In particular, evidence measured outside a simulation's
//! temperature or pH domain must not be silently extrapolated into that domain.

use crate::{
    capability::EvidenceValue,
    configuration::{ParameterProvenance, ParameterStatus},
    identity::{CapabilityId, MaterialDefinitionId, ProfileId, TransformationDefinitionId},
    quantity::{ConcentrationMolPerCubicMetre, PhValue, TemperatureKelvin},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalyticMechanism {
    SingleSubstrate,
    SequentialBiBi,
    PingPongBiBi,
    OrderedBiBi,
    MultiSubstrate,
}

impl CatalyticMechanism {
    const fn minimum_substrates(self) -> usize {
        match self {
            Self::SingleSubstrate => 1,
            Self::SequentialBiBi | Self::PingPongBiBi | Self::OrderedBiBi => 2,
            Self::MultiSubstrate => 2,
        }
    }
}

/// Positive catalytic turnover number. The unit is s^-1 and refers to active
/// sites, not whole enzyme complexes or relative expression.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct TurnoverNumberPerSecond(f64);

impl TurnoverNumberPerSecond {
    pub fn new(value: f64) -> Result<Self, CatalyticKineticEvidenceError> {
        if !value.is_finite() || value <= 0.0 {
            return Err(CatalyticKineticEvidenceError::InvalidPositiveParameter);
        }
        Ok(Self(value))
    }

    pub const fn value(self) -> f64 { self.0 }
}

/// Positive Michaelis constant on the canonical mol/m^3 concentration basis.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct MichaelisConstantMolPerCubicMetre(ConcentrationMolPerCubicMetre);

impl MichaelisConstantMolPerCubicMetre {
    pub fn new(
        value: ConcentrationMolPerCubicMetre,
    ) -> Result<Self, CatalyticKineticEvidenceError> {
        if value.value() <= 0.0 {
            return Err(CatalyticKineticEvidenceError::InvalidPositiveParameter);
        }
        Ok(Self(value))
    }

    pub const fn value(self) -> ConcentrationMolPerCubicMetre { self.0 }
}

/// Assay conditions attached to measured kinetic values. Temperature and pH
/// are measurements, not an instruction to extrapolate a rate to other
/// conditions.
#[derive(Debug, Clone, PartialEq)]
pub struct CatalyticAssayConditions {
    temperature: TemperatureKelvin,
    ph: PhValue,
    assay_method: String,
    enzyme_organism: String,
    enzyme_variant: String,
}

impl CatalyticAssayConditions {
    pub fn new(
        temperature: TemperatureKelvin,
        ph: PhValue,
        assay_method: impl Into<String>,
        enzyme_organism: impl Into<String>,
        enzyme_variant: impl Into<String>,
    ) -> Result<Self, CatalyticKineticEvidenceError> {
        let assay_method = assay_method.into();
        let enzyme_organism = enzyme_organism.into();
        let enzyme_variant = enzyme_variant.into();
        if assay_method.trim().is_empty()
            || enzyme_organism.trim().is_empty()
            || enzyme_variant.trim().is_empty()
        {
            return Err(CatalyticKineticEvidenceError::EmptyAssayDescription);
        }
        Ok(Self { temperature, ph, assay_method, enzyme_organism, enzyme_variant })
    }

    pub const fn temperature(&self) -> TemperatureKelvin { self.temperature }
    pub const fn ph(&self) -> PhValue { self.ph }
    pub fn assay_method(&self) -> &str { &self.assay_method }
    pub fn enzyme_organism(&self) -> &str { &self.enzyme_organism }
    pub fn enzyme_variant(&self) -> &str { &self.enzyme_variant }
}

/// A Km measurement bound to one exact substrate material identity/version.
/// The evidence may remain unresolved while the substrate identity is known.
#[derive(Debug, Clone, PartialEq)]
pub struct CatalyticSubstrateAffinity {
    material_id: MaterialDefinitionId,
    material_version: u32,
    michaelis_constant: EvidenceValue<MichaelisConstantMolPerCubicMetre>,
}

impl CatalyticSubstrateAffinity {
    pub fn new(
        material_id: MaterialDefinitionId,
        material_version: u32,
        michaelis_constant: EvidenceValue<MichaelisConstantMolPerCubicMetre>,
        profile_id: &ProfileId,
    ) -> Result<Self, CatalyticKineticEvidenceError> {
        if material_version == 0 {
            return Err(CatalyticKineticEvidenceError::ZeroVersion);
        }
        if michaelis_constant.provenance().profile_scope() != profile_id {
            return Err(CatalyticKineticEvidenceError::ProfileScopeMismatch);
        }
        Ok(Self { material_id, material_version, michaelis_constant })
    }

    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub fn michaelis_constant(&self) -> &EvidenceValue<MichaelisConstantMolPerCubicMetre> {
        &self.michaelis_constant
    }
}

/// Version-pinned, mechanism-aware kinetic evidence for one enzyme activity
/// and one transformation. This is an evidence contract, not an executable
/// rate equation: mechanism-specific constants and rate-law implementation
/// must be completed separately before it can generate a reaction extent.
#[derive(Debug, Clone, PartialEq)]
pub struct CatalyticKineticEvidence {
    capability_id: CapabilityId,
    capability_version: u32,
    transformation_id: TransformationDefinitionId,
    transformation_version: u32,
    profile_id: ProfileId,
    mechanism: CatalyticMechanism,
    turnover_number: EvidenceValue<TurnoverNumberPerSecond>,
    substrate_affinities: Vec<CatalyticSubstrateAffinity>,
    assay_conditions: EvidenceValue<CatalyticAssayConditions>,
}

impl CatalyticKineticEvidence {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        capability_id: CapabilityId,
        capability_version: u32,
        transformation_id: TransformationDefinitionId,
        transformation_version: u32,
        profile_id: ProfileId,
        mechanism: CatalyticMechanism,
        turnover_number: EvidenceValue<TurnoverNumberPerSecond>,
        substrate_affinities: Vec<CatalyticSubstrateAffinity>,
        assay_conditions: EvidenceValue<CatalyticAssayConditions>,
    ) -> Result<Self, CatalyticKineticEvidenceError> {
        if capability_version == 0 || transformation_version == 0 {
            return Err(CatalyticKineticEvidenceError::ZeroVersion);
        }
        if turnover_number.provenance().profile_scope() != &profile_id
            || assay_conditions.provenance().profile_scope() != &profile_id
            || substrate_affinities.iter().any(|item| item.michaelis_constant().provenance().profile_scope() != &profile_id)
        {
            return Err(CatalyticKineticEvidenceError::ProfileScopeMismatch);
        }
        if substrate_affinities.len() < mechanism.minimum_substrates() {
            return Err(CatalyticKineticEvidenceError::InsufficientSubstrateEvidence);
        }
        for (index, item) in substrate_affinities.iter().enumerate() {
            if substrate_affinities[..index].iter().any(|prior| {
                prior.material_id() == item.material_id()
                    && prior.material_version() == item.material_version()
            }) {
                return Err(CatalyticKineticEvidenceError::DuplicateSubstrate);
            }
        }
        let any_measured_parameter = turnover_number.is_resolved()
            || substrate_affinities.iter().any(|item| item.michaelis_constant().is_resolved());
        if any_measured_parameter && !assay_conditions.is_resolved() {
            return Err(CatalyticKineticEvidenceError::AssayConditionsRequired);
        }
        Ok(Self {
            capability_id,
            capability_version,
            transformation_id,
            transformation_version,
            profile_id,
            mechanism,
            turnover_number,
            substrate_affinities,
            assay_conditions,
        })
    }

    pub fn capability_id(&self) -> &CapabilityId { &self.capability_id }
    pub const fn capability_version(&self) -> u32 { self.capability_version }
    pub fn transformation_id(&self) -> &TransformationDefinitionId { &self.transformation_id }
    pub const fn transformation_version(&self) -> u32 { self.transformation_version }
    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub const fn mechanism(&self) -> CatalyticMechanism { self.mechanism }
    pub fn turnover_number(&self) -> &EvidenceValue<TurnoverNumberPerSecond> { &self.turnover_number }
    pub fn substrate_affinities(&self) -> &[CatalyticSubstrateAffinity] { &self.substrate_affinities }
    pub fn assay_conditions(&self) -> &EvidenceValue<CatalyticAssayConditions> { &self.assay_conditions }

    /// Evidence completeness is deliberately distinct from rate-law readiness.
    pub const fn has_measured_turnover_number(&self) -> bool { self.turnover_number.is_resolved() }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalyticKineticEvidenceError {
    ZeroVersion,
    ProfileScopeMismatch,
    InvalidPositiveParameter,
    EmptyAssayDescription,
    InsufficientSubstrateEvidence,
    DuplicateSubstrate,
    AssayConditionsRequired,
}

impl std::fmt::Display for CatalyticKineticEvidenceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroVersion => f.write_str("catalytic kinetic evidence requires positive capability, transformation, and material versions"),
            Self::ProfileScopeMismatch => f.write_str("catalytic kinetic evidence must remain within one exact profile scope"),
            Self::InvalidPositiveParameter => f.write_str("turnover numbers and Michaelis constants must be finite and positive"),
            Self::EmptyAssayDescription => f.write_str("assay method, enzyme organism, and enzyme variant must be identified"),
            Self::InsufficientSubstrateEvidence => f.write_str("the selected catalytic mechanism requires more exact substrate identities"),
            Self::DuplicateSubstrate => f.write_str("a catalytic kinetic record cannot repeat an exact substrate identity/version"),
            Self::AssayConditionsRequired => f.write_str("measured catalytic parameters require their assay temperature, pH, and method context"),
        }
    }
}
impl std::error::Error for CatalyticKineticEvidenceError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::configuration::ParameterProvenance;

    fn provenance(profile: &ProfileId, unit: &str) -> ParameterProvenance {
        ParameterProvenance::new(unit, "test source", "test evidence scope", profile.clone()).unwrap()
    }

    fn unresolved<T>(profile: &ProfileId, unit: &str) -> EvidenceValue<T> {
        EvidenceValue::new(ParameterStatus::Unresolved, None, provenance(profile, unit), profile).unwrap()
    }

    fn affinity(profile: &ProfileId, material: &str) -> CatalyticSubstrateAffinity {
        CatalyticSubstrateAffinity::new(
            MaterialDefinitionId::new(material).unwrap(), 1,
            unresolved(profile, "mol/m^3"), profile,
        ).unwrap()
    }

    #[test]
    fn ping_pong_contract_keeps_exact_substrates_and_unresolved_parameters() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let evidence = CatalyticKineticEvidence::new(
            CapabilityId::new("capability:m1.glmm-catalysis").unwrap(), 1,
            TransformationDefinitionId::new("mvs.pg.glmm_glucosamine_phosphate_mutase").unwrap(), 1,
            profile.clone(), CatalyticMechanism::PingPongBiBi,
            unresolved(&profile, "s^-1"),
            vec![affinity(&profile, "material:glcn6p"), affinity(&profile, "material:glcn16dp")],
            unresolved(&profile, "assay conditions"),
        ).unwrap();
        assert_eq!(evidence.mechanism(), CatalyticMechanism::PingPongBiBi);
        assert!(!evidence.has_measured_turnover_number());
        assert_eq!(evidence.substrate_affinities().len(), 2);
    }

    #[test]
    fn measured_turnover_requires_assay_conditions() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let turnover = EvidenceValue::new(
            ParameterStatus::Derived, Some(TurnoverNumberPerSecond::new(7.9).unwrap()),
            provenance(&profile, "s^-1"), &profile,
        ).unwrap();
        assert_eq!(
            CatalyticKineticEvidence::new(
                CapabilityId::new("capability:m1.glmm-catalysis").unwrap(), 1,
                TransformationDefinitionId::new("mvs.pg.glmm_glucosamine_phosphate_mutase").unwrap(), 1,
                profile.clone(), CatalyticMechanism::PingPongBiBi, turnover,
                vec![affinity(&profile, "material:glcn6p"), affinity(&profile, "material:glcn16dp")],
                unresolved(&profile, "assay conditions"),
            ),
            Err(CatalyticKineticEvidenceError::AssayConditionsRequired),
        );
    }

    #[test]
    fn mechanism_requires_multiple_substrates_and_rejects_duplicates() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let one = affinity(&profile, "material:glcn6p");
        assert_eq!(
            CatalyticKineticEvidence::new(
                CapabilityId::new("capability:m1.glmm-catalysis").unwrap(), 1,
                TransformationDefinitionId::new("mvs.pg.glmm_glucosamine_phosphate_mutase").unwrap(), 1,
                profile.clone(), CatalyticMechanism::PingPongBiBi, unresolved(&profile, "s^-1"),
                vec![one.clone()], unresolved(&profile, "assay conditions"),
            ),
            Err(CatalyticKineticEvidenceError::InsufficientSubstrateEvidence),
        );
        assert_eq!(
            CatalyticKineticEvidence::new(
                CapabilityId::new("capability:m1.glmm-catalysis").unwrap(), 1,
                TransformationDefinitionId::new("mvs.pg.glmm_glucosamine_phosphate_mutase").unwrap(), 1,
                profile.clone(), CatalyticMechanism::PingPongBiBi, unresolved(&profile, "s^-1"),
                vec![one.clone(), one], unresolved(&profile, "assay conditions"),
            ),
            Err(CatalyticKineticEvidenceError::DuplicateSubstrate),
        );
    }
}
