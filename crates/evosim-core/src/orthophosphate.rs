//! Snapshot-bound ideal acid/base speciation for a finite orthophosphate pool.
//!
//! Dissociation constants are supplied as profile-scoped approved/derived
//! evidence. This module does not hardcode pKa values, infer pH, replenish
//! phosphate, or select a transporter. The caller supplies the exact local
//! patch pH and total phosphate amount for the pinned snapshot.

use std::fmt;

use crate::{
    capability::EvidenceValue,
    environment::Patch,
    identity::{PatchId, ProfileId, SnapshotId},
    organism::MaterialDefinitionReference,
    quantity::{AmountOfSubstanceMol, MaterialQuantity, PhValue},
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

/// Exact catalog identities for the four aqueous orthophosphate species.
/// The mapping is profile data: this module does not guess material IDs or versions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrthophosphateMaterialMapping {
    species: [MaterialDefinitionReference; 4],
}

impl OrthophosphateMaterialMapping {
    pub fn new(
        phosphoric_acid: MaterialDefinitionReference,
        dihydrogen_phosphate: MaterialDefinitionReference,
        hydrogen_phosphate: MaterialDefinitionReference,
        phosphate: MaterialDefinitionReference,
    ) -> Result<Self, OrthophosphateSpeciationError> {
        let species = [phosphoric_acid, dihydrogen_phosphate, hydrogen_phosphate, phosphate];
        for i in 0..species.len() {
            if species[..i].iter().any(|prior| prior == &species[i]) {
                return Err(OrthophosphateSpeciationError::DuplicateMaterialMapping);
            }
        }
        Ok(Self { species })
    }

    pub fn material(&self, species: OrthophosphateSpecies) -> &MaterialDefinitionReference {
        &self.species[match species {
            OrthophosphateSpecies::PhosphoricAcidH3Po4 => 0,
            OrthophosphateSpecies::DihydrogenPhosphateH2Po4 => 1,
            OrthophosphateSpecies::HydrogenPhosphateHPo4 => 2,
            OrthophosphateSpecies::PhosphatePo4 => 3,
        }]
    }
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
    /// Bind speciation to the patch's authoritative, complete aqueous phase
    /// inventory. The four finite species stocks are summed, speciation is
    /// derived at the patch's actual pH, and every derived species amount must
    /// reconcile with its exact mapped material ID/version inventory.
    ///
    /// This is a read/validation adapter only: it never creates, redistributes,
    /// or replenishes material. A non-equilibrium inventory is rejected rather
    /// than silently overwritten by the equilibrium calculation.
    pub fn derive_from_patch_aqueous_inventory(
        profile_id: ProfileId,
        snapshot_id: SnapshotId,
        patch: &Patch,
        mapping: &OrthophosphateMaterialMapping,
        constants: &OrthophosphateDissociationConstants,
    ) -> Result<Self, OrthophosphateSpeciationError> {
        if &profile_id != constants.profile_id() {
            return Err(OrthophosphateSpeciationError::ProfileScopeMismatch);
        }
        let aqueous: Vec<_> = patch.aqueous_material_inventory()
            .ok_or(OrthophosphateSpeciationError::AqueousPhaseInventoryUnavailable)?
            .collect();
        let mut actual = [0.0_f64; 4];
        for (index, species) in [
            OrthophosphateSpecies::PhosphoricAcidH3Po4,
            OrthophosphateSpecies::DihydrogenPhosphateH2Po4,
            OrthophosphateSpecies::HydrogenPhosphateHPo4,
            OrthophosphateSpecies::PhosphatePo4,
        ].iter().enumerate() {
            let material = mapping.material(*species);
            let entry = aqueous.iter().copied().find(|entry| {
                entry.material_id() == material.material_id()
                    && entry.material_version() == material.material_version()
            }).ok_or(OrthophosphateSpeciationError::MappedAqueousSpeciesMissing)?;
            actual[index] = match entry.quantity() {
                MaterialQuantity::Amount(amount) => amount.value(),
                _ => return Err(OrthophosphateSpeciationError::AqueousSpeciesMustUseMolarAmount),
            };
            if !actual[index].is_finite() || actual[index] < 0.0 {
                return Err(OrthophosphateSpeciationError::InvalidTotalAmount);
            }
        }
        let total_value: f64 = actual.iter().sum();
        if !total_value.is_finite() {
            return Err(OrthophosphateSpeciationError::NumericalFailure);
        }
        let total = AmountOfSubstanceMol::new(total_value)
            .map_err(|_| OrthophosphateSpeciationError::NumericalFailure)?;
        let state = Self::derive(
            profile_id, snapshot_id, patch.id().clone(), total,
            patch.conditions().ph(), constants,
        )?;
        for (observed, derived) in actual.iter().zip(state.species_amounts().iter()) {
            let tolerance = 1.0e-9_f64.max(total_value.abs() * 1.0e-8);
            if (observed - derived.value()).abs() > tolerance {
                return Err(OrthophosphateSpeciationError::AqueousInventoryNotAtEquilibrium);
            }
        }
        Ok(state)
    }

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
    DuplicateMaterialMapping,
    AqueousPhaseInventoryUnavailable,
    MappedAqueousSpeciesMissing,
    AqueousSpeciesMustUseMolarAmount,
    AqueousInventoryNotAtEquilibrium,
    ProfileScopeMismatch,
    InvalidDissociationConstants,
    InvalidTotalAmount,
    NumericalFailure,
}

impl fmt::Display for OrthophosphateSpeciationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DissociationEvidenceNotReady => f.write_str("orthophosphate dissociation constants require approved or derived evidence"),
            Self::DuplicateMaterialMapping => f.write_str("each orthophosphate species must map to a distinct exact material identity/version"),
            Self::AqueousPhaseInventoryUnavailable => f.write_str("orthophosphate source closure requires a complete, reconciled patch phase inventory"),
            Self::MappedAqueousSpeciesMissing => f.write_str("an exact mapped orthophosphate species is absent from the aqueous phase inventory"),
            Self::AqueousSpeciesMustUseMolarAmount => f.write_str("aqueous orthophosphate species inventories must use molar amount basis"),
            Self::AqueousInventoryNotAtEquilibrium => f.write_str("finite aqueous orthophosphate species inventories do not reconcile with evidence-gated equilibrium speciation at the patch pH"),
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
        environment::{EnvironmentalConditions, Patch, PatchCoordinate},
        identity::MaterialDefinitionId,
        organism::MaterialDefinitionReference,
        quantity::{AmountOfSubstanceMol, TemperatureKelvin},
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

    fn material_ref(name: &str) -> MaterialDefinitionReference {
        MaterialDefinitionReference::new(MaterialDefinitionId::new(name).unwrap(), 1).unwrap()
    }

    #[test]
    fn phosphate_mapping_requires_four_distinct_exact_material_references() {
        let mapping = OrthophosphateMaterialMapping::new(
            material_ref("material:h3po4"),
            material_ref("material:h2po4"),
            material_ref("material:hpo4"),
            material_ref("material:po4"),
        );
        assert!(mapping.is_ok());
        assert_eq!(
            OrthophosphateMaterialMapping::new(
                material_ref("material:duplicate"),
                material_ref("material:duplicate"),
                material_ref("material:hpo4"),
                material_ref("material:po4"),
            ).unwrap_err(),
            OrthophosphateSpeciationError::DuplicateMaterialMapping,
        );
    }

    #[test]
    fn patch_without_complete_phase_inventory_cannot_supply_phosphate_speciation() {
        let profile = ProfileId::new("profile:phosphate-no-phase-ledger").unwrap();
        let patch = Patch::new(
            PatchId::new("patch:no-phase-ledger").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(298.15).unwrap(),
                PhValue::new(7.0).unwrap(),
                None,
            ),
        ).unwrap();
        let mapping = OrthophosphateMaterialMapping::new(
            material_ref("material:h3po4"),
            material_ref("material:h2po4"),
            material_ref("material:hpo4"),
            material_ref("material:po4"),
        ).unwrap();
        assert_eq!(
            OrthophosphateSpeciationState::derive_from_patch_aqueous_inventory(
                profile.clone(),
                SnapshotId::new("snapshot:no-phase-ledger").unwrap(),
                &patch,
                &mapping,
                &constants(&profile),
            ).unwrap_err(),
            OrthophosphateSpeciationError::AqueousPhaseInventoryUnavailable,
        );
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
