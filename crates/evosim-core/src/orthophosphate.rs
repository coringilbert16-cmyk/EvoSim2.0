//! Snapshot-bound ideal acid/base speciation for a finite orthophosphate pool.
//!
//! Dissociation constants are supplied as profile-scoped approved/derived
//! evidence. This module does not hardcode pKa values, infer pH, replenish
//! phosphate, or select a transporter. The caller supplies the exact local
//! patch pH and total phosphate amount for the pinned snapshot.

use std::fmt;

use crate::{
    capability::EvidenceValue,
    identity::{PatchId, ProfileId, SnapshotId},
    quantity::{AmountOfSubstanceMol, PhValue},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrthophosphateSpecies {
    PhosphoricAcidH3Po4,
    DihydrogenPhosphateH2Po4,
    HydrogenPhosphateHPo4,
    PhosphatePo4,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OrthophosphateDissociationConstants {
    profile_id: ProfileId,
    pka1: f64,
    pka2: f64,
    pka3: f64,
}

impl OrthophosphateDissociationConstants {
    pub fn from_evidence(
        profile_id: ProfileId,
        pka1: &EvidenceValue<f64>,
        pka2: &EvidenceValue<f64>,
        pka3: &EvidenceValue<f64>,
    ) -> Result<Self, OrthophosphateSpeciationError> {
        for evidence in [pka1, pka2, pka3] {
            if !evidence.is_execution_ready() {
                return Err(OrthophosphateSpeciationError::DissociationEvidenceNotReady);
            }
            if evidence.provenance().profile_scope() != &profile_id {
                return Err(OrthophosphateSpeciationError::ProfileScopeMismatch);
            }
        }
        let pka1 = *pka1.value().ok_or(OrthophosphateSpeciationError::DissociationEvidenceNotReady)?;
        let pka2 = *pka2.value().ok_or(OrthophosphateSpeciationError::DissociationEvidenceNotReady)?;
        let pka3 = *pka3.value().ok_or(OrthophosphateSpeciationError::DissociationEvidenceNotReady)?;
        if [pka1, pka2, pka3].iter().any(|value| !value.is_finite())
            || !(pka1 < pka2 && pka2 < pka3)
        {
            return Err(OrthophosphateSpeciationError::InvalidDissociationConstants);
        }
        Ok(Self { profile_id, pka1, pka2, pka3 })
    }

    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub const fn pka_values(&self) -> (f64, f64, f64) { (self.pka1, self.pka2, self.pka3) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OrthophosphateSpeciationState {
    profile_id: ProfileId,
    snapshot_id: SnapshotId,
    patch_id: PatchId,
    ph: PhValue,
    total: AmountOfSubstanceMol,
    h3po4: AmountOfSubstanceMol,
    h2po4: AmountOfSubstanceMol,
    hpo4: AmountOfSubstanceMol,
    po4: AmountOfSubstanceMol,
    proton_equivalents_bound: AmountOfSubstanceMol,
}

impl OrthophosphateSpeciationState {
    pub fn derive(
        profile_id: ProfileId,
        snapshot_id: SnapshotId,
        patch_id: PatchId,
        total: AmountOfSubstanceMol,
        ph: PhValue,
        constants: &OrthophosphateDissociationConstants,
    ) -> Result<Self, OrthophosphateSpeciationError> {
        if &profile_id != constants.profile_id() {
            return Err(OrthophosphateSpeciationError::ProfileScopeMismatch);
        }
        let total_value = total.value();
        if !total_value.is_finite() || total_value < 0.0 {
            return Err(OrthophosphateSpeciationError::InvalidTotalAmount);
        }

        // Fractional distribution for H3PO4 ⇌ H+ + H2PO4- ⇌
        // 2H+ + HPO4^2- ⇌ 3H+ + PO4^3-. pKa inputs are conditional
        // constants supplied for this profile's environmental chemistry.
        let hydrogen = 10_f64.powf(-ph.value());
        let ka1 = 10_f64.powf(-constants.pka1);
        let ka2 = 10_f64.powf(-constants.pka2);
        let ka3 = 10_f64.powf(-constants.pka3);
        let h2 = hydrogen * hydrogen;
        let h3 = h2 * hydrogen;
        let ka12 = ka1 * ka2;
        let ka123 = ka12 * ka3;
        let denominator = h3 + ka1 * h2 + ka12 * hydrogen + ka123;
        if !denominator.is_finite() || denominator <= 0.0 {
            return Err(OrthophosphateSpeciationError::NumericalFailure);
        }
        let fractions = [
            h3 / denominator,
            ka1 * h2 / denominator,
            ka12 * hydrogen / denominator,
            ka123 / denominator,
        ];
        if fractions.iter().any(|fraction| !fraction.is_finite() || *fraction < 0.0) {
            return Err(OrthophosphateSpeciationError::NumericalFailure);
        }
        let amounts = fractions.map(|fraction| total_value * fraction);
        if amounts.iter().any(|amount| !amount.is_finite() || *amount < 0.0) {
            return Err(OrthophosphateSpeciationError::NumericalFailure);
        }
        let proton_equivalents_bound = 3.0 * amounts[0] + 2.0 * amounts[1] + amounts[2];
        if !proton_equivalents_bound.is_finite() || proton_equivalents_bound < 0.0 {
            return Err(OrthophosphateSpeciationError::NumericalFailure);
        }
        let amount = |value| AmountOfSubstanceMol::new(value)
            .map_err(|_| OrthophosphateSpeciationError::NumericalFailure);
        Ok(Self {
            profile_id,
            snapshot_id,
            patch_id,
            ph,
            total,
            h3po4: amount(amounts[0])?,
            h2po4: amount(amounts[1])?,
            hpo4: amount(amounts[2])?,
            po4: amount(amounts[3])?,
            proton_equivalents_bound: amount(proton_equivalents_bound)?,
        })
    }

    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub fn snapshot_id(&self) -> &SnapshotId { &self.snapshot_id }
    pub fn patch_id(&self) -> &PatchId { &self.patch_id }
    pub const fn ph(&self) -> PhValue { self.ph }
    pub const fn total(&self) -> AmountOfSubstanceMol { self.total }
    /// Proton equivalents bound to phosphate relative to fully deprotonated PO4^3-.
    /// The caller must reconcile this with the finite local buffer/proton inventory.
    pub const fn proton_equivalents_bound(&self) -> AmountOfSubstanceMol { self.proton_equivalents_bound }
    pub const fn amount(&self, species: OrthophosphateSpecies) -> AmountOfSubstanceMol {
        match species {
            OrthophosphateSpecies::PhosphoricAcidH3Po4 => self.h3po4,
            OrthophosphateSpecies::DihydrogenPhosphateH2Po4 => self.h2po4,
            OrthophosphateSpecies::HydrogenPhosphateHPo4 => self.hpo4,
            OrthophosphateSpecies::PhosphatePo4 => self.po4,
        }
    }
    pub fn species_amounts(&self) -> [AmountOfSubstanceMol; 4] {
        [self.h3po4, self.h2po4, self.hpo4, self.po4]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrthophosphateSpeciationError {
    DissociationEvidenceNotReady,
    ProfileScopeMismatch,
    InvalidDissociationConstants,
    InvalidTotalAmount,
    NumericalFailure,
}

impl fmt::Display for OrthophosphateSpeciationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DissociationEvidenceNotReady => f.write_str("orthophosphate dissociation constants require approved or derived evidence"),
            Self::ProfileScopeMismatch => f.write_str("orthophosphate dissociation evidence and speciation state must match the exact profile"),
            Self::InvalidDissociationConstants => f.write_str("orthophosphate pKa values must be finite and strictly increasing"),
            Self::InvalidTotalAmount => f.write_str("orthophosphate total amount must be finite and non-negative"),
            Self::NumericalFailure => f.write_str("orthophosphate species distribution could not be represented as finite non-negative amounts"),
        }
    }
}
impl std::error::Error for OrthophosphateSpeciationError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        configuration::{ParameterProvenance, ParameterStatus},
        quantity::AmountOfSubstanceMol,
    };

    fn evidence(profile: &ProfileId, id: &str, value: Option<f64>, status: ParameterStatus) -> EvidenceValue<f64> {
        EvidenceValue::new(
            status,
            value,
            ParameterProvenance::new(
                "dimensionless",
                format!("profile evidence: {id}"),
                "profile-supplied aqueous phosphate dissociation constant",
                profile.clone(),
            ).unwrap(),
            profile,
        ).unwrap()
    }

    fn constants(profile: &ProfileId) -> OrthophosphateDissociationConstants {
        OrthophosphateDissociationConstants::from_evidence(
            profile.clone(),
            &evidence(profile, "parameter:pka1", Some(2.15), ParameterStatus::Approved),
            &evidence(profile, "parameter:pka2", Some(7.20), ParameterStatus::Approved),
            &evidence(profile, "parameter:pka3", Some(12.35), ParameterStatus::Approved),
        ).unwrap()
    }

    #[test]
    fn ph_seven_splits_total_orthophosphate_between_dihydrogen_and_hydrogen_phosphate() {
        let profile = ProfileId::new("profile:phosphate-test").unwrap();
        let state = OrthophosphateSpeciationState::derive(
            profile.clone(),
            SnapshotId::new("snapshot:phosphate-1").unwrap(),
            PatchId::new("patch:phosphate-1").unwrap(),
            AmountOfSubstanceMol::new(1.0).unwrap(),
            PhValue::new(7.0).unwrap(),
            &constants(&profile),
        ).unwrap();
        let amounts = state.species_amounts();
        let sum: f64 = amounts.iter().map(|amount| amount.value()).sum();
        assert!((sum - state.total().value()).abs() < 1.0e-12);
        assert!(state.proton_equivalents_bound().value() > 1.5);
        assert!(state.amount(OrthophosphateSpecies::DihydrogenPhosphateH2Po4).value() > 0.60);
        assert!(state.amount(OrthophosphateSpecies::HydrogenPhosphateHPo4).value() > 0.35);
        assert!(state.amount(OrthophosphateSpecies::PhosphoricAcidH3Po4).value() < 0.001);
        assert!(state.amount(OrthophosphateSpecies::PhosphatePo4).value() < 0.001);
        assert_eq!(state.snapshot_id().as_str(), "snapshot:phosphate-1");
        assert_eq!(state.patch_id().as_str(), "patch:phosphate-1");
    }

    #[test]
    fn orthophosphate_speciation_shifts_to_acid_and_base_species_at_extreme_ph() {
        let profile = ProfileId::new("profile:phosphate-extremes").unwrap();
        let constants = constants(&profile);
        let acidic = OrthophosphateSpeciationState::derive(
            profile.clone(), SnapshotId::new("snapshot:acidic").unwrap(),
            PatchId::new("patch:acidic").unwrap(), AmountOfSubstanceMol::new(1.0).unwrap(),
            PhValue::new(2.0).unwrap(), &constants,
        ).unwrap();
        let basic = OrthophosphateSpeciationState::derive(
            profile, SnapshotId::new("snapshot:basic").unwrap(),
            PatchId::new("patch:basic").unwrap(), AmountOfSubstanceMol::new(1.0).unwrap(),
            PhValue::new(13.0).unwrap(), &constants,
        ).unwrap();
        assert!(acidic.amount(OrthophosphateSpecies::PhosphoricAcidH3Po4).value() > 0.5);
        assert!(basic.amount(OrthophosphateSpecies::PhosphatePo4).value() > 0.8);
    }

    #[test]
    fn unresolved_or_wrong_profile_dissociation_evidence_fails_closed() {
        let profile = ProfileId::new("profile:phosphate-evidence").unwrap();
        let pka1 = evidence(&profile, "parameter:pka1", Some(2.15), ParameterStatus::Approved);
        let pka2 = evidence(&profile, "parameter:pka2", None, ParameterStatus::Unresolved);
        let pka3 = evidence(&profile, "parameter:pka3", Some(12.35), ParameterStatus::Approved);
        assert_eq!(
            OrthophosphateDissociationConstants::from_evidence(profile.clone(), &pka1, &pka2, &pka3).unwrap_err(),
            OrthophosphateSpeciationError::DissociationEvidenceNotReady,
        );
        let other_profile = ProfileId::new("profile:other").unwrap();
        assert_eq!(
            OrthophosphateDissociationConstants::from_evidence(other_profile, &pka1, &pka1, &pka3).unwrap_err(),
            OrthophosphateSpeciationError::ProfileScopeMismatch,
        );
    }

    #[test]
    fn invalid_pka_order_and_zero_total_are_handled_explicitly() {
        let profile = ProfileId::new("profile:phosphate-invalid").unwrap();
        let pka1 = evidence(&profile, "parameter:pka1", Some(7.0), ParameterStatus::Approved);
        let pka2 = evidence(&profile, "parameter:pka2", Some(2.0), ParameterStatus::Approved);
        let pka3 = evidence(&profile, "parameter:pka3", Some(12.0), ParameterStatus::Approved);
        assert_eq!(
            OrthophosphateDissociationConstants::from_evidence(profile.clone(), &pka1, &pka2, &pka3).unwrap_err(),
            OrthophosphateSpeciationError::InvalidDissociationConstants,
        );
        let state = OrthophosphateSpeciationState::derive(
            profile.clone(), SnapshotId::new("snapshot:zero").unwrap(),
            PatchId::new("patch:zero").unwrap(), AmountOfSubstanceMol::new(0.0).unwrap(),
            PhValue::new(7.0).unwrap(), &constants(&profile),
        ).unwrap();
        assert!(state.species_amounts().iter().all(|amount| amount.value() == 0.0));
    }
}
