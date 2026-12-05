//! Minimal typed organism-owned resource and energy quantities.
//!
//! Resource categories are functional accounting groups, not chemical species.
//! Each present pool therefore contains separately identified material entries,
//! each retaining its own catalog-pinned quantity basis. ATP is a distinct
//! organism-owned energy currency and is not an R1–R10 material pool.

use std::collections::HashSet;

use crate::{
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
    IncompleteResourcePoolSet,
    DuplicateResourceCategory,
    DuplicateMaterialOwnership,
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
            Self::IncompleteResourcePoolSet => {
                f.write_str("organism resource state must contain exactly one record for each R1-R10 category")
            }
            Self::DuplicateResourceCategory => {
                f.write_str("organism resource state cannot contain a category more than once")
            }
            Self::DuplicateMaterialOwnership => {
                f.write_str("one material ID/version cannot have multiple organism-owned material owners")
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

/// Contents of the one organism-owned acquired-material inventory.
///
/// This inventory is distinct from R1–R10 and from structure-owned
/// composition. It contains only material that has not already been
/// transferred into an internal functional pool or incorporated into a
/// structure. D1 glucose uptake credits R6 directly and is not duplicated
/// here.
#[derive(Debug, Clone, PartialEq)]
pub enum AcquiredMaterialContents {
    Present(Vec<MaterialInventoryEntry>),
    ExplicitlyAbsent,
    Unresolved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcquiredMaterialError {
    EmptyPresentInventory,
    DuplicateMaterialEntry,
}

impl std::fmt::Display for AcquiredMaterialError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPresentInventory => {
                f.write_str(
                    "a present acquired-material inventory must contain at least one entry",
                )
            }
            Self::DuplicateMaterialEntry => {
                f.write_str(
                    "acquired-material inventory cannot contain duplicate material ID/version entries",
                )
            }
        }
    }
}

impl std::error::Error for AcquiredMaterialError {}

/// One separately owned acquired-material inventory, with explicit knowledge
/// state. Each material entry retains its own catalog version and quantity
/// basis. Provenance and profile compatibility are validated by the complete
/// founder/root validator, not inferred by this container.
#[derive(Debug, Clone, PartialEq)]
pub struct AcquiredMaterialInventory {
    contents: AcquiredMaterialContents,
}

impl AcquiredMaterialInventory {
    pub fn new(contents: AcquiredMaterialContents) -> Result<Self, AcquiredMaterialError> {
        if let AcquiredMaterialContents::Present(entries) = &contents {
            if entries.is_empty() {
                return Err(AcquiredMaterialError::EmptyPresentInventory);
            }
            for (index, entry) in entries.iter().enumerate() {
                if entries[..index].iter().any(|prior| {
                    prior.material_id() == entry.material_id()
                        && prior.material_version() == entry.material_version()
                }) {
                    return Err(AcquiredMaterialError::DuplicateMaterialEntry);
                }
            }
        }
        Ok(Self { contents })
    }

    pub fn contents(&self) -> &AcquiredMaterialContents {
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



/// One authoritative organism-owned aggregate for all ten internal resource
/// categories and the single ATP reserve. This is a resource/energy substate,
/// not yet the complete organism state root.
#[derive(Debug, Clone, PartialEq)]
pub struct OrganismResourceState {
    pools: [ResourcePoolState; 10],
    atp_reserve: AtpReserve,
}

impl OrganismResourceState {
    pub fn new(
        mut pools: Vec<ResourcePoolState>,
        atp_reserve: AtpReserve,
    ) -> Result<Self, ResourcePoolError> {
        if pools.len() != InternalResourceType::ALL.len() {
            return Err(ResourcePoolError::IncompleteResourcePoolSet);
        }

        pools.sort_by_key(|pool| pool.resource_type().ordinal());
        for (index, pool) in pools.iter().enumerate() {
            if pool.resource_type().ordinal() as usize != index + 1 {
                if index > 0
                    && pools[index - 1].resource_type().ordinal()
                        == pool.resource_type().ordinal()
                {
                    return Err(ResourcePoolError::DuplicateResourceCategory);
                }
                return Err(ResourcePoolError::IncompleteResourcePoolSet);
            }
        }

        // A catalog-pinned material quantity has one owner. It cannot appear
        // in two R-pools, even when the two functional labels differ.
        let mut owners = HashSet::new();
        for pool in &pools {
            if let ResourcePoolContents::Present(entries) = pool.contents() {
                for entry in entries {
                    let key = (entry.material_id().clone(), entry.material_version());
                    if !owners.insert(key) {
                        return Err(ResourcePoolError::DuplicateMaterialOwnership);
                    }
                }
            }
        }

        let pools = pools
            .try_into()
            .map_err(|_| ResourcePoolError::IncompleteResourcePoolSet)?;
        Ok(Self { pools, atp_reserve })
    }

    pub fn pools(&self) -> &[ResourcePoolState; 10] {
        &self.pools
    }

    pub fn pool(&self, resource_type: InternalResourceType) -> &ResourcePoolState {
        &self.pools[resource_type.ordinal() as usize - 1]
    }

    pub const fn atp_reserve(&self) -> AtpReserve {
        self.atp_reserve
    }
}

/// Material and energy ownership substate: the R1–R10 resource aggregate
/// plus the single separately owned acquired-material inventory. This is
/// still a substate, not the complete organism root.
#[derive(Debug, Clone, PartialEq)]
pub struct OrganismMaterialState {
    resources: OrganismResourceState,
    acquired_material: AcquiredMaterialInventory,
}

impl OrganismMaterialState {
    pub fn new(
        resources: OrganismResourceState,
        acquired_material: AcquiredMaterialInventory,
    ) -> Result<Self, ResourcePoolError> {
        let mut owners = HashSet::new();
        for pool in resources.pools() {
            if let ResourcePoolContents::Present(entries) = pool.contents() {
                for entry in entries {
                    let key = (entry.material_id().clone(), entry.material_version());
                    if !owners.insert(key) {
                        return Err(ResourcePoolError::DuplicateMaterialOwnership);
                    }
                }
            }
        }
        if let AcquiredMaterialContents::Present(entries) = acquired_material.contents() {
            for entry in entries {
                let key = (entry.material_id().clone(), entry.material_version());
                if !owners.insert(key) {
                    return Err(ResourcePoolError::DuplicateMaterialOwnership);
                }
            }
        }
        Ok(Self {
            resources,
            acquired_material,
        })
    }

    pub fn resources(&self) -> &OrganismResourceState {
        &self.resources
    }

    pub fn acquired_material(&self) -> &AcquiredMaterialInventory {
        &self.acquired_material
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
        assert_eq!(
            entries[0].quantity().basis(),
            crate::quantity::MaterialQuantityBasis::AmountOfSubstance
        );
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


    fn empty_pool_set() -> Vec<ResourcePoolState> {
        InternalResourceType::ALL
            .into_iter()
            .map(|kind| {
                ResourcePoolState::new(kind, ResourcePoolContents::ExplicitlyAbsent).unwrap()
            })
            .collect()
    }

    #[test]
    fn organism_resource_state_requires_exactly_one_of_each_pool() {
        let atp = AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap());
        let state = OrganismResourceState::new(empty_pool_set(), atp).unwrap();
        assert_eq!(state.pools().len(), 10);
        assert_eq!(
            state.pool(InternalResourceType::HeritableInformationMaterial).resource_type(),
            InternalResourceType::HeritableInformationMaterial
        );

        let mut missing = empty_pool_set();
        missing.pop();
        assert_eq!(
            OrganismResourceState::new(missing, atp),
            Err(ResourcePoolError::IncompleteResourcePoolSet)
        );

        let mut duplicate = empty_pool_set();
        duplicate[9] = ResourcePoolState::new(
            InternalResourceType::Water,
            ResourcePoolContents::ExplicitlyAbsent,
        )
        .unwrap();
        assert_eq!(
            OrganismResourceState::new(duplicate, atp),
            Err(ResourcePoolError::DuplicateResourceCategory)
        );
    }

    #[test]
    fn organism_resource_state_prevents_cross_pool_material_double_ownership() {
        let mut pools = empty_pool_set();
        let water = entry(
            "material:shared",
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        );
        let amino = entry(
            "material:shared",
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        );
        pools[0] = ResourcePoolState::new(
            InternalResourceType::Water,
            ResourcePoolContents::Present(vec![water]),
        )
        .unwrap();
        pools[1] = ResourcePoolState::new(
            InternalResourceType::AminoAcidBuildingBlocks,
            ResourcePoolContents::Present(vec![amino]),
        )
        .unwrap();

        assert_eq!(
            OrganismResourceState::new(
                pools,
                AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap())
            ),
            Err(ResourcePoolError::DuplicateMaterialOwnership)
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
    #[test]
    fn acquired_material_inventory_preserves_present_absent_and_unresolved() {
        assert!(
            AcquiredMaterialInventory::new(AcquiredMaterialContents::ExplicitlyAbsent).is_ok()
        );
        assert!(AcquiredMaterialInventory::new(AcquiredMaterialContents::Unresolved).is_ok());
        assert!(AcquiredMaterialInventory::new(AcquiredMaterialContents::Present(vec![entry(
            "material:composite-seed",
            1,
            MaterialQuantity::Mass(MassKg::new(0.25).unwrap()),
        )]))
        .is_ok());
        assert_eq!(
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Present(Vec::new())),
            Err(AcquiredMaterialError::EmptyPresentInventory)
        );
    }

    #[test]
    fn acquired_material_inventory_rejects_duplicate_material_version() {
        let item = entry(
            "material:composite-seed",
            1,
            MaterialQuantity::Mass(MassKg::new(0.25).unwrap()),
        );
        assert_eq!(
            AcquiredMaterialInventory::new(AcquiredMaterialContents::Present(vec![
                item.clone(),
                item,
            ])),
            Err(AcquiredMaterialError::DuplicateMaterialEntry)
        );
    }

    #[test]
    fn organism_material_state_prevents_resource_and_acquired_double_ownership() {
        let mut pools = empty_pool_set();
        pools[5] = ResourcePoolState::new(
            InternalResourceType::UsableCarbohydrates,
            ResourcePoolContents::Present(vec![entry(
                "material:shared",
                1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            )]),
        )
        .unwrap();
        let resources = OrganismResourceState::new(
            pools,
            AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
        )
        .unwrap();
        let acquired = AcquiredMaterialInventory::new(AcquiredMaterialContents::Present(vec![
            entry(
                "material:shared",
                1,
                MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
            ),
        ]))
        .unwrap();
        assert_eq!(
            OrganismMaterialState::new(resources, acquired),
            Err(ResourcePoolError::DuplicateMaterialOwnership)
        );
    }

    #[test]
    fn organism_material_state_accepts_separate_composite_seed_stock() {
        let resources = OrganismResourceState::new(
            empty_pool_set(),
            AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
        )
        .unwrap();
        let acquired = AcquiredMaterialInventory::new(AcquiredMaterialContents::Present(vec![
            entry(
                "material:composite-seed",
                1,
                MaterialQuantity::Mass(MassKg::new(0.25).unwrap()),
            ),
        ]))
        .unwrap();
        let state = OrganismMaterialState::new(resources, acquired).unwrap();
        assert!(matches!(
            state.acquired_material().contents(),
            AcquiredMaterialContents::Present(_)
        ));
    }
}
