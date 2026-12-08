//! Demand-bound matching of environmental source deficits to finite aqueous stock.
//!
//! This is a source-inventory gate only. Aqueous phase membership does not
//! establish free fraction, chemical activity, transporter compatibility,
//! uptake kinetics, or energy coupling. Those remain separate evidence gates.

use crate::{
    environment::{Patch, PatchMaterialPhase},
    identity::MaterialDefinitionId,
    quantity::{AmountOfSubstanceMol, MaterialQuantity},
    target_demand::DerivedEnvironmentalSourceDeficit,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum D4AqueousSourceError {
    AqueousPhaseInventoryUnavailable,
    ExactMaterialNotPresentInAqueousPhase,
    DemandMustBeMolarAmount,
    AqueousStockMustBeMolarAmount,
    InvalidQuantity,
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
    fn mineral_stock_does_not_count_as_aqueous_source() {
        let matched = D4AqueousSourceMatch::derive(&patch(0.0, 1.0), &deficit(0.5)).unwrap();
        assert_eq!(matched.aqueous_stock().value(), 0.0);
        assert_eq!(matched.matched_amount().value(), 0.0);
        assert_eq!(matched.unmet_amount().value(), 0.5);
    }
}
