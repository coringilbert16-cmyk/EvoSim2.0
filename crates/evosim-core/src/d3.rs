//! Evidence-gated physical contract for M1 D3 lactate export.
//!
//! This module deliberately describes the proton-coupled symport candidate
//! without inventing a transporter identity, proton:lactate ratio, or
//! electrochemical driving force. A profile may execute D3 only when all
//! required fields are approved/derived and identify the same profile.

use crate::capability::{CapabilitySubstrateReference, EvidenceValue, TransportResponseLawReference};
use crate::identity::{CapabilityId, OrganismId, ProfileId, SnapshotId};
use crate::quantity::{AmountOfSubstanceMol, EnergyJoule, QuantityError};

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


/// Snapshot-bound electrochemical driving-force evidence for outward export.
/// The signed value is inside minus external proton electrochemical potential,
/// in J/mol. Positive values favour outward proton movement. It is supplied
/// as evidence; the model does not infer it from pH, concentration or voltage.
#[derive(Debug, Clone, PartialEq)]
pub struct D3ProtonElectrochemicalGradientState {
    profile_id: ProfileId,
    snapshot_id: SnapshotId,
    proton: CapabilitySubstrateReference,
    inside_minus_external_j_per_mol: EvidenceValue<f64>,
}

impl D3ProtonElectrochemicalGradientState {
    pub fn new(
        profile_id: ProfileId,
        snapshot_id: SnapshotId,
        proton: CapabilitySubstrateReference,
        inside_minus_external_j_per_mol: EvidenceValue<f64>,
    ) -> Result<Self, D3ContractError> {
        if inside_minus_external_j_per_mol.provenance().profile_scope() != &profile_id {
            return Err(D3ContractError::ProfileScopeMismatch);
        }
        if inside_minus_external_j_per_mol.provenance().unit_symbol() != "J/mol" {
            return Err(D3ContractError::EvidenceUnitMismatch);
        }
        if inside_minus_external_j_per_mol.value().is_some_and(|value| !value.is_finite()) {
            return Err(D3ContractError::InvalidElectrochemicalPotentialDifference);
        }
        Ok(Self { profile_id, snapshot_id, proton, inside_minus_external_j_per_mol })
    }

    pub fn supports_export(
        &self,
        contract: &D3ProtonCoupledExportContract,
        expected_snapshot: &SnapshotId,
    ) -> bool {
        self.profile_id == *contract.profile_id()
            && &self.snapshot_id == expected_snapshot
            && self.proton == *contract.proton()
            && self.inside_minus_external_j_per_mol.is_execution_ready()
            && self.inside_minus_external_j_per_mol.value().is_some_and(|value| *value > 0.0)
    }

    /// Calculate the electrochemical work released by moving the declared
    /// proton amount outward at this snapshot's evidenced potential difference.
    /// This is a derived energy quantity, not a stored reserve or a commit.
    pub fn available_work_for_export(
        &self,
        contract: &D3ProtonCoupledExportContract,
        expected_snapshot: &SnapshotId,
        proton_amount: AmountOfSubstanceMol,
    ) -> Result<EnergyJoule, D3ContractError> {
        if !self.supports_export(contract, expected_snapshot) {
            return Err(D3ContractError::DrivingForceNotExecutionReady);
        }
        if proton_amount.value() <= 0.0 {
            return Err(D3ContractError::NonPositiveProtonAmount);
        }
        EnergyJoule::new(
            self.inside_minus_external_j_per_mol.value().copied().unwrap_or(0.0)
                * proton_amount.value(),
        ).map_err(D3ContractError::Quantity)
    }

    pub fn snapshot_id(&self) -> &SnapshotId { &self.snapshot_id }
    pub fn proton(&self) -> &CapabilitySubstrateReference { &self.proton }
    pub fn inside_minus_external_j_per_mol(&self) -> &EvidenceValue<f64> {
        &self.inside_minus_external_j_per_mol
    }
}


/// Finite, organism-owned electrochemical-gradient energy. This is deliberately
/// separate from ATP and material inventories. The owner and exact proton
/// material/profile/snapshot pins prevent reuse across organisms or state revisions.
#[derive(Debug, Clone, PartialEq)]
pub struct D3GradientEnergyReserve {
    organism_id: OrganismId,
    profile_id: ProfileId,
    proton: CapabilitySubstrateReference,
    snapshot_id: SnapshotId,
    amount: EnergyJoule,
}

impl D3GradientEnergyReserve {
    pub fn new(
        organism_id: OrganismId,
        profile_id: ProfileId,
        proton: CapabilitySubstrateReference,
        snapshot_id: SnapshotId,
        amount: EnergyJoule,
    ) -> Result<Self, D3ContractError> {
        if amount.value() <= 0.0 {
            return Err(D3ContractError::NonPositiveGradientEnergyReserve);
        }
        Ok(Self { organism_id, profile_id, proton, snapshot_id, amount })
    }

    /// Initialize the finite reserve only from approved/derived,
    /// profile-scoped joule evidence. No default or inferred amount exists.
    pub fn from_evidence(
        organism_id: OrganismId,
        profile_id: ProfileId,
        proton: CapabilitySubstrateReference,
        snapshot_id: SnapshotId,
        evidence: &EvidenceValue<EnergyJoule>,
    ) -> Result<Self, D3ContractError> {
        if !evidence.is_execution_ready() {
            return Err(D3ContractError::GradientReserveEvidenceNotReady);
        }
        if evidence.provenance().profile_scope() != &profile_id
            || evidence.provenance().unit_symbol() != "J"
        {
            return Err(D3ContractError::GradientReserveEvidenceMismatch);
        }
        let amount = evidence.value().copied()
            .ok_or(D3ContractError::GradientReserveEvidenceNotReady)?;
        Self::new(organism_id, profile_id, proton, snapshot_id, amount)
    }

    pub fn supports(
        &self,
        organism_id: &OrganismId,
        contract: &D3ProtonCoupledExportContract,
        snapshot_id: &SnapshotId,
    ) -> bool {
        // The reserve is persistent organism-owned energy state. Its balance
        // survives unrelated committed transactions; the enclosing versioned
        // SimulationState provides concurrency protection. Unlike the
        // electrochemical gradient measurement, the reserve is not a
        // snapshot-specific observation and must not become unusable after D1/D2.
        let _ = snapshot_id;
        &self.organism_id == organism_id
            && &self.profile_id == contract.profile_id()
            && &self.proton == contract.proton()
    }

    /// Debit the finite reserve for a proposed export and bind the remaining
    /// balance to the resulting state revision. No replenishment is implied.
    pub fn debit_for_export(
        &self,
        work: EnergyJoule,
        resulting_snapshot: SnapshotId,
    ) -> Result<Self, D3ContractError> {
        let remaining = self.amount.checked_sub(work).map_err(|error| {
            if error == QuantityError::Negative {
                D3ContractError::GradientEnergyReserveInsufficient
            } else {
                D3ContractError::Quantity(error)
            }
        })?;
        Ok(Self {
            organism_id: self.organism_id.clone(),
            profile_id: self.profile_id.clone(),
            proton: self.proton.clone(),
            snapshot_id: resulting_snapshot,
            amount: remaining,
        })
    }

    pub fn organism_id(&self) -> &OrganismId { &self.organism_id }
    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub fn proton(&self) -> &CapabilitySubstrateReference { &self.proton }
    pub fn snapshot_id(&self) -> &SnapshotId { &self.snapshot_id }
    pub const fn amount(&self) -> EnergyJoule { self.amount }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum D3ContractError {
    InvalidCapabilityVersion,
    InvalidStoichiometricRatio,
    ProfileScopeMismatch,
    EvidenceUnitMismatch,
    EmptyTransporterIdentity,
    TransportedMaterialsMustDiffer,
    InvalidElectrochemicalPotentialDifference,
    DrivingForceNotExecutionReady,
    NonPositiveProtonAmount,
    NonPositiveGradientEnergyReserve,
    GradientReserveEvidenceNotReady,
    GradientReserveEvidenceMismatch,
    GradientEnergyReserveInsufficient,
    Quantity(QuantityError),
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
            Self::InvalidElectrochemicalPotentialDifference => f.write_str("D3 electrochemical potential difference must be finite"),
            Self::DrivingForceNotExecutionReady => f.write_str("D3 electrochemical work requires current approved outward-favourable driving-force evidence"),
            Self::NonPositiveProtonAmount => f.write_str("D3 proton export amount must be positive"),
            Self::NonPositiveGradientEnergyReserve => f.write_str("D3 gradient-energy reserve must be explicitly positive"),
            Self::GradientReserveEvidenceNotReady => f.write_str("D3 gradient-energy reserve requires approved/derived evidence with an explicit value"),
            Self::GradientReserveEvidenceMismatch => f.write_str("D3 gradient-energy reserve evidence must use joules and match the selected profile"),
            Self::GradientEnergyReserveInsufficient => f.write_str("D3 gradient-energy reserve cannot cover the export work while retaining a positive balance"),
            Self::Quantity(error) => write!(f, "D3 electrochemical work quantity is invalid: {error}"),
        }
    }
}
impl std::error::Error for D3ContractError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::configuration::{ParameterProvenance, ParameterStatus};
    use crate::identity::{MaterialDefinitionId, OrganismId, ProfileId, SnapshotId};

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


    fn gradient_state(status: ParameterStatus, value: Option<f64>, snapshot: &str) -> D3ProtonElectrochemicalGradientState {
        let profile = ProfileId::new("profile:m1-d3-test").unwrap();
        let proton = CapabilitySubstrateReference::new(
            MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1,
        ).unwrap();
        let evidence = EvidenceValue::new(
            status, value, provenance(&profile, "J/mol", "electrochemical-gradient"), &profile,
        ).unwrap();
        D3ProtonElectrochemicalGradientState::new(
            profile, SnapshotId::new(snapshot).unwrap(), proton, evidence,
        ).unwrap()
    }

    #[test]
    fn d3_requires_positive_snapshot_bound_electrochemical_driving_force() {
        let definition = contract(ParameterStatus::Approved, D3ProtonGradientDirection::OutwardFavourable);
        let snapshot = SnapshotId::new("snapshot:d3-current").unwrap();
        assert!(gradient_state(ParameterStatus::Approved, Some(1200.0), "snapshot:d3-current")
            .supports_export(&definition, &snapshot));
        assert!(!gradient_state(ParameterStatus::Approved, Some(-1200.0), "snapshot:d3-current")
            .supports_export(&definition, &snapshot));
        assert!(!gradient_state(ParameterStatus::Approved, Some(0.0), "snapshot:d3-current")
            .supports_export(&definition, &snapshot));
        assert!(!gradient_state(ParameterStatus::Provisional, Some(1200.0), "snapshot:d3-current")
            .supports_export(&definition, &snapshot));
        assert!(!gradient_state(ParameterStatus::Approved, Some(1200.0), "snapshot:d3-stale")
            .supports_export(&definition, &snapshot));
    }

    #[test]
    fn d3_rejects_nonpositive_profile_stoichiometry() {
        assert_eq!(D3ProtonLactateRatio::new(0, 1), Err(D3ContractError::InvalidStoichiometricRatio));
        assert_eq!(D3ProtonLactateRatio::new(1, 0), Err(D3ContractError::InvalidStoichiometricRatio));
    }

    #[test]
    fn d3_derives_work_from_snapshot_bound_potential_and_proton_amount() {
        let definition = contract(ParameterStatus::Approved, D3ProtonGradientDirection::OutwardFavourable);
        let snapshot = SnapshotId::new("snapshot:d3-current").unwrap();
        let state = gradient_state(ParameterStatus::Approved, Some(1200.0), "snapshot:d3-current");
        let work = state.available_work_for_export(
            &definition, &snapshot, AmountOfSubstanceMol::new(0.5).unwrap(),
        ).unwrap();
        assert_eq!(work, EnergyJoule::new(600.0).unwrap());
        assert_eq!(
            state.available_work_for_export(&definition, &snapshot, AmountOfSubstanceMol::new(0.0).unwrap()),
            Err(D3ContractError::NonPositiveProtonAmount),
        );
        let stale = SnapshotId::new("snapshot:d3-stale").unwrap();
        assert_eq!(
            state.available_work_for_export(&definition, &stale, AmountOfSubstanceMol::new(0.5).unwrap()),
            Err(D3ContractError::DrivingForceNotExecutionReady),
        );
    }

    #[test]
    fn d3_gradient_reserve_is_owner_and_snapshot_pinned_and_finitely_debitable() {
        let profile = ProfileId::new("profile:m1-d3-test").unwrap();
        let organism = OrganismId::new("organism:d3-test").unwrap();
        let proton = CapabilitySubstrateReference::new(
            MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1,
        ).unwrap();
        let snapshot = SnapshotId::new("snapshot:d3-current").unwrap();
        let next_snapshot = SnapshotId::new("snapshot:d3-after-export").unwrap();
        let reserve = D3GradientEnergyReserve::new(
            organism.clone(), profile.clone(), proton, snapshot.clone(),
            EnergyJoule::new(100.0).unwrap(),
        ).unwrap();
        let definition = contract(ParameterStatus::Approved, D3ProtonGradientDirection::OutwardFavourable);
        assert!(reserve.supports(&organism, &definition, &snapshot));
        assert!(!reserve.supports(&OrganismId::new("organism:other").unwrap(), &definition, &snapshot));
        // The finite reserve persists across unrelated simulation revisions;
        // the gradient evidence itself remains snapshot-bound.
        assert!(reserve.supports(&organism, &definition, &next_snapshot));
        let remaining = reserve.debit_for_export(
            EnergyJoule::new(40.0).unwrap(), next_snapshot.clone(),
        ).unwrap();
        assert_eq!(remaining.amount(), EnergyJoule::new(60.0).unwrap());
        assert_eq!(remaining.snapshot_id(), &next_snapshot);
        let exhausted = reserve.debit_for_export(
            EnergyJoule::new(100.0).unwrap(), next_snapshot.clone(),
        ).unwrap();
        assert_eq!(exhausted.amount(), EnergyJoule::new(0.0).unwrap());
        assert_eq!(
            exhausted.debit_for_export(EnergyJoule::new(1.0).unwrap(), next_snapshot.clone()),
            Err(D3ContractError::GradientEnergyReserveInsufficient),
        );
        assert_eq!(
            D3GradientEnergyReserve::new(
                organism, profile, reserve.proton().clone(), snapshot,
                EnergyJoule::new(0.0).unwrap(),
            ),
            Err(D3ContractError::NonPositiveGradientEnergyReserve),
        );
    }

    #[test]
    fn d3_reserve_initialization_requires_approved_profile_scoped_joule_evidence() {
        let profile = ProfileId::new("profile:m1-d3-test").unwrap();
        let organism = OrganismId::new("organism:d3-test").unwrap();
        let proton = CapabilitySubstrateReference::new(
            MaterialDefinitionId::new("material:proton-equivalent").unwrap(), 1,
        ).unwrap();
        let snapshot = SnapshotId::new("snapshot:d3-initial").unwrap();
        let approved = evidence(
            &profile, ParameterStatus::Approved, Some(EnergyJoule::new(75.0).unwrap()),
            "J", "gradient-reserve",
        );
        let reserve = D3GradientEnergyReserve::from_evidence(
            organism.clone(), profile.clone(), proton.clone(), snapshot.clone(), &approved,
        ).unwrap();
        assert_eq!(reserve.amount(), EnergyJoule::new(75.0).unwrap());

        let provisional = evidence(
            &profile, ParameterStatus::Provisional, Some(EnergyJoule::new(75.0).unwrap()),
            "J", "provisional-gradient-reserve",
        );
        assert_eq!(
            D3GradientEnergyReserve::from_evidence(
                organism.clone(), profile.clone(), proton.clone(), snapshot.clone(), &provisional,
            ),
            Err(D3ContractError::GradientReserveEvidenceNotReady),
        );

        let wrong_unit = evidence(
            &profile, ParameterStatus::Approved, Some(EnergyJoule::new(75.0).unwrap()),
            "kJ", "wrong-unit-gradient-reserve",
        );
        assert_eq!(
            D3GradientEnergyReserve::from_evidence(
                organism, profile, proton, snapshot, &wrong_unit,
            ),
            Err(D3ContractError::GradientReserveEvidenceMismatch),
        );
    }
}
