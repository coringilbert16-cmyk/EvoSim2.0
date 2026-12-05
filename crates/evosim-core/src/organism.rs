//! Minimal typed organism-owned resource and energy quantities.
//!
//! Resource categories are functional accounting groups, not chemical species.
//! Each present pool therefore contains separately identified material entries,
//! each retaining its own catalog-pinned quantity basis. ATP is a distinct
//! organism-owned energy currency and is not an R1–R10 material pool.

use crate::{
    identity::MaterialDefinitionId,
    material::MaterialInventoryEntry,
    quantity::{AmountOfSubstanceMol, QuantityError},
};

/// The ten approved internal functional resource categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InternalResourceType {
    Water,                         // R1
    AminoAcidBuildingBlocks,       // R2
    FunctionalProteins,            // R3
    LipidPrecursors,                // R4
    FunctionalLipids,               // R5
    UsableCarbohydrates,            // R6
    StoredCarbohydrates,            // R7
    StructuralCarbohydrates,        // R8
    InformationMaterialPrecursors,  // R9
    HeritableInformationMaterial,   // R10
}

impl InternalResourceType {
    pub const ALL: [Self; 10] = [
        Self::Water,
        Self::AminoAcidBuildingBlocks,
        Self::FunctionalProteins,
        Self::LipidPrecursors,
        Self::FunctionalLipids,
        Self::UsableCarbohydrates,
        Self::StoredCarbohydrates,
        Self::StructuralCarbohydrates,
        Self::InformationMaterialPrecursors,
        Self::HeritableInformationMaterial,
    ];

    pub const fn ordinal(self) -> u8 {
        match self {
            Self::Water => 1,
            Self::AminoAcidBuildingBlocks => 2,
            Self::FunctionalProteins => 3,
            Self::LipidPrecursors => 4,
            Self::FunctionalLipids => 5,
            Self::UsableCarbohydrates => 6,
            Self::StoredCarbohydrates => 7,
            Self::StructuralCarbohydrates => 8,
            Self::InformationMaterialPrecursors => 9,
            Self::HeritableInformationMaterial => 10,
        }
    }
}

/// Presence knowledge for one organism-owned functional resource category.
///
/// A present pool contains one or more distinct, catalog-pinned material
/// entries. A zero quantity is represented by a present entry whose quantity
/// is zero; it is not represented as absence. Unresolved remains explicit and
/// is never converted to zero.
#[derive(Debug, Clone, PartialEq)]
pub enum ResourcePoolContents {
    Present(Vec<MaterialInventoryEntry>),
    ExplicitlyAbsent,
    Unresolved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourcePoolError {
    EmptyPresentPool,
    DuplicateMaterialEntry,
}

impl std::fmt::Display for ResourcePoolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPresentPool => {
                f.write_str("a present resource pool must declare at least one material entry")
            }
            Self::DuplicateMaterialEntry => {
                f.write_str("a resource pool cannot contain duplicate material ID/version entries")
            }
        }
    }
}

impl std::error::Error for ResourcePoolError {}

/// One functional resource category and its explicitly represented contents.
///
/// The quantity basis belongs to each material entry, not to the category.
/// Heterogeneous pools may therefore contain entries with different valid
/// bases without combining those unlike quantities.
#[derive(Debug, Clone, PartialEq)]
pub struct ResourcePoolState {
    resource_type: InternalResourceType,
    contents: ResourcePoolContents,
}

impl ResourcePoolState {
    pub fn new(
        resource_type: InternalResourceType,
        contents: ResourcePoolContents,
    ) -> Result<Self, ResourcePoolError> {
        if let ResourcePoolContents::Present(entries) = &contents {
            if entries.is_empty() {
                return Err(ResourcePoolError::EmptyPresentPool);
            }
            for (index, entry) in entries.iter().enumerate() {
                if entries[..index].iter().any(|prior| {
                    prior.material_id() == entry.material_id()
                        && prior.material_version() == entry.material_version()
                }) {
                    return Err(ResourcePoolError::DuplicateMaterialEntry);
                }
            }
        }
        Ok(Self {
            resource_type,
            contents,
        })
    }

    pub const fn resource_type(&self) -> InternalResourceType {
        self.resource_type
    }

    pub fn contents(&self) -> &ResourcePoolContents {
        &self.contents
    }
}

/// The single organism-owned ATP reserve.
///
/// ATP amount is represented in moles, consistent with the approved SI
/// quantity contract. This is not an energy-in-joules store; no ATP-to-joule
/// conversion or energetic calibration is implied here. Zero is a valid,
/// explicitly present reserve and is distinct from a missing/unresolved
/// founder declaration.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct AtpReserve {
    amount: AmountOfSubstanceMol,
}

impl AtpReserve {
    pub const fn new(amount: AmountOfSubstanceMol) -> Self {
        Self { amount }
    }

    pub const fn amount(self) -> AmountOfSubstanceMol {
        self.amount
    }

    pub fn checked_add(self, amount: AmountOfSubstanceMol) -> Result<Self, QuantityError> {
        Ok(Self::new(self.amount.checked_add(amount)?))
    }

    pub fn checked_sub(self, amount: AmountOfSubstanceMol) -> Result<Self, QuantityError> {
        Ok(Self::new(self.amount.checked_sub(amount)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        identity::MaterialDefinitionId,
        material::MaterialInventoryEntry,
        quantity::{AmountOfSubstanceMol, MassKg, MaterialQuantity},
    };

    fn entry(id: &str, version: u32, quantity: MaterialQuantity) -> MaterialInventoryEntry {
        MaterialInventoryEntry::new(
            MaterialDefinitionId::new(id).unwrap(),
            version,
            quantity,
        )
        .unwrap()
    }

    #[test]
    fn resource_vocabulary_contains_exactly_the_ten_approved_categories() {
        assert_eq!(InternalResourceType::ALL.len(), 10);
        assert_eq!(
            InternalResourceType::ALL.map(InternalResourceType::ordinal),
            [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
        );
    }

    #[test]
    fn pool_keeps_each_materials_own_quantity_basis() {
        let pool = ResourcePoolState::new(
            InternalResourceType::AminoAcidBuildingBlocks,
            ResourcePoolContents::Present(vec![
                entry(
                    "material:amino-acid-a",
                    1,
                    MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
                ),
                entry(
                    "material:bulk-amino-acid-mixture",
                    1,
                    MaterialQuantity::Mass(MassKg::new(0.25).unwrap()),
                ),
            ]),
        )
        .unwrap();

        let ResourcePoolContents::Present(entries) = pool.contents() else {
            panic!("expected a present pool");
        };
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].quantity().basis(), crate::quantity::MaterialQuantityBasis::AmountOfSubstance);
        assert_eq!(entries[1].quantity().basis(), crate::quantity::MaterialQuantityBasis::Mass);
    }

    #[test]
    fn present_zero_is_not_absence_or_unresolved() {
        let pool = ResourcePoolState::new(
            InternalResourceType::UsableCarbohydrates,
            ResourcePoolContents::Present(vec![entry(
                "material:glucose",
                1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap()),
            )]),
        )
        .unwrap();
        assert!(matches!(pool.contents(), ResourcePoolContents::Present(_)));
        assert!(ResourcePoolState::new(
            InternalResourceType::UsableCarbohydrates,
            ResourcePoolContents::ExplicitlyAbsent
        )
        .is_ok());
        assert!(ResourcePoolState::new(
            InternalResourceType::UsableCarbohydrates,
            ResourcePoolContents::Unresolved
        )
        .is_ok());
    }

    #[test]
    fn rejects_empty_present_pool_and_duplicate_material_version() {
        assert_eq!(
            ResourcePoolState::new(
                InternalResourceType::Water,
                ResourcePoolContents::Present(Vec::new())
            ),
            Err(ResourcePoolError::EmptyPresentPool)
        );

        let duplicate = entry(
            "material:water",
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        );
        assert_eq!(
            ResourcePoolState::new(
                InternalResourceType::Water,
                ResourcePoolContents::Present(vec![duplicate.clone(), duplicate])
            ),
            Err(ResourcePoolError::DuplicateMaterialEntry)
        );
    }

    #[test]
    fn atp_reserve_is_molar_and_accepts_an_explicit_zero() {
        let zero = AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap());
        let amount = AmountOfSubstanceMol::new(0.5).unwrap();
        assert_eq!(zero.amount().value(), 0.0);
        assert_eq!(zero.checked_add(amount).unwrap().amount().value(), 0.5);
        assert_eq!(
            zero.checked_sub(amount),
            Err(QuantityError::Negative)
        );
    }
}
