//! Demand-bound matching of environmental source deficits to finite aqueous stock.
//!
//! This is a source-inventory gate only. Aqueous phase membership does not
//! establish free fraction, chemical activity, transporter compatibility,
//! uptake kinetics, or energy coupling. Those remain separate evidence gates.

use crate::{
    environment::{Patch, PatchMaterialPhase},
    identity::MaterialDefinitionId,
    quantity::{AmountOfSubstanceMol, MaterialQuantity, VolumeCubicMetre},
    target_demand::DerivedEnvironmentalSourceDeficit,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum D4AqueousSourceError {
    AqueousPhaseInventoryUnavailable,
    ExactMaterialNotPresentInAqueousPhase,
    DemandMustBeMolarAmount,
    AqueousStockMustBeMolarAmount,
    InvalidQuantity,
    AcquisitionPatchMismatch,
    AcquisitionMaterialMismatch,
    AcquisitionAmountMustBePositive,
    AcquisitionExceedsMatchedSource,
}

/// Convert a dissolved concentration in nanomolar (nmol/L) and an explicit
/// aqueous phase volume in cubic metres into an absolute finite molar stock.
/// This is a unit conversion only: callers must supply evidence-backed
/// concentration and phase volume; no defaults or source inventory are inferred.
pub fn molar_amount_from_nanomolar_concentration(
    concentration_nanomolar: f64,
    aqueous_volume: VolumeCubicMetre,
) -> Result<AmountOfSubstanceMol, D4AqueousSourceError> {
    let volume_cubic_metres = aqueous_volume.value();
    if !concentration_nanomolar.is_finite()
        || concentration_nanomolar < 0.0
        || !volume_cubic_metres.is_finite()
        || volume_cubic_metres <= 0.0
    {
        return Err(D4AqueousSourceError::InvalidQuantity);
    }
    // nM = 1e-9 mol/L; 1 m3 = 1e3 L, hence n(mol) = C(nM) × V(m3) × 1e-6.
    AmountOfSubstanceMol::new(concentration_nanomolar * volume_cubic_metres * 1.0e-6)
        .map_err(|_| D4AqueousSourceError::InvalidQuantity)
}

/// A read-only binding between one exact demand deficit and its aqueous source.
///
/// `matched_amount` is the lesser of demand and finite aqueous stock;
/// `unmet_amount` remains explicit. No inventory is debited by this type.
#[derive(Debug, Clone, PartialEq)]
pub struct D4AqueousSourceMatch {
    patch_id: crate::identity::PatchId,
    material_id: MaterialDefinitionId,
    material_version: u32,
    requested_amount: AmountOfSubstanceMol,
    aqueous_stock: AmountOfSubstanceMol,
    matched_amount: AmountOfSubstanceMol,
    unmet_amount: AmountOfSubstanceMol,
}

impl D4AqueousSourceMatch {
    pub fn derive(
        patch: &Patch,
        deficit: &DerivedEnvironmentalSourceDeficit,
    ) -> Result<Self, D4AqueousSourceError> {
        let MaterialQuantity::Amount(requested) = deficit.quantity() else {
            return Err(D4AqueousSourceError::DemandMustBeMolarAmount);
        };
        if !requested.value().is_finite() || requested.value() <= 0.0 {
            return Err(D4AqueousSourceError::InvalidQuantity);
        }

        let inventory = patch.aqueous_material_inventory()
            .ok_or(D4AqueousSourceError::AqueousPhaseInventoryUnavailable)?;
        let mut found = false;
        let mut total = 0.0_f64;
        for entry in inventory {
            if entry.material_id() != deficit.material().material_id()
                || entry.material_version() != deficit.material().material_version()
                || entry.phase() != PatchMaterialPhase::Aqueous
            {
                continue;
            }
            found = true;
            let MaterialQuantity::Amount(amount) = entry.quantity() else {
                return Err(D4AqueousSourceError::AqueousStockMustBeMolarAmount);
            };
            if !amount.value().is_finite() || amount.value() < 0.0 {
                return Err(D4AqueousSourceError::InvalidQuantity);
            }
            total += amount.value();
            if !total.is_finite() {
                return Err(D4AqueousSourceError::InvalidQuantity);
            }
        }
        if !found {
            return Err(D4AqueousSourceError::ExactMaterialNotPresentInAqueousPhase);
        }

        let aqueous_stock = AmountOfSubstanceMol::new(total)
            .map_err(|_| D4AqueousSourceError::InvalidQuantity)?;
        let matched = requested.value().min(total);
        let matched_amount = AmountOfSubstanceMol::new(matched)
            .map_err(|_| D4AqueousSourceError::InvalidQuantity)?;
        let unmet_amount = AmountOfSubstanceMol::new(requested.value() - matched)
            .map_err(|_| D4AqueousSourceError::InvalidQuantity)?;

        Ok(Self {
            patch_id: patch.id().clone(),
            material_id: deficit.material().material_id().clone(),
            material_version: deficit.material().material_version(),
            requested_amount: requested,
            aqueous_stock,
            matched_amount,
            unmet_amount,
        })
    }

    pub fn patch_id(&self) -> &crate::identity::PatchId { &self.patch_id }
    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn requested_amount(&self) -> AmountOfSubstanceMol { self.requested_amount }
    pub const fn aqueous_stock(&self) -> AmountOfSubstanceMol { self.aqueous_stock }
    pub const fn matched_amount(&self) -> AmountOfSubstanceMol { self.matched_amount }
    pub const fn unmet_amount(&self) -> AmountOfSubstanceMol { self.unmet_amount }
    pub const fn is_fully_sourced(&self) -> bool { self.unmet_amount.value() == 0.0 }

    /// Validate the exact source identity and cap a proposed D4 transfer at
    /// the amount already matched to this demand deficit. The caller must use
    /// the returned quantity in the same atomic environmental-debit /
    /// organism-credit transaction; this method does not mutate either owner.
    pub fn authorize_acquisition(
        &self,
        patch_id: &crate::identity::PatchId,
        material_id: &MaterialDefinitionId,
        material_version: u32,
        proposed_amount: AmountOfSubstanceMol,
    ) -> Result<AmountOfSubstanceMol, D4AqueousSourceError> {
        if patch_id != &self.patch_id {
            return Err(D4AqueousSourceError::AcquisitionPatchMismatch);
        }
        if material_id != &self.material_id || material_version != self.material_version {
            return Err(D4AqueousSourceError::AcquisitionMaterialMismatch);
        }
        let proposed = proposed_amount.value();
        if !proposed.is_finite() || proposed <= 0.0 {
            return Err(D4AqueousSourceError::AcquisitionAmountMustBePositive);
        }
        if proposed > self.matched_amount.value() {
            return Err(D4AqueousSourceError::AcquisitionExceedsMatchedSource);
        }
        Ok(proposed_amount)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        environment::{EnvironmentalConditions, PatchCoordinate, PhaseMaterialInventoryEntry},
        identity::MaterialDefinitionId,
        material::MaterialInventoryEntry,
        organism::MaterialDefinitionReference,
        quantity::{AmountOfSubstanceMol, PhValue, TemperatureKelvin},
        target_demand::derive_environmental_source_deficit,
    };

    fn material() -> MaterialDefinitionId {
        MaterialDefinitionId::new("material:phosphate-h2po4").unwrap()
    }

    fn patch(aqueous: f64, solid: f64) -> Patch {
        let id = material();
        let aggregate = aqueous + solid;
        let base = Patch::new(
            crate::identity::PatchId::new("patch:d4-source").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![MaterialInventoryEntry::new(
                id.clone(), 1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(aggregate).unwrap()),
            ).unwrap()],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(298.15).unwrap(),
                PhValue::new(7.0).unwrap(), None,
            ),
        ).unwrap();
        base.with_phase_material_inventories(vec![
            PhaseMaterialInventoryEntry::new(
                id.clone(), 1, PatchMaterialPhase::Aqueous,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(aqueous).unwrap()),
            ).unwrap(),
            PhaseMaterialInventoryEntry::new(
                id, 1, PatchMaterialPhase::MineralSolid,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(solid).unwrap()),
            ).unwrap(),
        ]).unwrap()
    }

    fn deficit(amount: f64) -> DerivedEnvironmentalSourceDeficit {
        derive_environmental_source_deficit(
            MaterialDefinitionReference::new(material(), 1).unwrap(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(amount).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
        ).unwrap().unwrap()
    }

    #[test]
    fn nanomolar_concentration_converts_only_with_explicit_aqueous_volume() {
        let one_microlitre = VolumeCubicMetre::new(1.0e-9).unwrap();
        let background = molar_amount_from_nanomolar_concentration(2.0, one_microlitre).unwrap();
        let low_hotspot = molar_amount_from_nanomolar_concentration(12.0, one_microlitre).unwrap();
        let high_hotspot = molar_amount_from_nanomolar_concentration(18.0, one_microlitre).unwrap();

        assert!((background.value() - 2.0e-15).abs() < 1.0e-27);
        assert!((low_hotspot.value() - 1.2e-14).abs() < 1.0e-26);
        assert!((high_hotspot.value() - 1.8e-14).abs() < 1.0e-26);
        assert!(matches!(
            molar_amount_from_nanomolar_concentration(-1.0, one_microlitre),
            Err(D4AqueousSourceError::InvalidQuantity),
        ));
        assert!(matches!(
            molar_amount_from_nanomolar_concentration(f64::NAN, one_microlitre),
            Err(D4AqueousSourceError::InvalidQuantity),
        ));
    }

    #[test]
    fn matches_only_exact_aqueous_stock_and_keeps_unmet_demand_explicit() {
        let matched = D4AqueousSourceMatch::derive(&patch(0.3, 9.7), &deficit(0.5)).unwrap();
        assert_eq!(matched.aqueous_stock().value(), 0.3);
        assert_eq!(matched.matched_amount().value(), 0.3);
        assert_eq!(matched.unmet_amount().value(), 0.2);
        assert!(!matched.is_fully_sourced());
    }

    #[test]
    fn reports_fully_sourced_when_aqueous_stock_covers_demand() {
        let matched = D4AqueousSourceMatch::derive(&patch(0.8, 0.0), &deficit(0.5)).unwrap();
        assert_eq!(matched.matched_amount().value(), 0.5);
        assert_eq!(matched.unmet_amount().value(), 0.0);
        assert!(matched.is_fully_sourced());
    }

    #[test]
    fn acquisition_authorization_binds_exact_source_and_cannot_exceed_matched_demand() {
        let patch = patch(0.3, 9.7);
        let matched = D4AqueousSourceMatch::derive(&patch, &deficit(0.5)).unwrap();
        let exact_id = material();
        let allowed = matched.authorize_acquisition(
            patch.id(),
            &exact_id,
            1,
            AmountOfSubstanceMol::new(0.25).unwrap(),
        ).unwrap();
        assert_eq!(allowed.value(), 0.25);
        assert_eq!(
            matched.authorize_acquisition(
                patch.id(), &exact_id, 1, AmountOfSubstanceMol::new(0.31).unwrap(),
            ),
            Err(D4AqueousSourceError::AcquisitionExceedsMatchedSource),
        );
        assert_eq!(
            matched.authorize_acquisition(
                &crate::identity::PatchId::new("patch:other").unwrap(),
                &exact_id, 1, AmountOfSubstanceMol::new(0.1).unwrap(),
            ),
            Err(D4AqueousSourceError::AcquisitionPatchMismatch),
        );
        assert_eq!(
            matched.authorize_acquisition(
                patch.id(),
                &MaterialDefinitionId::new("material:other").unwrap(),
                1,
                AmountOfSubstanceMol::new(0.1).unwrap(),
            ),
            Err(D4AqueousSourceError::AcquisitionMaterialMismatch),
        );
    }

    #[test]
    fn acquisition_authorization_rejects_nonpositive_or_nonfinite_amounts() {
        let patch = patch(0.3, 0.0);
        let matched = D4AqueousSourceMatch::derive(&patch, &deficit(0.5)).unwrap();
        let exact_id = material();
        assert_eq!(
            matched.authorize_acquisition(
                patch.id(), &exact_id, 1, AmountOfSubstanceMol::new(0.0).unwrap(),
            ),
            Err(D4AqueousSourceError::AcquisitionAmountMustBePositive),
        );
    }

    #[test]
    fn refuses_to_infer_aqueous_stock_without_a_complete_phase_partition() {
        let id = material();
        let patch_without_phase_ledger = Patch::new(
            crate::identity::PatchId::new("patch:d4-unpartitioned").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![MaterialInventoryEntry::new(
                id, 1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            ).unwrap()],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(298.15).unwrap(),
                PhValue::new(7.0).unwrap(), None,
            ),
        ).unwrap();

        assert_eq!(
            D4AqueousSourceMatch::derive(&patch_without_phase_ledger, &deficit(0.5)),
            Err(D4AqueousSourceError::AqueousPhaseInventoryUnavailable),
        );
    }

    #[test]
    fn does_not_match_a_different_material_catalog_version() {
        let id = material();
        let base = Patch::new(
            crate::identity::PatchId::new("patch:d4-versioned").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![MaterialInventoryEntry::new(
                id.clone(), 2,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            ).unwrap()],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(298.15).unwrap(),
                PhValue::new(7.0).unwrap(), None,
            ),
        ).unwrap();
        let patch = base.with_phase_material_inventories(vec![
            PhaseMaterialInventoryEntry::new(
                id, 2, PatchMaterialPhase::Aqueous,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            ).unwrap(),
        ]).unwrap();

        assert_eq!(
            D4AqueousSourceMatch::derive(&patch, &deficit(0.5)),
            Err(D4AqueousSourceError::ExactMaterialNotPresentInAqueousPhase),
        );
    }

    #[test]
    fn mineral_stock_does_not_count_as_aqueous_source() {
        let matched = D4AqueousSourceMatch::derive(&patch(0.0, 1.0), &deficit(0.5)).unwrap();
        assert_eq!(matched.aqueous_stock().value(), 0.0);
        assert_eq!(matched.matched_amount().value(), 0.0);
        assert_eq!(matched.unmet_amount().value(), 0.5);
    }

    #[test]
    fn matches_only_exact_environmental_l_aspartate_aqueous_stock() {
        let aspartate = MaterialDefinitionId::new(
            "material:chebi-29991-l-aspartate",
        ).unwrap();
        let other = MaterialDefinitionId::new("material:other-amino-acid").unwrap();
        let base = Patch::new(
            crate::identity::PatchId::new("patch:d4-l-aspartate").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![
                MaterialInventoryEntry::new(
                    aspartate.clone(), 1,
                    MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.20000001).unwrap()),
                ).unwrap(),
                MaterialInventoryEntry::new(
                    other.clone(), 1,
                    MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
                ).unwrap(),
            ],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(298.15).unwrap(),
                PhValue::new(7.0).unwrap(), None,
            ),
        ).unwrap();
        let patch = base.with_phase_material_inventories(vec![
            PhaseMaterialInventoryEntry::new(
                aspartate.clone(), 1, PatchMaterialPhase::Aqueous,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0e-8).unwrap()),
            ).unwrap(),
            PhaseMaterialInventoryEntry::new(
                aspartate.clone(), 1, PatchMaterialPhase::MineralSolid,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.2).unwrap()),
            ).unwrap(),
            PhaseMaterialInventoryEntry::new(
                other, 1, PatchMaterialPhase::Aqueous,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
            ).unwrap(),
        ]).unwrap();
        let deficit = derive_environmental_source_deficit(
            MaterialDefinitionReference::new(aspartate, 1).unwrap(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0e-8).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
        ).unwrap().unwrap();

        let matched = D4AqueousSourceMatch::derive(&patch, &deficit).unwrap();
        assert_eq!(matched.aqueous_stock().value(), 1.0e-8);
        assert_eq!(matched.matched_amount().value(), 1.0e-8);
        assert_eq!(matched.unmet_amount().value(), 1.0e-8);
        assert!(!matched.is_fully_sourced());
    }

}
