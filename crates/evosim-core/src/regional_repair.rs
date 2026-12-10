//! Transaction-derived demand discovery for the first regional PG repair mode.
//!
//! This module only identifies a committed, causally recorded regional material
//! removal whose resulting region is both Damaged and Impaired. It does not
//! synthesize precursors, assemble PG, incorporate material, or schedule work.
//! Quantities remain in their exact transaction-record representation.
use std::fmt;

use crate::{
    identity::{OperationRequestId, TransactionId},
    organism::{StructuralFunction, StructuralIntegrity},
    transaction::{
        RegionalStructureEffectRecord, RegionalStructureQuantityRecord,
        Transaction, TransactionRegistry,
    },
    transformation::RegionalStructureMaterialChange,
};

/// One exact material deficit attributed to a committed regional damage event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionalRepairMaterialDeficit {
    material_id: String,
    material_version: u32,
    quantity: RegionalStructureQuantityRecord,
}

impl RegionalRepairMaterialDeficit {
    fn from_effect(effect: &RegionalStructureEffectRecord) -> Self {
        Self {
            material_id: effect.material_id().to_owned(),
            material_version: effect.material_version(),
            quantity: effect.quantity(),
        }
    }

    pub fn material_id(&self) -> &str { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn quantity(&self) -> RegionalStructureQuantityRecord { self.quantity }
}

/// Repair demand derived exclusively from one committed transaction.
///
/// A single transaction is required so the repair remains causally tied to one
/// damage operation. Multiple matching damage transactions are ambiguous and
/// fail closed rather than being silently summed or replayed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionalRepairDemand {
    damage_transaction_id: TransactionId,
    damage_request_id: OperationRequestId,
    structure_id: String,
    region_id: String,
    deficits: Vec<RegionalRepairMaterialDeficit>,
}

impl RegionalRepairDemand {
    pub fn discover(
        transactions: &TransactionRegistry,
        structure_id: &str,
        region_id: &str,
    ) -> Result<Self, RegionalRepairDemandError> {
        if structure_id.trim().is_empty() || region_id.trim().is_empty() {
            return Err(RegionalRepairDemandError::EmptyTarget);
        }

        let mut found: Option<(&Transaction, Vec<&RegionalStructureEffectRecord>)> = None;
        for transaction in transactions.transactions() {
            let matching_region = transaction.regional_structure_effects().iter()
                .filter(|effect| effect.structure_id() == structure_id
                    && effect.region_id() == region_id)
                .collect::<Vec<_>>();
            if matching_region.is_empty() {
                continue;
            }
            // Later repair transactions for this same region legitimately
            // contain insertion effects and a transition away from Damaged /
            // Impaired. They are not additional damage events and must not
            // make discovery of the original causal deficit ambiguous.
            let damage_effects = match classify_damage_effects(&matching_region)? {
                Some(effects) => effects,
                None => continue,
            };
            if found.is_some() {
                return Err(RegionalRepairDemandError::MultipleDamageTransactions);
            }
            found = Some((transaction, damage_effects));
        }

        let (transaction, effects) = found.ok_or(RegionalRepairDemandError::NoCommittedDamage)?;
        if effects.is_empty() {
            return Err(RegionalRepairDemandError::NoMaterialDeficit);
        }
        Ok(Self {
            damage_transaction_id: transaction.id().clone(),
            damage_request_id: transaction.request_id().clone(),
            structure_id: structure_id.to_owned(),
            region_id: region_id.to_owned(),
            deficits: effects.into_iter()
                .map(RegionalRepairMaterialDeficit::from_effect)
                .collect(),
        })
    }

    pub fn damage_transaction_id(&self) -> &TransactionId { &self.damage_transaction_id }
    pub fn damage_request_id(&self) -> &OperationRequestId { &self.damage_request_id }
    pub fn structure_id(&self) -> &str { &self.structure_id }
    pub fn region_id(&self) -> &str { &self.region_id }
    pub fn deficits(&self) -> &[RegionalRepairMaterialDeficit] { &self.deficits }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionalRepairDemandError {
    EmptyTarget,
    NoCommittedDamage,
    NotAnEligibleDamageTransition,
    MultipleDamageTransactions,
    NoMaterialDeficit,
}

impl fmt::Display for RegionalRepairDemandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTarget => f.write_str("regional repair target must identify a structure and region"),
            Self::NoCommittedDamage => f.write_str("no committed regional damage transaction matches the requested structure and region"),
            Self::NotAnEligibleDamageTransition => f.write_str("regional transaction does not record material removal ending in Damaged and Impaired condition"),
            Self::MultipleDamageTransactions => f.write_str("multiple committed damage transactions match the same regional repair target"),
            Self::NoMaterialDeficit => f.write_str("eligible regional damage transaction records no material deficit"),
        }
    }
}
impl std::error::Error for RegionalRepairDemandError {}


/// Classify all effects for one structure/region within a single transaction.
/// An insertion or condition recovery in a later transaction is not another
/// damage event; a mixed damage/non-damage payload in one transaction fails
/// closed because it cannot represent one unambiguous causal damage operation.
fn classify_damage_effects<'a>(
    matching: &[&'a RegionalStructureEffectRecord],
) -> Result<Option<Vec<&'a RegionalStructureEffectRecord>>, RegionalRepairDemandError> {
    let damage = matching.iter()
        .filter(|effect| {
            effect.material_change() == RegionalStructureMaterialChange::Remove
                && effect.next_integrity() == StructuralIntegrity::Damaged
                && effect.next_function() == StructuralFunction::Impaired
        })
        .copied()
        .collect::<Vec<_>>();
    if damage.is_empty() {
        return Ok(None);
    }
    if damage.len() != matching.len() {
        return Err(RegionalRepairDemandError::NotAnEligibleDamageTransition);
    }
    Ok(Some(damage))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        identity::MaterialDefinitionId,
        quantity::{AmountOfSubstanceMol, MaterialQuantity},
        transformation::TransformationRegionalStructureEffect,
    };

    fn record(change: RegionalStructureMaterialChange, next_integrity: StructuralIntegrity, next_function: StructuralFunction) -> RegionalStructureEffectRecord {
        let effect = TransformationRegionalStructureEffect::new(
            "structure:founder-pg",
            "region:septal",
            MaterialDefinitionId::new("material:pg-subunit").unwrap(),
            4,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap()),
            change,
            if change == RegionalStructureMaterialChange::Remove { StructuralIntegrity::Intact } else { StructuralIntegrity::Damaged },
            if change == RegionalStructureMaterialChange::Remove { StructuralFunction::Functional } else { StructuralFunction::Impaired },
            next_integrity,
            next_function,
        ).unwrap();
        RegionalStructureEffectRecord::from_effect(&effect)
    }

    #[test]
    fn later_repair_insertion_is_not_misclassified_as_a_second_damage_event() {
        let damage = record(
            RegionalStructureMaterialChange::Remove,
            StructuralIntegrity::Damaged,
            StructuralFunction::Impaired,
        );
        let repair = record(
            RegionalStructureMaterialChange::Insert,
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        );
        assert_eq!(classify_damage_effects(&[&damage]).unwrap().unwrap(), vec![&damage]);
        assert_eq!(classify_damage_effects(&[&repair]).unwrap(), None);
        assert_eq!(
            classify_damage_effects(&[&damage, &repair]),
            Err(RegionalRepairDemandError::NotAnEligibleDamageTransition),
        );
    }
}
