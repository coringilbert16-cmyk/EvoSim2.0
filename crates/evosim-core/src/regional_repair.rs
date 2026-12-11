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

/// One committed damage operation contributing to the current unrepaired deficit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionalRepairDamageOperation {
    transaction_id: TransactionId,
    request_id: OperationRequestId,
}
impl RegionalRepairDamageOperation {
    pub fn transaction_id(&self) -> &TransactionId { &self.transaction_id }
    pub fn request_id(&self) -> &OperationRequestId { &self.request_id }
}

/// Repair demand derived from all committed damage operations since the most
/// recent committed regional repair. Deficits remain individually attributed
/// to their source effects; no untyped or lossy summation is performed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionalRepairDemand {
    damage_operations: Vec<RegionalRepairDamageOperation>,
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

        let mut damage_operations = Vec::new();
        let mut deficits = Vec::new();
        for transaction in transactions.transactions() {
            let matching_region = transaction.regional_structure_effects().iter()
                .filter(|effect| effect.structure_id() == structure_id
                    && effect.region_id() == region_id)
                .collect::<Vec<_>>();
            if matching_region.is_empty() {
                continue;
            }

            match classify_regional_effects(&matching_region)? {
                RegionalEffectClassification::Damage(effects) => {
                    damage_operations.push(RegionalRepairDamageOperation {
                        transaction_id: transaction.id().clone(),
                        request_id: transaction.request_id().clone(),
                    });
                    deficits.extend(effects.into_iter().map(RegionalRepairMaterialDeficit::from_effect));
                }
                RegionalEffectClassification::Repair => {
                    // A committed repair closes the prior damage episode. Only
                    // subsequent damage operations can create new demand.
                    damage_operations.clear();
                    deficits.clear();
                }
                RegionalEffectClassification::Unrelated => {}
            }
        }

        if damage_operations.is_empty() {
            return Err(RegionalRepairDemandError::NoCommittedDamage);
        }
        if deficits.is_empty() {
            return Err(RegionalRepairDemandError::NoMaterialDeficit);
        }
        Ok(Self {
            damage_operations,
            structure_id: structure_id.to_owned(),
            region_id: region_id.to_owned(),
            deficits,
        })
    }

    pub fn damage_operations(&self) -> &[RegionalRepairDamageOperation] { &self.damage_operations }
    pub fn structure_id(&self) -> &str { &self.structure_id }
    pub fn region_id(&self) -> &str { &self.region_id }
    pub fn deficits(&self) -> &[RegionalRepairMaterialDeficit] { &self.deficits }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionalRepairDemandError {
    EmptyTarget,
    NoCommittedDamage,
    NotAnEligibleDamageTransition,
    NoMaterialDeficit,
}

impl fmt::Display for RegionalRepairDemandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTarget => f.write_str("regional repair target must identify a structure and region"),
            Self::NoCommittedDamage => f.write_str("no unrepaired committed regional damage transaction matches the requested structure and region"),
            Self::NotAnEligibleDamageTransition => f.write_str("regional transaction does not record a consistent damage or repair transition for the target region"),
            Self::NoMaterialDeficit => f.write_str("eligible regional damage transaction records no material deficit"),
        }
    }
}
impl std::error::Error for RegionalRepairDemandError {}

enum RegionalEffectClassification<'a> {
    Damage(Vec<&'a RegionalStructureEffectRecord>),
    Repair,
    Unrelated,
}

/// Classify one transaction's complete effect set for a region. Multiple
/// material removals may form one damage operation; multiple insertions may
/// form one repair. Mixed or inconsistent effects fail closed.
fn classify_regional_effects<'a>(
    matching: &[&'a RegionalStructureEffectRecord],
) -> Result<RegionalEffectClassification<'a>, RegionalRepairDemandError> {
    let all_damage = matching.iter().all(|effect| {
        effect.material_change() == RegionalStructureMaterialChange::Remove
            && effect.next_integrity() == StructuralIntegrity::Damaged
            && effect.next_function() == StructuralFunction::Impaired
            && matches!(
                (effect.expected_integrity(), effect.expected_function()),
                (StructuralIntegrity::Intact, StructuralFunction::Functional)
                    | (StructuralIntegrity::Damaged, StructuralFunction::Impaired)
            )
    });
    if all_damage {
        return Ok(RegionalEffectClassification::Damage(matching.to_vec()));
    }

    let all_repair = matching.iter().all(|effect| {
        effect.material_change() == RegionalStructureMaterialChange::Insert
            && effect.expected_integrity() == StructuralIntegrity::Damaged
            && effect.expected_function() == StructuralFunction::Impaired
            && effect.next_integrity() == StructuralIntegrity::Intact
            && effect.next_function() == StructuralFunction::Functional
    });
    if all_repair {
        return Ok(RegionalEffectClassification::Repair);
    }

    let contains_damage_or_repair = matching.iter().any(|effect| {
        (effect.material_change() == RegionalStructureMaterialChange::Remove
            && effect.next_integrity() == StructuralIntegrity::Damaged
            && effect.next_function() == StructuralFunction::Impaired)
            || (effect.material_change() == RegionalStructureMaterialChange::Insert
                && effect.expected_integrity() == StructuralIntegrity::Damaged
                && effect.expected_function() == StructuralFunction::Impaired
                && effect.next_integrity() == StructuralIntegrity::Intact
                && effect.next_function() == StructuralFunction::Functional)
    });
    if contains_damage_or_repair {
        return Err(RegionalRepairDemandError::NotAnEligibleDamageTransition);
    }
    Ok(RegionalEffectClassification::Unrelated)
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
