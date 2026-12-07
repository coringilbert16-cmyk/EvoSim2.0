//! Evidence-gated physical contract for M1 D3 lactate export.
//!
//! This module deliberately describes the proton-coupled symport candidate
//! without inventing a transporter identity, proton:lactate ratio, or
//! electrochemical driving force. A profile may execute D3 only when all
//! required fields are approved/derived and identify the same profile.

use crate::capability::{CapabilitySubstrateReference, EvidenceValue, TransportResponseLawReference};
use crate::configuration::ParameterStatus;
use crate::identity::{CapabilityId, ProfileId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum D3ProtonGradientDirection {
    OutwardFavourable,
    InwardFavourable,
    NoNetDrivingForce,
}

/// Exact positive molar ratio: proton equivalents transported per lactate
/// equivalent exported. It is profile evidence, not a universal constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct D3ProtonLactateRatio {
    protons: u32,
    lactate: u32,
}

impl D3ProtonLactateRatio {
    pub fn new(protons: u32, lactate: u32) -> Result<Self, D3ContractError> {
        if protons == 0 || lactate == 0 {
            return Err(D3ContractError::InvalidStoichiometricRatio);
        }
        Ok(Self { protons, lactate })
    }
    pub const fn protons(self) -> u32 { self.protons }
    pub const fn lactate(self) -> u32 { self.lactate }
}

/// Profile-pinned D3 candidate. The capability substrate references identify
/// the transported lactate and proton materials at exact catalog versions.
#[derive(Debug, Clone, PartialEq)]
pub struct D3ProtonCoupledExportContract {
    profile_id: ProfileId,
    capability_id: CapabilityId,
    capability_version: u32,
    lactate: CapabilitySubstrateReference,
    proton: CapabilitySubstrateReference,
    transporter_identity: EvidenceValue<String>,
    proton_per_lactate: EvidenceValue<D3ProtonLactateRatio>,
    proton_gradient: EvidenceValue<D3ProtonGradientDirection>,
    response_law: EvidenceValue<TransportResponseLawReference>,
}

impl D3ProtonCoupledExportContract {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        profile_id: ProfileId,
        capability_id: CapabilityId,
        capability_version: u32,
        lactate: CapabilitySubstrateReference,
        proton: CapabilitySubstrateReference,
        transporter_identity: EvidenceValue<String>,
        proton_per_lactate: EvidenceValue<D3ProtonLactateRatio>,
        proton_gradient: EvidenceValue<D3ProtonGradientDirection>,
        response_law: EvidenceValue<TransportResponseLawReference>,
    ) -> Result<Self, D3ContractError> {
        if capability_version == 0 { return Err(D3ContractError::InvalidCapabilityVersion); }
        for evidence in [&transporter_identity.provenance(), &proton_per_lactate.provenance(),
            &proton_gradient.provenance(), &response_law.provenance()] {
            if evidence.profile_scope() != &profile_id {
                return Err(D3ContractError::ProfileScopeMismatch);
            }
        }
        if transporter_identity.provenance().unit_symbol() != "1"
            || proton_per_lactate.provenance().unit_symbol() != "mol/mol"
            || proton_gradient.provenance().unit_symbol() != "direction"
            || response_law.provenance().unit_symbol() != "1" {
            return Err(D3ContractError::EvidenceUnitMismatch);
        }
        if transporter_identity.value().is_some_and(|value| value.trim().is_empty()) {
            return Err(D3ContractError::EmptyTransporterIdentity);
        }
        if lactate == proton { return Err(D3ContractError::TransportedMaterialsMustDiffer); }
        Ok(Self { profile_id, capability_id, capability_version, lactate, proton,
            transporter_identity, proton_per_lactate, proton_gradient, response_law })
    }

    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub fn capability_id(&self) -> &CapabilityId { &self.capability_id }
    pub const fn capability_version(&self) -> u32 { self.capability_version }
    pub fn lactate(&self) -> &CapabilitySubstrateReference { &self.lactate }
    pub fn proton(&self) -> &CapabilitySubstrateReference { &self.proton }
    pub fn transporter_identity(&self) -> &EvidenceValue<String> { &self.transporter_identity }
    pub fn proton_per_lactate(&self) -> &EvidenceValue<D3ProtonLactateRatio> { &self.proton_per_lactate }
    pub fn proton_gradient(&self) -> &EvidenceValue<D3ProtonGradientDirection> { &self.proton_gradient }
    pub fn response_law(&self) -> &EvidenceValue<TransportResponseLawReference> { &self.response_law }

    /// Fail-closed execution gate. This does not calculate a flux or ATP cost:
    /// it only says the selected profile has complete evidence to do so.
    pub fn is_execution_ready(&self) -> bool {
        self.transporter_identity.is_execution_ready()
            && self.proton_per_lactate.is_execution_ready()
            && self.proton_gradient.is_execution_ready()
            && self.response_law.is_execution_ready()
            && self.proton_gradient.value() == Some(&D3ProtonGradientDirection::OutwardFavourable)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum D3ContractError {
    InvalidCapabilityVersion,
    InvalidStoichiometricRatio,
    ProfileScopeMismatch,
    EvidenceUnitMismatch,
    EmptyTransporterIdentity,
    TransportedMaterialsMustDiffer,
}
impl std::fmt::Display for D3ContractError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCapabilityVersion => f.write_str("D3 capability version must be positive"),
            Self::InvalidStoichiometricRatio => f.write_str("D3 proton:lactate ratio must be positive"),
            Self::ProfileScopeMismatch => f.write_str("D3 evidence must be scoped to the selected profile"),
            Self::EvidenceUnitMismatch => f.write_str("D3 evidence has an incompatible declared unit"),
            Self::EmptyTransporterIdentity => f.write_str("resolved D3 transporter identity must not be blank"),
            Self::TransportedMaterialsMustDiffer => f.write_str("D3 lactate and proton material references must differ"),
        }
    }
}
impl std::error::Error for D3ContractError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::configuration::{ParameterProvenance, ParameterStatus};
    use crate::identity::{MaterialDefinitionId, ProfileId};

    fn provenance(profile: &ProfileId, unit: &str, label: &str) -> ParameterProvenance {
        ParameterProvenance::new(unit, format!("evidence:{label}"),
            format!("profile-specific D3 evidence: {label}"), profile.clone()).unwrap()
    }

    fn evidence<T>(profile: &ProfileId, status: ParameterStatus, value: Option<T>, unit: &str, label: &str) -> EvidenceValue<T> {
        EvidenceValue::new(status, value, provenance(profile, unit, label), profile).unwrap()
    }

    fn contract(status: ParameterStatus, gradient: D3ProtonGradientDirection) -> D3ProtonCoupledExportContract {
        let profile = ProfileId::new("profile:m1-d3-test").unwrap();
        D3ProtonCoupledExportContract::new(
            profile.clone(),
            CapabilityId::new("capability:d3-lactate-export").unwrap(),
            1,
            CapabilitySubstrateReference::new(MaterialDefinitionId::new("material:lactate-equivalent").unwrap(), 1).unwrap(),
            CapabilitySubstrateReference::new(MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1).unwrap(),
            evidence(&profile, status, Some("profile-defined-transporter".to_owned()), "1", "transporter"),
            evidence(&profile, status, Some(D3ProtonLactateRatio::new(1, 1).unwrap()), "mol/mol", "coupling-ratio"),
            evidence(&profile, status, Some(gradient), "direction", "proton-gradient"),
            evidence(&profile, status, Some(TransportResponseLawReference::new("law:d3-proton-coupled-export", 1,
                "profile-defined supported gradient and concentration domain").unwrap()), "1", "response-law"),
        ).unwrap()
    }

    #[test]
    fn d3_requires_approved_or_derived_transport_and_coupling_evidence() {
        assert!(!contract(ParameterStatus::Provisional, D3ProtonGradientDirection::OutwardFavourable).is_execution_ready());
        assert!(contract(ParameterStatus::Approved, D3ProtonGradientDirection::OutwardFavourable).is_execution_ready());
        assert!(contract(ParameterStatus::Derived, D3ProtonGradientDirection::OutwardFavourable).is_execution_ready());
    }

    #[test]
    fn d3_blocks_when_proton_gradient_does_not_drive_export() {
        assert!(!contract(ParameterStatus::Approved, D3ProtonGradientDirection::InwardFavourable).is_execution_ready());
        assert!(!contract(ParameterStatus::Approved, D3ProtonGradientDirection::NoNetDrivingForce).is_execution_ready());
    }

    #[test]
    fn d3_rejects_nonpositive_profile_stoichiometry() {
        assert_eq!(D3ProtonLactateRatio::new(0, 1), Err(D3ContractError::InvalidStoichiometricRatio));
        assert_eq!(D3ProtonLactateRatio::new(1, 0), Err(D3ContractError::InvalidStoichiometricRatio));
    }
}
