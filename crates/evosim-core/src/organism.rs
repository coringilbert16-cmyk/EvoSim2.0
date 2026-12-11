//! Minimal typed organism-owned resource and energy quantities.
//!
//! Resource categories are functional accounting groups, not chemical species.
//! Each present pool therefore contains separately identified material entries,
//! each retaining its own catalog-pinned quantity basis. ATP is a distinct
//! organism-owned energy currency and is not an R1–R10 material pool.

use std::collections::{HashMap, HashSet};

use crate::{
    body_geometry::{BodyGeometryError, OrganismBodyGeometry},
    body_footprint::{project_capsule_footprint, BodyFootprintError},
    d3::D3GradientEnergyReserve,
    compartment::{CompartmentTopology, CompartmentTopologyError},
    configuration::{ParameterProvenance, ParameterStatus},
    capability::{CapabilityInstanceState, CompartmentFreeSubstrateIntervalState, CompartmentFreeSubstrateState, EvidenceValue, SubstrateCompartment},
    identity::{
        CapabilityId, EventId, GenomeId, GenomeVersionId, MaterialDefinitionId, OrganismId,
        StructureId, ProfileId,
    },
    material::MaterialInventoryEntry,
    resolution::{AdaptiveMaterialPool, BoundedMixedResolutionPool, BoundedPoolPartitionSide, MixedResolutionPool},
    quantity::{
        AmountOfSubstanceMol, AvailabilityCapacityStatus, MaterialAvailabilityCapacity,
        MaterialQuantity, MaterialQuantityInterval, QuantityError, VolumeCubicMetre, VolumeInterval,
    },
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
    /// A known aggregate quantity whose exact constituents are represented by
    /// an evidence-backed adaptive pool rather than guessed inventory entries.
    Adaptive(AdaptiveMaterialPool),
    /// Identified entries coexist with an explicitly quantified unknown remainder.
    Mixed(MixedResolutionPool),
    /// Persistent bounded inventory with constituent bounds coupled by a retained joint composition.
    Bounded(BoundedMixedResolutionPool),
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
    EmptyPresentProductInventory,
    DuplicateProductMaterialEntry,
    InvalidProductCapacityVersion,
    ProductCapacityProfileMismatch,
    ProductCapacityUnitMismatch,
    EmptyProductCapacitySet,
    DuplicateProductCapacity,
    MissingProductCapacity,
    ProductStockExceedsCapacity,
    ProductCapacityQuantityBasisMismatch,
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
            Self::EmptyPresentProductInventory => {
                f.write_str("a present organism product inventory must contain at least one material entry")
            }
            Self::DuplicateProductMaterialEntry => {
                f.write_str("organism product inventory cannot contain duplicate material ID/version entries")
            }
            Self::InvalidProductCapacityVersion => f.write_str("product inventory capacity material version must be greater than zero"),
            Self::ProductCapacityProfileMismatch => f.write_str("product inventory capacity evidence must match the organism profile"),
            Self::ProductCapacityUnitMismatch => f.write_str("product inventory capacity must use molar quantity units"),
            Self::EmptyProductCapacitySet => f.write_str("a declared product capacity set must contain at least one material limit"),
            Self::DuplicateProductCapacity => f.write_str("product inventory capacity set cannot repeat a material ID/version"),
            Self::MissingProductCapacity => f.write_str("every present product material requires an explicit capacity limit when capacity constraints are declared"),
            Self::ProductStockExceedsCapacity => f.write_str("existing product stock exceeds its declared capacity"),
            Self::ProductCapacityQuantityBasisMismatch => f.write_str("product capacity limits require a molar product inventory quantity"),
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

/// Collect the material identities represented by R1-R10, allowing exactly
/// one pair of complementary bounded partition destinations to share the
/// same catalog identities. Every other cross-owner duplicate is rejected.
fn resource_pool_material_owners(
    pools: &[ResourcePoolState],
) -> Result<HashSet<(MaterialDefinitionId, u32)>, ResourcePoolError> {
    let mut owners: HashMap<(MaterialDefinitionId, u32), (usize, Option<BoundedPoolPartitionSide>, bool)> = HashMap::new();
    let mut register_owner = |key: (MaterialDefinitionId, u32),
                              partition: Option<(usize, BoundedPoolPartitionSide)>|
     -> Result<(), ResourcePoolError> {
        match owners.get_mut(&key) {
            None => {
                let (lineage, side) = partition.unwrap_or((0, BoundedPoolPartitionSide::First));
                owners.insert(key, (lineage, partition.map(|_| side), false));
                Ok(())
            }
            Some((prior_lineage, prior_side, already_paired)) => {
                if *already_paired {
                    return Err(ResourcePoolError::DuplicateMaterialOwnership);
                }
                match (partition, *prior_side) {
                    (Some((lineage, side)), Some(existing_side))
                        if lineage == *prior_lineage && side != existing_side => {
                            *already_paired = true;
                            Ok(())
                        }
                    _ => Err(ResourcePoolError::DuplicateMaterialOwnership),
                }
            }
        }
    };
    for pool in pools {
        match pool.contents() {
            ResourcePoolContents::Present(entries) => {
                for entry in entries {
                    register_owner((entry.material_id().clone(), entry.material_version()), None)?;
                }
            }
            ResourcePoolContents::Adaptive(adaptive) => {
                if let Some(composition) = adaptive.composition() {
                    for constituent in composition.composition().constituents() {
                        register_owner((constituent.material_id().clone(), constituent.material_version()), None)?;
                    }
                }
            }
            ResourcePoolContents::Mixed(mixed) => {
                for entry in mixed.identified() {
                    register_owner((entry.material_id().clone(), entry.material_version()), None)?;
                }
            }
            ResourcePoolContents::Bounded(bounded) => {
                let partition = bounded.partition_lineage().zip(bounded.partition_side())
                    .map(|(lineage, side)| (lineage as *const _ as usize, side));
                for constituent in bounded.joint_composition().constituents() {
                    register_owner(
                        (constituent.material_id().clone(), constituent.material_version()),
                        partition,
                    )?;
                }
            }
            ResourcePoolContents::ExplicitlyAbsent | ResourcePoolContents::Unresolved => {}
        }
    }
    Ok(owners.into_keys().collect())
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

    pub fn has_positive_stock(&self) -> bool {
        match &self.contents {
            AcquiredMaterialContents::Present(entries) => entries
                .iter()
                .any(|entry| entry.quantity().is_positive()),
            AcquiredMaterialContents::ExplicitlyAbsent
            | AcquiredMaterialContents::Unresolved => false,
        }
    }
}


/// Products generated by organism-owned transformations but not yet
/// transferred to a functional R1–R10 pool, incorporated into a structure,
/// or released to the environment. This is distinct from acquired raw
/// material and is the authoritative internal destination for products such
/// as D2 lactate-equivalent output.
#[derive(Debug, Clone, PartialEq)]
pub enum OrganismProductInventoryContents {
    Present(Vec<MaterialInventoryEntry>),
    ExplicitlyAbsent,
    Unresolved,
}

/// A configured upper bound for one product material in the organism-owned
/// product/intermediate inventory. The bound is explicit profile evidence;
/// no default capacity or implicit unlimited sink is inferred.
#[derive(Debug, Clone, PartialEq)]
pub struct ProductInventoryCapacity {
    material_id: MaterialDefinitionId,
    material_version: u32,
    maximum_amount: EvidenceValue<AmountOfSubstanceMol>,
}

impl ProductInventoryCapacity {
    pub fn new(
        material_id: MaterialDefinitionId,
        material_version: u32,
        maximum_amount: EvidenceValue<AmountOfSubstanceMol>,
        profile_id: &ProfileId,
    ) -> Result<Self, ResourcePoolError> {
        if material_version == 0 {
            return Err(ResourcePoolError::InvalidProductCapacityVersion);
        }
        if maximum_amount.provenance().profile_scope() != profile_id {
            return Err(ResourcePoolError::ProductCapacityProfileMismatch);
        }
        if maximum_amount.provenance().unit_symbol() != "mol" {
            return Err(ResourcePoolError::ProductCapacityUnitMismatch);
        }
        Ok(Self { material_id, material_version, maximum_amount })
    }

    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub fn maximum_amount(&self) -> &EvidenceValue<AmountOfSubstanceMol> { &self.maximum_amount }

    /// Compare an interval-valued available product stock against this
    /// profile-pinned capacity. Unresolved capacity evidence remains unresolved;
    /// a range that only partly fits is reported as potentially compatible,
    /// not silently treated as guaranteed safe.
    pub fn assess_available_amount(
        &self,
        available: MaterialQuantityInterval,
    ) -> Result<Option<MaterialAvailabilityCapacity>, ResourcePoolError> {
        let (MaterialQuantity::Amount(_), MaterialQuantity::Amount(_)) =
            (available.minimum(), available.maximum()) else {
                return Err(ResourcePoolError::ProductCapacityQuantityBasisMismatch);
            };
        let Some(maximum) = self.maximum_amount.value().copied() else {
            return Ok(None);
        };
        let capacity = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(maximum), MaterialQuantity::Amount(maximum),
        ).map_err(|_| ResourcePoolError::ProductCapacityQuantityBasisMismatch)?;
        MaterialAvailabilityCapacity::new(available, capacity)
            .map(Some)
            .map_err(|error| match error {
                QuantityError::AvailabilityExceedsCapacity => ResourcePoolError::ProductStockExceedsCapacity,
                QuantityError::IncompatibleBasis => ResourcePoolError::ProductCapacityQuantityBasisMismatch,
                _ => ResourcePoolError::ProductCapacityQuantityBasisMismatch,
            })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OrganismProductInventory {
    contents: OrganismProductInventoryContents,
    capacity_limits: Option<Vec<ProductInventoryCapacity>>,
}

impl OrganismProductInventory {
    pub fn new(contents: OrganismProductInventoryContents) -> Result<Self, ResourcePoolError> {
        if let OrganismProductInventoryContents::Present(entries) = &contents {
            if entries.is_empty() {
                return Err(ResourcePoolError::EmptyPresentProductInventory);
            }
            for (index, entry) in entries.iter().enumerate() {
                if entries[..index].iter().any(|prior| {
                    prior.material_id() == entry.material_id()
                        && prior.material_version() == entry.material_version()
                }) {
                    return Err(ResourcePoolError::DuplicateProductMaterialEntry);
                }
            }
        }
        Ok(Self { contents, capacity_limits: None })
    }

    /// Attach explicit per-material product limits. No product output can be
    /// committed against this inventory until its matching limit is resolved.
    pub fn with_capacity_limits(
        mut self,
        capacity_limits: Vec<ProductInventoryCapacity>,
    ) -> Result<Self, ResourcePoolError> {
        if capacity_limits.is_empty() {
            return Err(ResourcePoolError::EmptyProductCapacitySet);
        }
        for (index, limit) in capacity_limits.iter().enumerate() {
            if capacity_limits[..index].iter().any(|prior| {
                prior.material_id() == limit.material_id()
                    && prior.material_version() == limit.material_version()
            }) {
                return Err(ResourcePoolError::DuplicateProductCapacity);
            }
        }
        if let OrganismProductInventoryContents::Present(entries) = &self.contents {
            for entry in entries {
                let limit = capacity_limits.iter().find(|limit| {
                    limit.material_id() == entry.material_id()
                        && limit.material_version() == entry.material_version()
                }).ok_or(ResourcePoolError::MissingProductCapacity)?;
                let MaterialQuantity::Amount(stock) = entry.quantity() else {
                    return Err(ResourcePoolError::ProductCapacityQuantityBasisMismatch);
                };
                let stock_interval = MaterialQuantityInterval::new(
                    MaterialQuantity::Amount(stock), MaterialQuantity::Amount(stock),
                ).map_err(|_| ResourcePoolError::ProductCapacityQuantityBasisMismatch)?;
                if let Some(assessment) = limit.assess_available_amount(stock_interval)? {
                    if assessment.status() != AvailabilityCapacityStatus::GuaranteedWithinCapacity {
                        return Err(ResourcePoolError::ProductStockExceedsCapacity);
                    }
                }
            }
        }
        self.capacity_limits = Some(capacity_limits);
        Ok(self)
    }

    pub fn contents(&self) -> &OrganismProductInventoryContents { &self.contents }
    pub fn capacity_limits(&self) -> Option<&[ProductInventoryCapacity]> {
        self.capacity_limits.as_deref()
    }
    pub fn capacity_limit(
        &self,
        material_id: &MaterialDefinitionId,
        material_version: u32,
    ) -> Option<&ProductInventoryCapacity> {
        self.capacity_limits.as_ref()?.iter().find(|limit| {
            limit.material_id() == material_id && limit.material_version() == material_version
        })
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

        let _ = resource_pool_material_owners(&pools)?;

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

    /// Rebuild this resource aggregate with one category replaced, retaining
    /// the single ATP reserve and rechecking category/ownership invariants.
    pub fn with_pool_contents(
        &self,
        resource_type: InternalResourceType,
        contents: ResourcePoolContents,
    ) -> Result<Self, ResourcePoolError> {
        let mut pools = self.pools.to_vec();
        pools[resource_type.ordinal() as usize - 1] =
            ResourcePoolState::new(resource_type, contents)?;
        Self::new(pools, self.atp_reserve)
    }

    pub fn with_atp_reserve(&self, atp_reserve: AtpReserve) -> Result<Self, ResourcePoolError> {
        Self::new(self.pools.to_vec(), atp_reserve)
    }
}

/// Distinct organism-owned dissolved solutes in the cytosol. This is a physical
/// accounting domain, not an eleventh functional resource category.
#[derive(Debug, Clone, PartialEq)]
pub struct OrganismCytosolicSoluteInventory {
    contents: OrganismProductInventoryContents,
}

impl OrganismCytosolicSoluteInventory {
    pub fn new(contents: OrganismProductInventoryContents) -> Result<Self, ResourcePoolError> {
        if let OrganismProductInventoryContents::Present(entries) = &contents {
            if entries.is_empty() { return Err(ResourcePoolError::EmptyPresentProductInventory); }
            for (index, entry) in entries.iter().enumerate() {
                if entries[..index].iter().any(|prior| prior.material_id() == entry.material_id()
                    && prior.material_version() == entry.material_version()) {
                    return Err(ResourcePoolError::DuplicateProductMaterialEntry);
                }
            }
        }
        Ok(Self { contents })
    }
    pub fn contents(&self) -> &OrganismProductInventoryContents { &self.contents }
}

/// Material and energy ownership substate: the R1–R10 resource aggregate,
/// acquired raw-material inventory and generated-product inventory. These
/// are distinct owners; none duplicates material held in another location.
#[derive(Debug, Clone, PartialEq)]
pub struct OrganismMaterialState {
    resources: OrganismResourceState,
    acquired_material: AcquiredMaterialInventory,
    product_inventory: OrganismProductInventory,
    cytosolic_solutes: OrganismCytosolicSoluteInventory,
    d3_gradient_energy_reserve: Option<D3GradientEnergyReserve>,
}

impl OrganismMaterialState {
    pub fn new(
        resources: OrganismResourceState,
        acquired_material: AcquiredMaterialInventory,
    ) -> Result<Self, ResourcePoolError> {
        Self::with_all_inventories(
            resources,
            acquired_material,
            OrganismProductInventory::new(OrganismProductInventoryContents::ExplicitlyAbsent)?,
            OrganismCytosolicSoluteInventory::new(OrganismProductInventoryContents::ExplicitlyAbsent)?,
            None,
        )
    }

    fn with_all_inventories(
        resources: OrganismResourceState,
        acquired_material: AcquiredMaterialInventory,
        product_inventory: OrganismProductInventory,
        cytosolic_solutes: OrganismCytosolicSoluteInventory,
        d3_gradient_energy_reserve: Option<D3GradientEnergyReserve>,
    ) -> Result<Self, ResourcePoolError> {
        let mut owners = resource_pool_material_owners(resources.pools())?;
        if let AcquiredMaterialContents::Present(entries) = acquired_material.contents() {
            for entry in entries {
                let key = (entry.material_id().clone(), entry.material_version());
                if !owners.insert(key) {
                    return Err(ResourcePoolError::DuplicateMaterialOwnership);
                }
            }
        }
        if let OrganismProductInventoryContents::Present(entries) = product_inventory.contents() {
            for entry in entries {
                let key = (entry.material_id().clone(), entry.material_version());
                if !owners.insert(key) {
                    return Err(ResourcePoolError::DuplicateMaterialOwnership);
                }
            }
        }
        if let OrganismProductInventoryContents::Present(entries) = cytosolic_solutes.contents() {
            for entry in entries {
                let key = (entry.material_id().clone(), entry.material_version());
                if !owners.insert(key) { return Err(ResourcePoolError::DuplicateMaterialOwnership); }
            }
        }
        Ok(Self { resources, acquired_material, product_inventory, cytosolic_solutes, d3_gradient_energy_reserve })
    }

    pub fn resources(&self) -> &OrganismResourceState {
        &self.resources
    }

    pub fn acquired_material(&self) -> &AcquiredMaterialInventory {
        &self.acquired_material
    }

    pub fn product_inventory(&self) -> &OrganismProductInventory {
        &self.product_inventory
    }

    pub fn with_product_inventory(
        &self,
        product_inventory: OrganismProductInventory,
    ) -> Result<Self, ResourcePoolError> {
        Self::with_all_inventories(
            self.resources.clone(),
            self.acquired_material.clone(),
            product_inventory,
            self.cytosolic_solutes.clone(),
            self.d3_gradient_energy_reserve.clone(),
        )
    }

    pub fn cytosolic_solutes(&self) -> &OrganismCytosolicSoluteInventory { &self.cytosolic_solutes }

    pub fn d3_gradient_energy_reserve(&self) -> Option<&D3GradientEnergyReserve> { self.d3_gradient_energy_reserve.as_ref() }

    pub fn with_d3_gradient_energy_reserve(&self, reserve: D3GradientEnergyReserve) -> Result<Self, ResourcePoolError> {
        Self::with_all_inventories(self.resources.clone(), self.acquired_material.clone(), self.product_inventory.clone(), self.cytosolic_solutes.clone(), Some(reserve))
    }

    pub fn with_cytosolic_solutes(&self, cytosolic_solutes: OrganismCytosolicSoluteInventory) -> Result<Self, ResourcePoolError> {
        Self::with_all_inventories(self.resources.clone(), self.acquired_material.clone(), self.product_inventory.clone(), cytosolic_solutes, self.d3_gradient_energy_reserve.clone())
    }

    /// Rebuild the complete material-ownership aggregate with replacement
    /// acquired-material contents while rechecking uniqueness across every
    /// organism-owned inventory.
    pub fn with_acquired_material(
        &self,
        acquired_material: AcquiredMaterialInventory,
    ) -> Result<Self, ResourcePoolError> {
        Self::with_all_inventories(
            self.resources.clone(),
            acquired_material,
            self.product_inventory.clone(),
            self.cytosolic_solutes.clone(),
            self.d3_gradient_energy_reserve.clone(),
        )
    }

    pub fn with_resources(
        &self,
        resources: OrganismResourceState,
    ) -> Result<Self, ResourcePoolError> {
        Self::with_all_inventories(
            resources,
            self.acquired_material.clone(),
            self.product_inventory.clone(),
            self.cytosolic_solutes.clone(),
            self.d3_gradient_energy_reserve.clone(),
        )
    }
}

/// Coarse structure classes used by the initial organism architecture.
/// More detailed structure varieties remain profile-defined; no molecular
/// agents or fixed enzyme inventories are implied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureKind {
    CytoplasmicMembrane,
    PeptidoglycanSacculus,
    InternalAssembly,
    Accessory,
}

/// Profile-selected physical architecture for one organism-owned structure.
///
/// These are coarse spatial/topological forms, not molecular simulations.
/// The MreB-like form represents a membrane-proximal cortical filament network;
/// it does not imply a species-specific protein identity, filament dimensions,
/// abundance, pitch, or mechanical property values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureArchitecture {
    CytoplasmicMembraneBilayer,
    PeptidoglycanSacculusShell,
    MreBLikeCorticalFilamentNetwork,
}

impl StructureArchitecture {
    pub const fn compatible_with(self, kind: StructureKind) -> bool {
        matches!(
            (self, kind),
            (Self::CytoplasmicMembraneBilayer, StructureKind::CytoplasmicMembrane)
                | (Self::PeptidoglycanSacculusShell, StructureKind::PeptidoglycanSacculus)
                | (Self::MreBLikeCorticalFilamentNetwork, StructureKind::InternalAssembly)
        )
    }
}

/// Accounted material incorporated into one structure. An unresolved
/// composition is explicit and blocks any operation that requires its
/// constituent vector.
#[derive(Debug, Clone, PartialEq)]
pub enum StructureComposition {
    Present(Vec<MaterialInventoryEntry>),
    Unresolved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructuralIntegrity {
    Intact,
    Damaged,
    Degraded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructuralFunction {
    Functional,
    Impaired,
    Nonfunctional,
}

/// Local condition for one profile-defined surface region of a structure.
/// Material quantities remain owned by the parent StructureState until an
/// explicit, conservative regional material-allocation contract is defined.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureSurfaceRegionState {
    region_id: String,
    integrity: StructuralIntegrity,
    function: StructuralFunction,
}

impl StructureSurfaceRegionState {
    pub fn new(
        region_id: impl Into<String>,
        integrity: StructuralIntegrity,
        function: StructuralFunction,
    ) -> Result<Self, StructureStateError> {
        let region_id = region_id.into();
        if region_id.trim().is_empty() {
            return Err(StructureStateError::EmptySurfaceRegionId);
        }
        Ok(Self { region_id, integrity, function })
    }

    pub fn region_id(&self) -> &str { &self.region_id }
    pub const fn integrity(&self) -> StructuralIntegrity { self.integrity }
    pub const fn function(&self) -> StructuralFunction { self.function }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructureStateError {
    EmptyPresentComposition,
    EmptyPresentStructureSet,
    InvalidStructureDefinitionVersion,
    StructureArchitectureKindMismatch,
    DuplicateStructureId,
    DuplicateStructureMaterial,
    DuplicateMaterialOwnership,
    InvalidCarrierMaterialVersion,
    IncompatibleCarrierBasis,
    CarrierQuantity(QuantityError),
    EmptySurfaceRegionStateSet,
    EmptySurfaceRegionId,
    DuplicateSurfaceRegionState,
    EmptyRegionalMaterialAllocation,
    DuplicateRegionalMaterial,
    RegionalAccountingRequiresPeptidoglycan,
    RegionalAccountingRequiresSurfaceState,
    RegionalAccountingRegionMismatch,
    RegionalAccountingCompositionUnresolved,
    RegionalAccountingMaterialMismatch,
    RegionalAccountingBasisMismatch,
    RegionalAccountingRequiresRegionalOperation,
    RegionalAccountingRegionNotFound,
    RegionalAccountingMaterialNotFound,
    RegionalAccountingNonPositiveChange,
    RegionalAccountingInvalidMaterialVersion,
    RegionalMaterialQuantity(QuantityError),
    RegionalConditionRegionNotFound,
    RegionalConditionBeforeStateMismatch,
}

impl std::fmt::Display for StructureStateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPresentComposition => {
                f.write_str("a present structure composition must contain at least one material entry")
            }
            Self::EmptyPresentStructureSet => {
                f.write_str("a present organism structure set must contain at least one structure")
            }
            Self::InvalidStructureDefinitionVersion => {
                f.write_str("structure definition version must be greater than zero")
            }
            Self::StructureArchitectureKindMismatch => {
                f.write_str("structure architecture is incompatible with its structure kind")
            }
            Self::DuplicateStructureId => {
                f.write_str("organism structure state contains a duplicate structure ID")
            }
            Self::DuplicateStructureMaterial => {
                f.write_str("one structure composition cannot repeat a material ID/version")
            }
            Self::DuplicateMaterialOwnership => {
                f.write_str("a material ID/version cannot be owned by multiple organism domains")
            }
            Self::InvalidCarrierMaterialVersion => {
                f.write_str("peptidoglycan carrier material version must be greater than zero")
            }
            Self::IncompatibleCarrierBasis => {
                f.write_str("peptidoglycan carrier partitions must use the same quantity basis")
            }
            Self::CarrierQuantity(error) => write!(f, "invalid peptidoglycan carrier quantity: {error}"),
            Self::EmptySurfaceRegionStateSet => f.write_str("a declared structure surface state must contain at least one region"),
            Self::EmptySurfaceRegionId => f.write_str("structure surface region ID must not be empty"),
            Self::DuplicateSurfaceRegionState => f.write_str("structure surface state cannot repeat a region ID"),
            Self::EmptyRegionalMaterialAllocation => f.write_str("a regional material allocation must contain at least one material entry"),
            Self::DuplicateRegionalMaterial => f.write_str("a regional material allocation cannot repeat a material ID/version"),
            Self::RegionalAccountingRequiresPeptidoglycan => f.write_str("regional material accounting is currently defined only for the peptidoglycan sacculus"),
            Self::RegionalAccountingRequiresSurfaceState => f.write_str("regional material accounting requires localized surface condition state"),
            Self::RegionalAccountingRegionMismatch => f.write_str("regional material allocations must cover each declared surface region exactly once"),
            Self::RegionalAccountingCompositionUnresolved => f.write_str("regional material accounting requires a resolved parent structure composition"),
            Self::RegionalAccountingMaterialMismatch => f.write_str("regional material allocations must conserve the exact parent material IDs, versions and quantities"),
            Self::RegionalAccountingBasisMismatch => f.write_str("regional allocations for one material must use the same quantity basis as the parent composition"),
            Self::RegionalAccountingRequiresRegionalOperation => f.write_str("a PG structure with regional material accounting can only be changed by a region-targeted operation"),
            Self::RegionalAccountingRegionNotFound => f.write_str("regional material change references an undeclared surface region"),
            Self::RegionalAccountingMaterialNotFound => f.write_str("regional material removal references material not allocated to that region"),
            Self::RegionalAccountingNonPositiveChange => f.write_str("regional material changes require a positive quantity"),
            Self::RegionalAccountingInvalidMaterialVersion => f.write_str("regional material change requires a nonzero material definition version"),
            Self::RegionalMaterialQuantity(error) => write!(f, "invalid regional material quantity: {error}"),
            Self::RegionalConditionRegionNotFound => f.write_str("regional condition change references an unknown surface region"),
            Self::RegionalConditionBeforeStateMismatch => f.write_str("regional condition change before-state does not match the committed region condition"),
        }
    }
}

impl std::error::Error for StructureStateError {}

/// Conservative allocation of incorporated structure material to one
/// profile-defined surface region. This partitions the parent inventory; it
/// is never an additional owner and does not infer thickness or density.
/// Direction of a region-targeted change to incorporated PG material.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionalMaterialChange {
    Insert,
    Remove,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructureRegionMaterialAllocation {
    region_id: String,
    materials: Vec<MaterialInventoryEntry>,
}

impl StructureRegionMaterialAllocation {
    pub fn new(region_id: impl Into<String>, materials: Vec<MaterialInventoryEntry>)
        -> Result<Self, StructureStateError>
    {
        let region_id = region_id.into();
        if region_id.trim().is_empty() { return Err(StructureStateError::EmptySurfaceRegionId); }
        if materials.is_empty() { return Err(StructureStateError::EmptyRegionalMaterialAllocation); }
        for (index, entry) in materials.iter().enumerate() {
            if materials[..index].iter().any(|prior|
                prior.material_id() == entry.material_id()
                    && prior.material_version() == entry.material_version()) {
                return Err(StructureStateError::DuplicateRegionalMaterial);
            }
        }
        Ok(Self { region_id, materials })
    }
    pub fn region_id(&self) -> &str { &self.region_id }
    pub fn materials(&self) -> &[MaterialInventoryEntry] { &self.materials }
}

/// One aggregate structure. Coarse architecture identity is explicit, while
/// metric geometry, permeability, mechanical calibration and numeric capacity
/// remain absent until an enabled operation requires a supported representation.
#[derive(Debug, Clone, PartialEq)]
pub struct StructureState {
    id: StructureId,
    kind: StructureKind,
    definition_version: u32,
    composition: StructureComposition,
    architecture: Option<StructureArchitecture>,
    integrity: StructuralIntegrity,
    function: StructuralFunction,
    surface_regions: Option<Vec<StructureSurfaceRegionState>>,
    regional_material_allocations: Option<Vec<StructureRegionMaterialAllocation>>,
}

impl StructureState {
    pub fn new(
        id: StructureId,
        kind: StructureKind,
        definition_version: u32,
        composition: StructureComposition,
        integrity: StructuralIntegrity,
        function: StructuralFunction,
    ) -> Result<Self, StructureStateError> {
        if definition_version == 0 {
            return Err(StructureStateError::InvalidStructureDefinitionVersion);
        }
        if let StructureComposition::Present(entries) = &composition {
            if entries.is_empty() {
                return Err(StructureStateError::EmptyPresentComposition);
            }
            for (index, entry) in entries.iter().enumerate() {
                if entries[..index].iter().any(|prior| {
                    prior.material_id() == entry.material_id()
                        && prior.material_version() == entry.material_version()
                }) {
                    return Err(StructureStateError::DuplicateStructureMaterial);
                }
            }
        }
        Ok(Self {
            id,
            kind,
            definition_version,
            composition,
            architecture: None,
            integrity,
            function,
            surface_regions: None,
            regional_material_allocations: None,
        })
    }

    /// Attach the exact profile-selected coarse spatial architecture.
    /// Composition remains a separate material-accounting concern.
    pub fn with_architecture(
        mut self,
        architecture: StructureArchitecture,
    ) -> Result<Self, StructureStateError> {
        if !architecture.compatible_with(self.kind) {
            return Err(StructureStateError::StructureArchitectureKindMismatch);
        }
        self.architecture = Some(architecture);
        Ok(self)
    }

    /// Attach localized condition state for profile-defined surface regions.
    /// Region material allocations are intentionally not inferred here.
    pub fn with_surface_regions(
        mut self,
        regions: Vec<StructureSurfaceRegionState>,
    ) -> Result<Self, StructureStateError> {
        if regions.is_empty() { return Err(StructureStateError::EmptySurfaceRegionStateSet); }
        for (index, region) in regions.iter().enumerate() {
            if regions[..index].iter().any(|prior| prior.region_id() == region.region_id()) {
                return Err(StructureStateError::DuplicateSurfaceRegionState);
            }
        }
        self.surface_regions = Some(regions);
        Ok(self)
    }

    /// Attach a complete, conservative partition of the PG sacculus' existing
    /// incorporated material across its declared surface regions. Every parent
    /// material ID/version and quantity must be represented exactly in the
    /// regional sum. No thickness, density or geometry is inferred.
    pub fn with_regional_material_allocations(
        mut self,
        allocations: Vec<StructureRegionMaterialAllocation>,
    ) -> Result<Self, StructureStateError> {
        if self.kind != StructureKind::PeptidoglycanSacculus {
            return Err(StructureStateError::RegionalAccountingRequiresPeptidoglycan);
        }
        let regions = self.surface_regions.as_ref()
            .ok_or(StructureStateError::RegionalAccountingRequiresSurfaceState)?;
        if allocations.len() != regions.len()
            || regions.iter().any(|region| !allocations.iter().any(|allocation| allocation.region_id() == region.region_id()))
            || allocations.iter().any(|allocation| !regions.iter().any(|region| region.region_id() == allocation.region_id())) {
            return Err(StructureStateError::RegionalAccountingRegionMismatch);
        }
        let StructureComposition::Present(parent) = &self.composition else {
            return Err(StructureStateError::RegionalAccountingCompositionUnresolved);
        };
        for parent_entry in parent {
            let mut total: Option<MaterialQuantity> = None;
            for allocation in &allocations {
                let Some(entry) = allocation.materials().iter().find(|entry|
                    entry.material_id() == parent_entry.material_id()
                        && entry.material_version() == parent_entry.material_version()) else {
                    continue;
                };
                if entry.quantity().basis() != parent_entry.quantity().basis() {
                    return Err(StructureStateError::RegionalAccountingBasisMismatch);
                }
                total = Some(match total {
                    Some(current) => current.checked_add(entry.quantity())
                        .map_err(StructureStateError::RegionalMaterialQuantity)?,
                    None => entry.quantity(),
                });
            }
            if total != Some(parent_entry.quantity()) {
                return Err(StructureStateError::RegionalAccountingMaterialMismatch);
            }
        }
        for allocation in &allocations {
            for entry in allocation.materials() {
                if !parent.iter().any(|parent_entry|
                    parent_entry.material_id() == entry.material_id()
                        && parent_entry.material_version() == entry.material_version()) {
                    return Err(StructureStateError::RegionalAccountingMaterialMismatch);
                }
            }
        }
        self.regional_material_allocations = Some(allocations);
        Ok(self)
    }

    pub fn regional_material_allocations(&self) -> Option<&[StructureRegionMaterialAllocation]> {
        self.regional_material_allocations.as_deref()
    }

    /// Apply one region-targeted material insertion or removal. The method
    /// constructs and validates a complete replacement structure before
    /// returning it, updating the regional partition and parent composition
    /// together. Callers publish the returned structure only at their existing
    /// atomic state-commit boundary.
    pub fn apply_regional_material_change(
        mut self,
        region_id: &str,
        material_id: &MaterialDefinitionId,
        material_version: u32,
        quantity: MaterialQuantity,
        change: RegionalMaterialChange,
    ) -> Result<Self, StructureStateError> {
        if quantity.is_zero() {
            return Err(StructureStateError::RegionalAccountingNonPositiveChange);
        }
        if material_version == 0 {
            return Err(StructureStateError::RegionalAccountingInvalidMaterialVersion);
        }
        if self.kind != StructureKind::PeptidoglycanSacculus {
            return Err(StructureStateError::RegionalAccountingRequiresPeptidoglycan);
        }
        let mut allocations = self.regional_material_allocations.take()
            .ok_or(StructureStateError::RegionalAccountingRequiresRegionalOperation)?;
        let allocation = allocations.iter_mut().find(|allocation| allocation.region_id() == region_id)
            .ok_or(StructureStateError::RegionalAccountingRegionNotFound)?;
        let mut regional_entries = allocation.materials().to_vec();
        let regional_index = regional_entries.iter().position(|entry|
            entry.material_id() == material_id);
        let updated_regional_quantity = if let Some(index) = regional_index {
            let entry = &regional_entries[index];
            if entry.material_version() != material_version {
                return Err(StructureStateError::RegionalAccountingMaterialMismatch);
            }
            match change {
                RegionalMaterialChange::Insert => entry.quantity().checked_add(quantity),
                RegionalMaterialChange::Remove => entry.quantity().checked_sub(quantity),
            }.map_err(StructureStateError::RegionalMaterialQuantity)?
        } else {
            match change {
                RegionalMaterialChange::Insert => quantity,
                RegionalMaterialChange::Remove => return Err(StructureStateError::RegionalAccountingMaterialNotFound),
            }
        };
        let replacement_entry = MaterialInventoryEntry::new(
            material_id.clone(), material_version, updated_regional_quantity,
        ).map_err(|_| StructureStateError::RegionalAccountingInvalidMaterialVersion)?;
        if let Some(index) = regional_index {
            regional_entries[index] = replacement_entry;
        } else {
            regional_entries.push(replacement_entry);
        }
        *allocation = StructureRegionMaterialAllocation::new(region_id.to_owned(), regional_entries)?;

        let StructureComposition::Present(parent_entries) = &self.composition else {
            return Err(StructureStateError::RegionalAccountingCompositionUnresolved);
        };
        let mut next_parent_entries = parent_entries.clone();
        let parent_index = next_parent_entries.iter().position(|entry| entry.material_id() == material_id);
        let updated_parent_quantity = if let Some(index) = parent_index {
            let entry = &next_parent_entries[index];
            if entry.material_version() != material_version {
                return Err(StructureStateError::RegionalAccountingMaterialMismatch);
            }
            match change {
                RegionalMaterialChange::Insert => entry.quantity().checked_add(quantity),
                RegionalMaterialChange::Remove => entry.quantity().checked_sub(quantity),
            }.map_err(StructureStateError::RegionalMaterialQuantity)?
        } else {
            match change {
                RegionalMaterialChange::Insert => quantity,
                RegionalMaterialChange::Remove => return Err(StructureStateError::RegionalAccountingMaterialNotFound),
            }
        };
        let replacement_parent_entry = MaterialInventoryEntry::new(
            material_id.clone(), material_version, updated_parent_quantity,
        ).map_err(|_| StructureStateError::RegionalAccountingInvalidMaterialVersion)?;
        if let Some(index) = parent_index {
            next_parent_entries[index] = replacement_parent_entry;
        } else {
            next_parent_entries.push(replacement_parent_entry);
        }
        self.composition = StructureComposition::Present(next_parent_entries);
        self.regional_material_allocations = Some(allocations);
        // Re-run the full partition invariant before returning the candidate.
        let allocations = self.regional_material_allocations.take()
            .ok_or(StructureStateError::RegionalAccountingRequiresRegionalOperation)?;
        self.with_regional_material_allocations(allocations)
    }

    /// Apply one typed regional PG material effect and its corresponding
    /// localized condition transition to a single candidate structure.
    ///
    /// The expected before-state is checked against the selected region before
    /// any candidate is returned. Material partition and parent composition
    /// are updated through the existing conservative regional operation; the
    /// condition transition is then applied to that same owned candidate.
    /// Callers publish only the returned structure at their atomic commit
    /// boundary, so neither half can be committed independently.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_regional_material_and_condition_change(
        self,
        region_id: &str,
        material_id: &MaterialDefinitionId,
        material_version: u32,
        quantity: MaterialQuantity,
        material_change: RegionalMaterialChange,
        expected_integrity: StructuralIntegrity,
        expected_function: StructuralFunction,
        next_integrity: StructuralIntegrity,
        next_function: StructuralFunction,
    ) -> Result<Self, StructureStateError> {
        let mut candidate = self;
        let regions = candidate.surface_regions.as_mut()
            .ok_or(StructureStateError::RegionalAccountingRequiresSurfaceState)?;
        let region = regions.iter_mut().find(|region| region.region_id() == region_id)
            .ok_or(StructureStateError::RegionalConditionRegionNotFound)?;
        if region.integrity() != expected_integrity || region.function() != expected_function {
            return Err(StructureStateError::RegionalConditionBeforeStateMismatch);
        }

        candidate = candidate.apply_regional_material_change(
            region_id, material_id, material_version, quantity, material_change,
        )?;
        let regions = candidate.surface_regions.as_mut()
            .ok_or(StructureStateError::RegionalAccountingRequiresSurfaceState)?;
        let region = regions.iter_mut().find(|region| region.region_id() == region_id)
            .ok_or(StructureStateError::RegionalConditionRegionNotFound)?;
        region.integrity = next_integrity;
        region.function = next_function;
        Ok(candidate)
    }

    /// Apply a localized condition transition after the matching material
    /// delta has been staged on this candidate structure.
    pub fn apply_regional_condition_transition(
        mut self,
        region_id: &str,
        expected_integrity: StructuralIntegrity,
        expected_function: StructuralFunction,
        next_integrity: StructuralIntegrity,
        next_function: StructuralFunction,
    ) -> Result<Self, StructureStateError> {
        let regions = self.surface_regions.as_mut()
            .ok_or(StructureStateError::RegionalAccountingRequiresSurfaceState)?;
        let region = regions.iter_mut().find(|region| region.region_id() == region_id)
            .ok_or(StructureStateError::RegionalConditionRegionNotFound)?;
        if region.integrity() != expected_integrity || region.function() != expected_function {
            return Err(StructureStateError::RegionalConditionBeforeStateMismatch);
        }
        region.integrity = next_integrity;
        region.function = next_function;
        Ok(self)
    }

    /// Replace the parent composition while retaining localized condition.
    /// Generic whole-structure effects cannot update a regional PG partition,
    /// so they fail closed when regional accounting is attached.
    pub fn with_composition(
        mut self,
        composition: StructureComposition,
    ) -> Result<Self, StructureStateError> {
        if self.regional_material_allocations.is_some() {
            return Err(StructureStateError::RegionalAccountingRequiresRegionalOperation);
        }
        if let StructureComposition::Present(entries) = &composition {
            if entries.is_empty() { return Err(StructureStateError::EmptyPresentComposition); }
            for (index, entry) in entries.iter().enumerate() {
                if entries[..index].iter().any(|prior|
                    prior.material_id() == entry.material_id()
                        && prior.material_version() == entry.material_version()) {
                    return Err(StructureStateError::DuplicateStructureMaterial);
                }
            }
        }
        self.composition = composition;
        Ok(self)
    }

    pub fn id(&self) -> &StructureId {
        &self.id
    }

    pub const fn kind(&self) -> StructureKind {
        self.kind
    }

    pub const fn definition_version(&self) -> u32 {
        self.definition_version
    }

    pub fn composition(&self) -> &StructureComposition {
        &self.composition
    }

    pub const fn architecture(&self) -> Option<StructureArchitecture> {
        self.architecture
    }

    pub const fn integrity(&self) -> StructuralIntegrity {
        self.integrity
    }

    pub const fn function(&self) -> StructuralFunction {
        self.function
    }

    pub fn surface_regions(&self) -> Option<&[StructureSurfaceRegionState]> {
        self.surface_regions.as_deref()
    }

    pub fn has_positive_composition(&self) -> bool {
        match &self.composition {
            StructureComposition::Present(entries) => entries
                .iter()
                .any(|entry| entry.quantity().is_positive()),
            StructureComposition::Unresolved => false,
        }
    }
}

/// Knowledge state for the organism's structure collection. M1 requires
/// profile validation of the selected membrane and PG sacculus; this generic
/// container does not hard-code those requirements for every future profile.
#[derive(Debug, Clone, PartialEq)]
pub enum OrganismStructureContents {
    Present(Vec<StructureState>),
    Unresolved,
}

/// The reusable PG carrier is a separate aggregate material owner, not R10 and
/// not part of the PG sacculus composition. Its three accounting partitions
/// follow AUD-129; total quantity is derived from the partitions.
#[derive(Debug, Clone, PartialEq)]
pub struct PeptidoglycanCarrierPool {
    material_id: MaterialDefinitionId,
    material_version: u32,
    available: MaterialQuantity,
    engaged: MaterialQuantity,
    recovery_recycling: MaterialQuantity,
}

impl PeptidoglycanCarrierPool {
    pub fn new(
        material_id: MaterialDefinitionId,
        material_version: u32,
        available: MaterialQuantity,
        engaged: MaterialQuantity,
        recovery_recycling: MaterialQuantity,
    ) -> Result<Self, StructureStateError> {
        if material_version == 0 {
            return Err(StructureStateError::InvalidCarrierMaterialVersion);
        }
        if available.basis() != engaged.basis()
            || available.basis() != recovery_recycling.basis()
        {
            return Err(StructureStateError::IncompatibleCarrierBasis);
        }
        available
            .checked_add(engaged)
            .and_then(|sum| sum.checked_add(recovery_recycling))
            .map_err(StructureStateError::CarrierQuantity)?;
        Ok(Self {
            material_id,
            material_version,
            available,
            engaged,
            recovery_recycling,
        })
    }

    pub fn material_id(&self) -> &MaterialDefinitionId {
        &self.material_id
    }

    pub const fn material_version(&self) -> u32 {
        self.material_version
    }

    pub const fn available(&self) -> MaterialQuantity {
        self.available
    }

    pub const fn engaged(&self) -> MaterialQuantity {
        self.engaged
    }

    pub const fn recovery_recycling(&self) -> MaterialQuantity {
        self.recovery_recycling
    }

    pub fn total(&self) -> Result<MaterialQuantity, QuantityError> {
        self.available
            .checked_add(self.engaged)?
            .checked_add(self.recovery_recycling)
    }

    pub fn has_positive_total(&self) -> bool {
        self.total()
            .map(MaterialQuantity::is_positive)
            .unwrap_or(false)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum PeptidoglycanCarrierContents {
    Present(PeptidoglycanCarrierPool),
    ExplicitlyAbsent,
    Unresolved,
}

/// One organism-owned structure aggregate plus its distinct reusable PG
/// carrier owner. Construction checks material uniqueness against R1–R10,
/// acquired material, all structure compositions and the PG carrier pool.
#[derive(Debug, Clone, PartialEq)]
pub struct OrganismStructureState {
    structures: OrganismStructureContents,
    pg_carrier: PeptidoglycanCarrierContents,
}

impl OrganismStructureState {
    pub fn new(
        structures: OrganismStructureContents,
        pg_carrier: PeptidoglycanCarrierContents,
        materials: &OrganismMaterialState,
    ) -> Result<Self, StructureStateError> {
        let mut owners = HashSet::new();
        for pool in materials.resources().pools() {
            match pool.contents() {
                ResourcePoolContents::Present(entries) => {
                    for entry in entries {
                        owners.insert((entry.material_id().clone(), entry.material_version()));
                    }
                }
                ResourcePoolContents::Adaptive(adaptive) => {
                    if let Some(composition) = adaptive.composition() {
                        for constituent in composition.composition().constituents() {
                            owners.insert((constituent.material_id().clone(), constituent.material_version()));
                        }
                    }
                }
                ResourcePoolContents::Mixed(mixed) => {
                    for entry in mixed.identified() {
                        owners.insert((entry.material_id().clone(), entry.material_version()));
                    }
                }
                ResourcePoolContents::Bounded(bounded) => {
                    for constituent in bounded.joint_composition().constituents() {
                        owners.insert((constituent.material_id().clone(), constituent.material_version()));
                    }
                }
                ResourcePoolContents::ExplicitlyAbsent | ResourcePoolContents::Unresolved => {}
            }
        }
        if let AcquiredMaterialContents::Present(entries) =
            materials.acquired_material().contents()
        {
            for entry in entries {
                owners.insert((entry.material_id().clone(), entry.material_version()));
            }
        }
        if let OrganismProductInventoryContents::Present(entries) =
            materials.product_inventory().contents()
        {
            for entry in entries {
                owners.insert((entry.material_id().clone(), entry.material_version()));
            }
        }

        if let OrganismStructureContents::Present(structures) = &structures {
            if structures.is_empty() {
                return Err(StructureStateError::EmptyPresentStructureSet);
            }
            let mut structure_ids = HashSet::new();
            for structure in structures {
                if !structure_ids.insert(structure.id().clone()) {
                    return Err(StructureStateError::DuplicateStructureId);
                }
                if let StructureComposition::Present(entries) = structure.composition() {
                    for entry in entries {
                        let key = (entry.material_id().clone(), entry.material_version());
                        if !owners.insert(key) {
                            return Err(StructureStateError::DuplicateMaterialOwnership);
                        }
                    }
                }
            }
        }

        if let PeptidoglycanCarrierContents::Present(carrier) = &pg_carrier {
            let key = (carrier.material_id().clone(), carrier.material_version());
            if !owners.insert(key) {
                return Err(StructureStateError::DuplicateMaterialOwnership);
            }
        }

        Ok(Self {
            structures,
            pg_carrier,
        })
    }

    pub fn structures(&self) -> &OrganismStructureContents {
        &self.structures
    }

    pub fn pg_carrier(&self) -> &PeptidoglycanCarrierContents {
        &self.pg_carrier
    }

    /// Reports local representation completeness only; profile-required
    /// structure kinds and operation compatibility are validated separately.
    pub fn is_locally_resolved(&self) -> bool {
        matches!(
            &self.structures,
            OrganismStructureContents::Present(structures)
                if !structures.is_empty()
                    && structures.iter().all(|structure| {
                        matches!(structure.composition(), StructureComposition::Present(_))
                    })
        ) && !matches!(&self.pg_carrier, PeptidoglycanCarrierContents::Unresolved)
    }
}

/// Aggregate functional machinery classes from the approved M1 contract.
/// These are functional realizer classes, not protein or enzyme inventories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FunctionalMachineryClass {
    Fm01BoundaryPassiveExchange,
    Fm02GlucoseAcquisition,
    Fm03HomolacticCarbonAtp,
    Fm04LactateDisposition,
    Fm05DefinedSourceAcquisition,
    Fm06ConstituentProcessing,
    Fm07AminoAcidSupply,
    Fm08PeptidoglycanLifecycle,
    Fm09MembraneLipidRenewal,
    Fm10NucleotideCofactorSupply,
    Fm11InformationExpressionMachineryRenewal,
    Fm12IonPhOsmoticHomeostasis,
    Fm13MaintenanceCoordination,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionalRealizerCondition {
    Functional,
    Impaired,
    Nonfunctional,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RealizerDependency {
    Capability(CapabilityId),
    Structure(StructureId),
    /// Exact material version incorporated into the host machinery as a bound cofactor.
    Cofactor(MaterialDefinitionReference),
}

/// One aggregate physical realizer. Its incorporated material remains owned
/// by its host structure; this record is a functional reference, not a second
/// machinery-material inventory.
#[derive(Debug, Clone, PartialEq)]
pub struct FunctionalRealizerState {
    capability_id: CapabilityId,
    class: FunctionalMachineryClass,
    host_structure: StructureId,
    condition: FunctionalRealizerCondition,
    dependencies: Vec<RealizerDependency>,
}

impl FunctionalRealizerState {
    pub fn new(
        capability_id: CapabilityId,
        class: FunctionalMachineryClass,
        host_structure: StructureId,
        condition: FunctionalRealizerCondition,
        dependencies: Vec<RealizerDependency>,
    ) -> Self {
        Self {
            capability_id,
            class,
            host_structure,
            condition,
            dependencies,
        }
    }

    pub fn capability_id(&self) -> &CapabilityId {
        &self.capability_id
    }

    pub const fn class(&self) -> FunctionalMachineryClass {
        self.class
    }

    pub fn host_structure(&self) -> &StructureId {
        &self.host_structure
    }

    pub const fn condition(&self) -> FunctionalRealizerCondition {
        self.condition
    }

    pub fn dependencies(&self) -> &[RealizerDependency] {
        &self.dependencies
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionalMachineryError {
    EmptyPresentMachinery,
    StructuresUnresolved,
    DuplicateCapabilityId,
    DuplicateDependency,
    SelfDependency,
    MissingHostStructure,
    MissingDependencyCapability,
    MissingDependencyStructure,
    MissingCofactorMaterial,
    DuplicateCapabilityInstance,
    CapabilityInstanceWithoutRealizer,
    CapabilityInstanceClassMismatch,
    CapabilityInstanceHostMismatch,
    MissingGenomeProfileBinding,
    CapabilityProfileMismatch,
}

impl std::fmt::Display for FunctionalMachineryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPresentMachinery => {
                f.write_str("a present functional machinery set must contain at least one realizer")
            }
            Self::StructuresUnresolved => {
                f.write_str("functional realizers cannot be validated while structures are unresolved")
            }
            Self::DuplicateCapabilityId => {
                f.write_str("functional machinery contains a duplicate capability ID")
            }
            Self::DuplicateDependency => {
                f.write_str("a functional realizer cannot repeat a dependency")
            }
            Self::SelfDependency => {
                f.write_str("a functional realizer cannot depend on itself")
            }
            Self::MissingHostStructure => {
                f.write_str("functional realizer host structure does not exist")
            }
            Self::MissingDependencyCapability => {
                f.write_str("functional realizer references a missing capability dependency")
            }
            Self::MissingDependencyStructure => {
                f.write_str("functional realizer references a missing structure dependency")
            }
            Self::MissingCofactorMaterial => {
                f.write_str("functional realizer host structure does not contain the exact required cofactor material version")
            }
            Self::DuplicateCapabilityInstance => f.write_str("machinery contains duplicate capability instances"),
            Self::CapabilityInstanceWithoutRealizer => f.write_str("capability instance has no matching functional realizer"),
            Self::CapabilityInstanceClassMismatch => f.write_str("capability instance class differs from its functional realizer"),
            Self::CapabilityInstanceHostMismatch => f.write_str("capability instance host differs from its functional realizer"),
            Self::MissingGenomeProfileBinding => f.write_str("typed capability instances require an explicit genome-profile binding"),
            Self::CapabilityProfileMismatch => f.write_str("capability instance profile differs from the organism genome-profile binding"),
        }
    }
}

impl std::error::Error for FunctionalMachineryError {}

#[derive(Debug, Clone, PartialEq)]
pub enum FunctionalMachineryContents {
    Present(Vec<FunctionalRealizerState>),
    Unresolved,
}

/// Organism-owned aggregate of functional realizers. Dependency references
/// are checked for existence; cycles are retained for separate bootstrap
/// analysis because a cycle is not automatically a deadlock when founders
/// may seed functioning machinery.
#[derive(Debug, Clone, PartialEq)]
pub struct OrganismMachineryState {
    contents: FunctionalMachineryContents,
    capability_instances: Vec<CapabilityInstanceState>,
}

impl OrganismMachineryState {
    pub fn new(
        contents: FunctionalMachineryContents,
        structures: &OrganismStructureState,
    ) -> Result<Self, FunctionalMachineryError> {
        if let FunctionalMachineryContents::Present(realizers) = &contents {
            if realizers.is_empty() {
                return Err(FunctionalMachineryError::EmptyPresentMachinery);
            }
            let OrganismStructureContents::Present(structure_records) = structures.structures()
            else {
                return Err(FunctionalMachineryError::StructuresUnresolved);
            };
            let structure_ids: HashSet<_> =
                structure_records.iter().map(|structure| structure.id().clone()).collect();
            let mut capability_ids = HashSet::new();
            for realizer in realizers {
                if !capability_ids.insert(realizer.capability_id().clone()) {
                    return Err(FunctionalMachineryError::DuplicateCapabilityId);
                }
            }
            for realizer in realizers {
                if !structure_ids.contains(realizer.host_structure()) {
                    return Err(FunctionalMachineryError::MissingHostStructure);
                }
                let mut dependencies = HashSet::new();
                for dependency in realizer.dependencies() {
                    if !dependencies.insert(dependency.clone()) {
                        return Err(FunctionalMachineryError::DuplicateDependency);
                    }
                    match dependency {
                        RealizerDependency::Capability(id) => {
                            if id == realizer.capability_id() {
                                return Err(FunctionalMachineryError::SelfDependency);
                            }
                            if !capability_ids.contains(id) {
                                return Err(FunctionalMachineryError::MissingDependencyCapability);
                            }
                        }
                        RealizerDependency::Structure(id) => {
                            if !structure_ids.contains(id) {
                                return Err(FunctionalMachineryError::MissingDependencyStructure);
                            }
                        }
                        RealizerDependency::Cofactor(reference) => {
                            let host = structure_records.iter()
                                .find(|structure| structure.id() == realizer.host_structure())
                                .ok_or(FunctionalMachineryError::MissingHostStructure)?;
                            let cofactor_is_bound = match host.composition() {
                                StructureComposition::Present(entries) => entries.iter().any(|entry| {
                                    entry.material_id() == reference.material_id()
                                        && entry.material_version() == reference.material_version()
                                        && entry.quantity().is_positive()
                                }),
                                StructureComposition::Unresolved => false,
                            };
                            if !cofactor_is_bound {
                                return Err(FunctionalMachineryError::MissingCofactorMaterial);
                            }
                        }
                    }
                }
            }
        }
        Ok(Self { contents, capability_instances: Vec::new() })
    }

    /// Adds typed capability instances while preserving the legacy machinery
    /// constructor. Each instance must match exactly one realizer by identity,
    /// class and host structure. Instances do not own structural material.
    pub fn with_capability_instances(
        mut self,
        capability_instances: Vec<CapabilityInstanceState>,
    ) -> Result<Self, FunctionalMachineryError> {
        let FunctionalMachineryContents::Present(realizers) = &self.contents else {
            if capability_instances.is_empty() {
                self.capability_instances = capability_instances;
                return Ok(self);
            }
            return Err(FunctionalMachineryError::StructuresUnresolved);
        };
        let mut seen = HashSet::new();
        for instance in &capability_instances {
            if !seen.insert(instance.capability_id().clone()) {
                return Err(FunctionalMachineryError::DuplicateCapabilityInstance);
            }
            let Some(realizer) = realizers.iter().find(|r| r.capability_id() == instance.capability_id()) else {
                return Err(FunctionalMachineryError::CapabilityInstanceWithoutRealizer);
            };
            if realizer.class() != instance.machinery_class() {
                return Err(FunctionalMachineryError::CapabilityInstanceClassMismatch);
            }
            if realizer.host_structure() != instance.host_structure() {
                return Err(FunctionalMachineryError::CapabilityInstanceHostMismatch);
            }
        }
        self.capability_instances = capability_instances;
        Ok(self)
    }

    /// Revalidates both the functional realizer graph and typed capability
    /// bindings against the current structure state.
    pub fn revalidate(&self, structures: &OrganismStructureState) -> Result<Self, FunctionalMachineryError> {
        Self::new(self.contents.clone(), structures)?
            .with_capability_instances(self.capability_instances.clone())
    }

    /// Revalidates typed instances against the organism's explicit genome
    /// profile. An absent profile cannot silently authorize a configured
    /// capability definition.
    pub fn revalidate_for_profile(
        &self,
        structures: &OrganismStructureState,
        profile_id: Option<&ProfileId>,
    ) -> Result<Self, FunctionalMachineryError> {
        let validated = self.revalidate(structures)?;
        if !validated.capability_instances.is_empty() {
            let profile_id = profile_id.ok_or(FunctionalMachineryError::MissingGenomeProfileBinding)?;
            if validated.capability_instances.iter().any(|instance| instance.profile_id() != profile_id) {
                return Err(FunctionalMachineryError::CapabilityProfileMismatch);
            }
        }
        Ok(validated)
    }

    pub fn contents(&self) -> &FunctionalMachineryContents {
        &self.contents
    }

    pub fn capability_instances(&self) -> &[CapabilityInstanceState] {
        &self.capability_instances
    }

    pub fn is_locally_resolved(&self) -> bool {
        matches!(&self.contents, FunctionalMachineryContents::Present(realizers) if !realizers.is_empty())
    }
}

/// A material identity/version reference only. The quantity remains owned by
/// the R10 pool; this reference does not duplicate or allocate carrier stock.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MaterialDefinitionReference {
    material_id: MaterialDefinitionId,
    material_version: u32,
}

impl MaterialDefinitionReference {
    pub fn new(
        material_id: MaterialDefinitionId,
        material_version: u32,
    ) -> Result<Self, InformationStateError> {
        if material_version == 0 {
            return Err(InformationStateError::InvalidCarrierMaterialVersion);
        }
        Ok(Self {
            material_id,
            material_version,
        })
    }

    pub fn material_id(&self) -> &MaterialDefinitionId {
        &self.material_id
    }

    pub const fn material_version(&self) -> u32 {
        self.material_version
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InformationIntegrity {
    Intact,
    Compromised,
}

/// Opaque heritable payload identity and its physical carrier references.
/// Genome content is not expanded into sequence, nucleotide, codon or gene
/// records. Carrier quantities remain solely in R10.
#[derive(Debug, Clone, PartialEq)]
pub struct HeritableInformationState {
    genome_id: GenomeId,
    genome_version: GenomeVersionId,
    integrity: InformationIntegrity,
    carrier_materials: Vec<MaterialDefinitionReference>,
}

impl HeritableInformationState {
    pub fn new(
        genome_id: GenomeId,
        genome_version: GenomeVersionId,
        integrity: InformationIntegrity,
        carrier_materials: Vec<MaterialDefinitionReference>,
    ) -> Result<Self, InformationStateError> {
        if carrier_materials.is_empty() {
            return Err(InformationStateError::EmptyCarrierReferenceSet);
        }
        let mut seen = HashSet::new();
        for carrier in &carrier_materials {
            if !seen.insert(carrier.clone()) {
                return Err(InformationStateError::DuplicateCarrierReference);
            }
        }
        Ok(Self {
            genome_id,
            genome_version,
            integrity,
            carrier_materials,
        })
    }

    pub fn genome_id(&self) -> &GenomeId {
        &self.genome_id
    }

    pub fn genome_version(&self) -> &GenomeVersionId {
        &self.genome_version
    }

    pub const fn integrity(&self) -> InformationIntegrity {
        self.integrity
    }

    pub fn carrier_materials(&self) -> &[MaterialDefinitionReference] {
        &self.carrier_materials
    }
}

/// Explicit link between the organism's opaque heritable genome identity
/// and the generalized M1 reference-profile configuration. This is a
/// configuration binding, not a sequence-level genome representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenomeProfileBinding {
    genome_id: GenomeId,
    genome_version: GenomeVersionId,
    profile_id: ProfileId,
}

impl GenomeProfileBinding {
    pub fn new(
        genome_id: GenomeId,
        genome_version: GenomeVersionId,
        profile_id: ProfileId,
    ) -> Self {
        Self { genome_id, genome_version, profile_id }
    }

    pub fn genome_id(&self) -> &GenomeId { &self.genome_id }
    pub fn genome_version(&self) -> &GenomeVersionId { &self.genome_version }
    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InformationStateError {
    InvalidCarrierMaterialVersion,
    EmptyCarrierReferenceSet,
    DuplicateCarrierReference,
    R10CarrierNotPresent,
    R10CarrierQuantityNotPositive,
    GenomeProfileBindingRequiresInformation,
    GenomeProfileIdentityMismatch,
}

impl std::fmt::Display for InformationStateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCarrierMaterialVersion => {
                f.write_str("information carrier material version must be greater than zero")
            }
            Self::EmptyCarrierReferenceSet => {
                f.write_str("heritable information must reference at least one R10 carrier material")
            }
            Self::DuplicateCarrierReference => {
                f.write_str("heritable information cannot repeat an R10 carrier reference")
            }
            Self::R10CarrierNotPresent => {
                f.write_str("every heritable information carrier reference must resolve in the R10 pool")
            }
            Self::R10CarrierQuantityNotPositive => {
                f.write_str("every referenced R10 carrier material must have a positive quantity")
            }
            Self::GenomeProfileBindingRequiresInformation => f.write_str("genome-profile binding requires a present heritable information identity"),
            Self::GenomeProfileIdentityMismatch => f.write_str("genome-profile binding must match the organism's heritable genome identity and version"),
        }
    }
}

impl std::error::Error for InformationStateError {}

#[derive(Debug, Clone, PartialEq)]
pub enum OrganismInformationContents {
    Present(HeritableInformationState),
    Unresolved,
}

/// Validates that every opaque information payload reference is carried by
/// material already owned in R10. This state never stores a second carrier
/// quantity or a sequence-level genome representation.
#[derive(Debug, Clone, PartialEq)]
pub struct OrganismInformationState {
    contents: OrganismInformationContents,
    profile_binding: Option<GenomeProfileBinding>,
}

impl OrganismInformationState {
    pub fn new(
        contents: OrganismInformationContents,
        materials: &OrganismMaterialState,
    ) -> Result<Self, InformationStateError> {
        if let OrganismInformationContents::Present(information) = &contents {
            let ResourcePoolContents::Present(r10) = materials
                .resources()
                .pool(InternalResourceType::HeritableInformationMaterial)
                .contents()
            else {
                return Err(InformationStateError::R10CarrierNotPresent);
            };
            for reference in information.carrier_materials() {
                let carrier = r10
                    .iter()
                    .find(|entry| {
                        entry.material_id() == reference.material_id()
                            && entry.material_version() == reference.material_version()
                    })
                    .ok_or(InformationStateError::R10CarrierNotPresent)?;
                if !carrier.quantity().is_positive() {
                    return Err(InformationStateError::R10CarrierQuantityNotPositive);
                }
            }
        }
        Ok(Self { contents, profile_binding: None })
    }

    /// Bind the present opaque genome identity/version to a selected profile.
    pub fn with_profile_binding(
        mut self,
        binding: GenomeProfileBinding,
    ) -> Result<Self, InformationStateError> {
        let OrganismInformationContents::Present(information) = &self.contents else {
            return Err(InformationStateError::GenomeProfileBindingRequiresInformation);
        };
        if information.genome_id() != binding.genome_id()
            || information.genome_version() != binding.genome_version()
        {
            return Err(InformationStateError::GenomeProfileIdentityMismatch);
        }
        self.profile_binding = Some(binding);
        Ok(self)
    }

    pub fn profile_binding(&self) -> Option<&GenomeProfileBinding> {
        self.profile_binding.as_ref()
    }

    pub fn contents(&self) -> &OrganismInformationContents {
        &self.contents
    }

    pub fn is_locally_resolved(&self) -> bool {
        matches!(&self.contents, OrganismInformationContents::Present(_))
    }
}

/// Explicit knowledge state for organism-owned free substrates in the
/// cytosolic compartment. This is separate from R6: R6 is a functional
/// resource pool and does not, by itself, define free concentration.
#[derive(Debug, Clone, PartialEq)]
pub enum CytosolicFreeSubstrateContents {
    Present(Vec<CytosolicFreeSubstrateEntry>),
    ExplicitlyAbsent,
    Unresolved,
}

/// One exact-version cytosolic free-substrate amount. The amount is evidence,
/// not a second copy of the R6 or acquired-material inventory.
#[derive(Debug, Clone, PartialEq)]
pub struct CytosolicFreeSubstrateEntry {
    material_id: MaterialDefinitionId,
    material_version: u32,
    amount: EvidenceValue<AmountOfSubstanceMol>,
}

impl CytosolicFreeSubstrateEntry {
    pub fn new(
        material_id: MaterialDefinitionId,
        material_version: u32,
        amount: EvidenceValue<AmountOfSubstanceMol>,
        profile_id: &ProfileId,
    ) -> Result<Self, CytosolStateError> {
        if material_version == 0 {
            return Err(CytosolStateError::InvalidMaterialVersion);
        }
        if amount.provenance().profile_scope() != profile_id {
            return Err(CytosolStateError::ProfileScopeMismatch);
        }
        if amount.provenance().unit_symbol() != "mol" {
            return Err(CytosolStateError::AmountUnitMismatch);
        }
        if amount.value().is_some_and(|value| !value.value().is_finite() || value.value() < 0.0) {
            return Err(CytosolStateError::InvalidAmount);
        }
        Ok(Self { material_id, material_version, amount })
    }

    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub fn amount(&self) -> &EvidenceValue<AmountOfSubstanceMol> { &self.amount }
}

/// Interval-valued free-substrate observation retained in the cytosol
/// snapshot. It is evidence about free amount, not a duplicate inventory.
#[derive(Debug, Clone, PartialEq)]
pub struct CytosolicFreeSubstrateBoundsEntry {
    material_id: MaterialDefinitionId,
    material_version: u32,
    amount: MaterialQuantityInterval,
    provenance: ParameterProvenance,
}

impl CytosolicFreeSubstrateBoundsEntry {
    pub fn new(
        material_id: MaterialDefinitionId,
        material_version: u32,
        amount: MaterialQuantityInterval,
        provenance: ParameterProvenance,
        profile_id: &ProfileId,
    ) -> Result<Self, CytosolStateError> {
        if material_version == 0 { return Err(CytosolStateError::InvalidMaterialVersion); }
        if provenance.profile_scope() != profile_id { return Err(CytosolStateError::ProfileScopeMismatch); }
        if provenance.unit_symbol() != "mol" { return Err(CytosolStateError::AmountUnitMismatch); }
        if !matches!(amount.minimum(), MaterialQuantity::Amount(_))
            || !matches!(amount.maximum(), MaterialQuantity::Amount(_)) {
            return Err(CytosolStateError::AmountUnitMismatch);
        }
        Ok(Self { material_id, material_version, amount, provenance })
    }
    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn amount(&self) -> MaterialQuantityInterval { self.amount }
    pub fn provenance(&self) -> &ParameterProvenance { &self.provenance }
}

/// Authoritative organism-owned cytosol evidence. One shared volume is used
/// for every substrate concentration; no volume is inferred from cell shape,
/// membrane area, or R6 quantity.
#[derive(Debug, Clone, PartialEq)]
pub struct OrganismCytosolState {
    profile_id: ProfileId,
    volume: EvidenceValue<VolumeCubicMetre>,
    free_substrates: CytosolicFreeSubstrateContents,
    volume_interval: Option<VolumeInterval>,
    free_substrate_bounds: Vec<CytosolicFreeSubstrateBoundsEntry>,
}

impl OrganismCytosolState {
    pub fn new(
        profile_id: ProfileId,
        volume: EvidenceValue<VolumeCubicMetre>,
        free_substrates: CytosolicFreeSubstrateContents,
    ) -> Result<Self, CytosolStateError> {
        if volume.provenance().profile_scope() != &profile_id {
            return Err(CytosolStateError::ProfileScopeMismatch);
        }
        if volume.provenance().unit_symbol() != "m^3" {
            return Err(CytosolStateError::VolumeUnitMismatch);
        }
        if volume.value().is_some_and(|value| !value.value().is_finite() || value.value() <= 0.0) {
            return Err(CytosolStateError::InvalidVolume);
        }
        if let CytosolicFreeSubstrateContents::Present(entries) = &free_substrates {
            if entries.is_empty() {
                return Err(CytosolStateError::EmptyPresentSubstrateSet);
            }
            if volume.value().is_none() {
                return Err(CytosolStateError::PresentSubstratesRequireResolvedVolume);
            }
            for (index, entry) in entries.iter().enumerate() {
                if entry.amount().provenance().profile_scope() != &profile_id {
                    return Err(CytosolStateError::ProfileScopeMismatch);
                }
                if entries[..index].iter().any(|prior| {
                    prior.material_id() == entry.material_id()
                        && prior.material_version() == entry.material_version()
                }) {
                    return Err(CytosolStateError::DuplicateSubstrate);
                }
            }
        }
        Ok(Self { profile_id, volume, free_substrates, volume_interval: None, free_substrate_bounds: Vec::new() })
    }

    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub fn volume(&self) -> &EvidenceValue<VolumeCubicMetre> { &self.volume }
    pub fn free_substrates(&self) -> &CytosolicFreeSubstrateContents { &self.free_substrates }

    /// Construct a cytosol snapshot whose free-substrate amount and volume
    /// are known only as enclosing intervals. Point-valued legacy fields stay
    /// explicitly unresolved; uncertain bounds are retained separately.
    pub fn new_with_interval_bounds(
        profile_id: ProfileId,
        volume: VolumeInterval,
        volume_provenance: ParameterProvenance,
        free_substrate_bounds: Vec<CytosolicFreeSubstrateBoundsEntry>,
    ) -> Result<Self, CytosolStateError> {
        if volume_provenance.profile_scope() != &profile_id {
            return Err(CytosolStateError::ProfileScopeMismatch);
        }
        if volume_provenance.unit_symbol() != "m^3" {
            return Err(CytosolStateError::VolumeUnitMismatch);
        }
        if free_substrate_bounds.is_empty() {
            return Err(CytosolStateError::EmptyPresentSubstrateSet);
        }
        for (index, entry) in free_substrate_bounds.iter().enumerate() {
            if entry.provenance().profile_scope() != &profile_id {
                return Err(CytosolStateError::ProfileScopeMismatch);
            }
            if free_substrate_bounds[..index].iter().any(|prior| {
                prior.material_id() == entry.material_id()
                    && prior.material_version() == entry.material_version()
            }) {
                return Err(CytosolStateError::DuplicateSubstrate);
            }
        }
        let unresolved_volume = EvidenceValue::new(
            ParameterStatus::Unresolved, None, volume_provenance, &profile_id,
        ).map_err(|_| CytosolStateError::InvalidVolumeEvidence)?;
        let mut state = Self::new(
            profile_id, unresolved_volume, CytosolicFreeSubstrateContents::Unresolved,
        )?;
        state.volume_interval = Some(volume);
        state.free_substrate_bounds = free_substrate_bounds;
        Ok(state)
    }

    /// Resolve an interval snapshot for one exact material identity/version.
    /// Exact legacy observations are exposed as degenerate intervals; uncertain
    /// observations retain their original bounds and provenance.
    pub fn free_substrate_interval_state(
        &self,
        material_id: &MaterialDefinitionId,
        material_version: u32,
    ) -> Option<CompartmentFreeSubstrateIntervalState> {
        if let (Some(volume), Some(entry)) = (
            self.volume_interval,
            self.free_substrate_bounds.iter().find(|entry| {
                entry.material_id() == material_id && entry.material_version() == material_version
            }),
        ) {
            return CompartmentFreeSubstrateIntervalState::new(
                SubstrateCompartment::InternalCytosol, self.profile_id.clone(),
                material_id.clone(), material_version, entry.amount(), volume,
                entry.provenance().clone(), self.volume.provenance().clone(),
            ).ok();
        }
        let exact = self.free_substrate_state(material_id, material_version)?;
        let amount = exact.amount()?;
        let volume = exact.phase_volume()?;
        let amount_interval = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(amount), MaterialQuantity::Amount(amount),
        ).ok()?;
        let volume_interval = VolumeInterval::new(volume, volume).ok()?;
        CompartmentFreeSubstrateIntervalState::new(
            SubstrateCompartment::InternalCytosol, self.profile_id.clone(),
            material_id.clone(), material_version, amount_interval, volume_interval,
            exact.amount_provenance().clone(), exact.volume_provenance().clone(),
        ).ok()
    }

    fn validate_interval_bounds_against_r6(
        &self,
        r6_contents: &ResourcePoolContents,
    ) -> Result<(), CytosolStateError> {
        for entry in &self.free_substrate_bounds {
            let r6_entries = match r6_contents {
                ResourcePoolContents::Present(entries) => entries,
                ResourcePoolContents::Mixed(mixed) => mixed.identified(),
                ResourcePoolContents::ExplicitlyAbsent => return Err(CytosolStateError::SubstrateNotBackedByR6),
                ResourcePoolContents::Unresolved | ResourcePoolContents::Adaptive(_) | ResourcePoolContents::Bounded(_) => {
                    return Err(CytosolStateError::R6Unresolved);
                }
            };
            let resource = r6_entries.iter().find(|resource| {
                resource.material_id() == entry.material_id()
                    && resource.material_version() == entry.material_version()
            }).ok_or(CytosolStateError::SubstrateNotBackedByR6)?;
            let MaterialQuantity::Amount(resource_amount) = resource.quantity() else {
                return Err(CytosolStateError::R6QuantityBasisMismatch);
            };
            let MaterialQuantity::Amount(maximum_free) = entry.amount().maximum() else {
                return Err(CytosolStateError::AmountUnitMismatch);
            };
            if maximum_free.value() > resource_amount.value() {
                return Err(CytosolStateError::FreeSubstrateExceedsR6);
            }
        }
        Ok(())
    }

    /// Build the common compartment evidence value only when both the shared
    /// cytosol volume and exact substrate amount are execution-ready.
    pub fn free_substrate_state(
        &self,
        material_id: &MaterialDefinitionId,
        material_version: u32,
    ) -> Option<CompartmentFreeSubstrateState> {
        if !self.volume.is_execution_ready() {
            return None;
        }
        let volume = *self.volume.value()?;
        let CytosolicFreeSubstrateContents::Present(entries) = &self.free_substrates else {
            return None;
        };
        let entry = entries.iter().find(|entry| {
            entry.material_id() == material_id && entry.material_version() == material_version
        })?;
        if !entry.amount().is_execution_ready() {
            return None;
        }
        CompartmentFreeSubstrateState::new(
            SubstrateCompartment::InternalCytosol,
            self.profile_id.clone(),
            Some(material_id.clone()),
            Some(material_version),
            Some(*entry.amount().value()?),
            Some(volume),
            entry.amount().provenance().clone(),
            self.volume.provenance().clone(),
        ).ok()
    }

    /// Return an updated cytosol observation after a separately accounted
    /// uptake credit. The increment must carry execution-ready molar evidence;
    /// existing free amount and incoming amount are combined as a derived
    /// observation, not counted as a second inventory.
    pub fn with_free_substrate_increment(
        &self,
        material_id: &MaterialDefinitionId,
        material_version: u32,
        increment: &EvidenceValue<AmountOfSubstanceMol>,
    ) -> Result<Self, CytosolStateError> {
        if material_version == 0 {
            return Err(CytosolStateError::InvalidMaterialVersion);
        }
        if !self.volume.is_execution_ready() {
            return Err(CytosolStateError::CytosolVolumeUnresolved);
        }
        if increment.provenance().profile_scope() != &self.profile_id {
            return Err(CytosolStateError::ProfileScopeMismatch);
        }
        if increment.provenance().unit_symbol() != "mol" {
            return Err(CytosolStateError::AmountUnitMismatch);
        }
        if !increment.is_execution_ready() {
            return Err(CytosolStateError::IncrementNotExecutionReady);
        }
        let increment_amount = *increment.value().ok_or(CytosolStateError::IncrementNotExecutionReady)?;
        if !increment_amount.value().is_finite() || increment_amount.value() <= 0.0 {
            return Err(CytosolStateError::InvalidAmount);
        }

        let mut entries = match &self.free_substrates {
            CytosolicFreeSubstrateContents::Present(entries) => entries.clone(),
            CytosolicFreeSubstrateContents::ExplicitlyAbsent => Vec::new(),
            CytosolicFreeSubstrateContents::Unresolved => {
                return Err(CytosolStateError::CytosolSubstratesUnresolved);
            }
        };
        if let Some(index) = entries.iter().position(|entry| {
            entry.material_id() == material_id && entry.material_version() == material_version
        }) {
            let prior = &entries[index];
            if !prior.amount().is_execution_ready() {
                return Err(CytosolStateError::SubstrateAmountUnresolved);
            }
            let prior_amount = *prior.amount().value().ok_or(CytosolStateError::SubstrateAmountUnresolved)?;
            let total = AmountOfSubstanceMol::new(prior_amount.value() + increment_amount.value())
                .map_err(|_| CytosolStateError::IncrementAmountOverflow)?;
            let provenance = ParameterProvenance::new(
                "mol",
                format!("{} + {}", prior.amount().provenance().source(), increment.provenance().source()),
                format!("{}; incremented by {}", prior.amount().provenance().rationale(), increment.provenance().rationale()),
                self.profile_id.clone(),
            ).map_err(|_| CytosolStateError::InvalidIncrementEvidence)?;
            let total_evidence = EvidenceValue::new(
                ParameterStatus::Derived,
                Some(total),
                provenance,
                &self.profile_id,
            ).map_err(|_| CytosolStateError::InvalidIncrementEvidence)?;
            entries[index] = CytosolicFreeSubstrateEntry::new(
                material_id.clone(), material_version, total_evidence, &self.profile_id,
            )?;
        } else {
            entries.push(CytosolicFreeSubstrateEntry::new(
                material_id.clone(), material_version, increment.clone(), &self.profile_id,
            )?);
        }
        Self::new(
            self.profile_id.clone(),
            self.volume.clone(),
            CytosolicFreeSubstrateContents::Present(entries),
        )
    }

    /// Consume a snapshot-bound amount of cytosolic free substrate. The
    /// authoritative R6 debit is staged separately in the same candidate;
    /// aggregate reconstruction then verifies cytosol remains backed by R6.
    pub fn with_free_substrate_decrement(
        &self,
        material_id: &MaterialDefinitionId,
        material_version: u32,
        decrement: AmountOfSubstanceMol,
    ) -> Result<Self, CytosolStateError> {
        if material_version == 0 {
            return Err(CytosolStateError::InvalidMaterialVersion);
        }
        if !self.volume.is_execution_ready() {
            return Err(CytosolStateError::CytosolVolumeUnresolved);
        }
        if !decrement.value().is_finite() || decrement.value() <= 0.0 {
            return Err(CytosolStateError::InvalidAmount);
        }
        let mut entries = match &self.free_substrates {
            CytosolicFreeSubstrateContents::Present(entries) => entries.clone(),
            CytosolicFreeSubstrateContents::ExplicitlyAbsent => {
                return Err(CytosolStateError::SubstrateNotBackedByR6);
            }
            CytosolicFreeSubstrateContents::Unresolved => {
                return Err(CytosolStateError::CytosolSubstratesUnresolved);
            }
        };
        let index = entries.iter().position(|entry| {
            entry.material_id() == material_id && entry.material_version() == material_version
        }).ok_or(CytosolStateError::SubstrateNotBackedByR6)?;
        let prior = &entries[index];
        if !prior.amount().is_execution_ready() {
            return Err(CytosolStateError::SubstrateAmountUnresolved);
        }
        let prior_amount = *prior.amount().value()
            .ok_or(CytosolStateError::SubstrateAmountUnresolved)?;
        if decrement.value() > prior_amount.value() {
            return Err(CytosolStateError::InsufficientFreeSubstrate);
        }
        let remaining = AmountOfSubstanceMol::new(prior_amount.value() - decrement.value())
            .map_err(|_| CytosolStateError::DecrementAmountUnderflow)?;
        let provenance = ParameterProvenance::new(
            "mol",
            format!("{} - D2 substrate consumption", prior.amount().provenance().source()),
            format!("{}; decremented by {} mol in a committed homolactic conversion",
                prior.amount().provenance().rationale(), decrement.value()),
            self.profile_id.clone(),
        ).map_err(|_| CytosolStateError::InvalidDecrementEvidence)?;
        let remaining_evidence = EvidenceValue::new(
            ParameterStatus::Derived,
            Some(remaining),
            provenance,
            &self.profile_id,
        ).map_err(|_| CytosolStateError::InvalidDecrementEvidence)?;
        entries[index] = CytosolicFreeSubstrateEntry::new(
            material_id.clone(), material_version, remaining_evidence, &self.profile_id,
        )?;
        Self::new(
            self.profile_id.clone(),
            self.volume.clone(),
            CytosolicFreeSubstrateContents::Present(entries),
        )
    }

}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CytosolStateError {
    InvalidMaterialVersion,
    ProfileScopeMismatch,
    AmountUnitMismatch,
    VolumeUnitMismatch,
    InvalidAmount,
    InvalidVolume,
    EmptyPresentSubstrateSet,
    PresentSubstratesRequireResolvedVolume,
    DuplicateSubstrate,
    R6Unresolved,
    SubstrateNotBackedByR6,
    R6QuantityBasisMismatch,
    FreeSubstrateExceedsR6,
    CytosolVolumeUnresolved,
    CytosolSubstratesUnresolved,
    SubstrateAmountUnresolved,
    IncrementNotExecutionReady,
    InvalidIncrementEvidence,
    IncrementAmountOverflow,
    InsufficientFreeSubstrate,
    DecrementAmountUnderflow,
    InvalidDecrementEvidence,
    InvalidVolumeEvidence,
}

impl std::fmt::Display for CytosolStateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidMaterialVersion => f.write_str("cytosolic substrate material version must be nonzero"),
            Self::ProfileScopeMismatch => f.write_str("cytosol evidence must match its organism profile"),
            Self::AmountUnitMismatch => f.write_str("cytosolic free-substrate amount evidence must use mol"),
            Self::VolumeUnitMismatch => f.write_str("cytosol volume evidence must use m^3"),
            Self::InvalidAmount => f.write_str("cytosolic free-substrate amount must be finite and nonnegative"),
            Self::InvalidVolume => f.write_str("cytosol volume must be finite and positive"),
            Self::EmptyPresentSubstrateSet => f.write_str("present cytosolic substrate state must contain at least one entry"),
            Self::PresentSubstratesRequireResolvedVolume => f.write_str("present cytosolic substrates require an explicit volume"),
            Self::DuplicateSubstrate => f.write_str("cytosolic free-substrate state cannot duplicate a material version"),
            Self::R6Unresolved => f.write_str("cytosolic free-substrate entries cannot be reconciled while the R6 inventory is unresolved"),
            Self::SubstrateNotBackedByR6 => f.write_str("cytosolic free-substrate entries must be backed by the same material version in R6"),
            Self::R6QuantityBasisMismatch => f.write_str("cytosolic free-substrate mol amounts require a compatible R6 amount inventory"),
            Self::FreeSubstrateExceedsR6 => f.write_str("cytosolic free-substrate amount cannot exceed its R6 material inventory"),
            Self::CytosolVolumeUnresolved => f.write_str("D1 cytosol update requires execution-ready compartment volume evidence"),
            Self::CytosolSubstratesUnresolved => f.write_str("D1 cannot increment an unresolved cytosolic substrate collection"),
            Self::SubstrateAmountUnresolved => f.write_str("D1 cannot increment an unresolved existing cytosolic substrate amount"),
            Self::IncrementNotExecutionReady => f.write_str("D1 cytosolic increment must be approved or derived evidence"),
            Self::InvalidIncrementEvidence => f.write_str("D1 cytosolic increment provenance could not be reconciled"),
            Self::IncrementAmountOverflow => f.write_str("D1 cytosolic free-substrate amount overflowed its supported quantity range"),
            Self::InsufficientFreeSubstrate => f.write_str("cytosolic free-substrate amount is insufficient for the requested transformation extent"),
            Self::DecrementAmountUnderflow => f.write_str("cytosolic free-substrate decrement exceeds the valid quantity domain"),
            Self::InvalidDecrementEvidence => f.write_str("cytosolic free-substrate decrement could not produce valid derived evidence"),
            Self::InvalidVolumeEvidence => f.write_str("cytosolic unresolved volume evidence is invalid"),
        }
    }
}
impl std::error::Error for CytosolStateError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrganismLifecycleState {
    Developing,
    Living,
    Dead,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BiologicalConditionError {
    DeathRecordRequired,
    DeathRecordNotAllowed,
}

/// Lifecycle state is authoritative; viability is derived from the complete
/// organism state and enabled essential functions, never stored as a free
/// health score or boolean.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BiologicalConditionState {
    lifecycle: OrganismLifecycleState,
    death_record_id: Option<EventId>,
}

impl BiologicalConditionState {
    pub fn new(
        lifecycle: OrganismLifecycleState,
        death_record_id: Option<EventId>,
    ) -> Result<Self, BiologicalConditionError> {
        match (lifecycle, &death_record_id) {
            (OrganismLifecycleState::Dead, None) => {
                return Err(BiologicalConditionError::DeathRecordRequired)
            }
            (OrganismLifecycleState::Developing | OrganismLifecycleState::Living, Some(_)) => {
                return Err(BiologicalConditionError::DeathRecordNotAllowed)
            }
            _ => {}
        }
        Ok(Self {
            lifecycle,
            death_record_id,
        })
    }

    pub const fn lifecycle(&self) -> OrganismLifecycleState {
        self.lifecycle
    }

    pub fn death_record_id(&self) -> Option<&EventId> {
        self.death_record_id.as_ref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrganismConditionContents {
    Present(BiologicalConditionState),
    Unresolved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrganismConditionState {
    contents: OrganismConditionContents,
}

impl OrganismConditionState {
    pub fn new(contents: OrganismConditionContents) -> Self {
        Self { contents }
    }

    pub fn contents(&self) -> &OrganismConditionContents {
        &self.contents
    }

    pub fn is_locally_resolved(&self) -> bool {
        matches!(&self.contents, OrganismConditionContents::Present(_))
    }
}

/// One authoritative aggregate for an organism's current M1 biological
/// state. Configuration/run pins and environmental occupancy indexes remain
/// owned by their established domains; this aggregate owns the organism's
/// biological state and explicit spatial state.
#[derive(Debug, Clone, PartialEq)]
pub struct OrganismStateAggregate {
    organism_id: OrganismId,
    spatial_state: crate::environment::OrganismSpatialState,
    body_geometry: Option<OrganismBodyGeometry>,
    materials: OrganismMaterialState,
    structures: OrganismStructureState,
    machinery: OrganismMachineryState,
    information: OrganismInformationState,
    condition: OrganismConditionState,
    cytosol: Option<OrganismCytosolState>,
    compartment_topology: Option<CompartmentTopology>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrganismStateAggregateError {
    BodyGeometryRequiresProfileBinding,
    BodyGeometryProfileMismatch,
    BodyGeometryProfileVersionMismatch,
    MissingStructureSurfaceState(StructureKind),
    UnknownStructureSurfaceRegion(String),
    InvalidBodyGeometry(BodyGeometryError),
    BodyGeometryNotAttached,
    BodyFootprintProjection(BodyFootprintError),
    InvalidStructureState(StructureStateError),
    InvalidMachineryState(FunctionalMachineryError),
    InvalidInformationState(InformationStateError),
    InvalidCytosolState(CytosolStateError),
    CytosolRequiresProfileBinding,
    D3GradientReserveOrganismMismatch,
    D3GradientReserveProfileMismatch,
    D3GradientReserveRequiresProfileBinding,
    InvalidCompartmentTopology(CompartmentTopologyError),
}

impl std::fmt::Display for OrganismStateAggregateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BodyGeometryRequiresProfileBinding => f.write_str("organism body geometry requires an explicit genome/profile binding"),
            Self::BodyGeometryProfileMismatch => f.write_str("organism body geometry profile does not match the organism's bound profile"),
            Self::BodyGeometryProfileVersionMismatch => f.write_str("organism body geometry version does not match the exact profile version supplied by the run"),
            Self::MissingStructureSurfaceState(kind) => write!(f, "profile-required structure {kind:?} has no localized surface state"),
            Self::UnknownStructureSurfaceRegion(region) => write!(f, "structure surface state references region {region} absent from the organism body geometry"),
            Self::InvalidBodyGeometry(error) => write!(f, "organism body geometry is invalid: {error:?}"),
            Self::BodyGeometryNotAttached => f.write_str("body-to-footprint validation requires attached profile geometry"),
            Self::BodyFootprintProjection(error) => write!(f, "organism body-to-footprint validation failed: {error}"),
            Self::InvalidStructureState(error) => {
                write!(f, "organism structure validation failed: {error}")
            }
            Self::InvalidMachineryState(error) => {
                write!(f, "organism machinery validation failed: {error}")
            }
            Self::InvalidInformationState(error) => {
                write!(f, "organism information validation failed: {error}")
            }
            Self::InvalidCytosolState(error) => {
                write!(f, "organism cytosol validation failed: {error}")
            }
            Self::CytosolRequiresProfileBinding => {
                f.write_str("organism cytosol evidence requires an explicit genome/profile binding")
            }
            Self::D3GradientReserveOrganismMismatch => f.write_str("D3 gradient-energy reserve is attached to a different organism"),
            Self::D3GradientReserveProfileMismatch => f.write_str("D3 gradient-energy reserve is attached to a different genome-bound profile"),
            Self::D3GradientReserveRequiresProfileBinding => f.write_str("D3 gradient-energy reserve requires an explicit genome/profile binding"),
            Self::InvalidCompartmentTopology(error) => write!(f, "organism compartment topology validation failed: {error}"),
        }
    }
}

impl std::error::Error for OrganismStateAggregateError {}

impl OrganismStateAggregate {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        organism_id: OrganismId,
        spatial_state: crate::environment::OrganismSpatialState,
        materials: OrganismMaterialState,
        structures: OrganismStructureState,
        machinery: OrganismMachineryState,
        information: OrganismInformationState,
        condition: OrganismConditionState,
    ) -> Result<Self, OrganismStateAggregateError> {
        let structures = OrganismStructureState::new(
            structures.structures().clone(),
            structures.pg_carrier().clone(),
            &materials,
        )
        .map_err(OrganismStateAggregateError::InvalidStructureState)?;
        let profile_binding = information.profile_binding().cloned();
        let information = OrganismInformationState::new(information.contents().clone(), &materials)
            .map_err(OrganismStateAggregateError::InvalidInformationState)?;
        let information = if let Some(binding) = profile_binding {
            information.with_profile_binding(binding)
                .map_err(OrganismStateAggregateError::InvalidInformationState)?
        } else {
            information
        };
        if let Some(reserve) = materials.d3_gradient_energy_reserve() {
            if reserve.organism_id() != &organism_id {
                return Err(OrganismStateAggregateError::D3GradientReserveOrganismMismatch);
            }
            let profile_id = information.profile_binding()
                .ok_or(OrganismStateAggregateError::D3GradientReserveRequiresProfileBinding)?
                .profile_id();
            if reserve.profile_id() != profile_id {
                return Err(OrganismStateAggregateError::D3GradientReserveProfileMismatch);
            }
        }
        let machinery = machinery.revalidate_for_profile(
            &structures,
            information.profile_binding().map(GenomeProfileBinding::profile_id),
        ).map_err(OrganismStateAggregateError::InvalidMachineryState)?;
        Ok(Self {
            organism_id,
            spatial_state,
            body_geometry: None,
            materials,
            structures,
            machinery,
            information,
            condition,
            cytosol: None,
            compartment_topology: None,
        })
    }

    pub fn organism_id(&self) -> &OrganismId {
        &self.organism_id
    }

    pub fn spatial_state(&self) -> &crate::environment::OrganismSpatialState {
        &self.spatial_state
    }

    /// Profile-pinned physical body geometry. This is distinct from the explicit
    /// environmental patch footprint and remains absent until configured.
    pub fn body_geometry(&self) -> Option<&OrganismBodyGeometry> {
        self.body_geometry.as_ref()
    }

    /// Attach validated physical geometry without deriving or changing patch
    /// occupancy. The caller supplies the exact run-pinned profile version so
    /// the aggregate cannot accept a merely same-ID, different-version shape.
    pub fn with_body_geometry(
        mut self,
        geometry: OrganismBodyGeometry,
        expected_profile_version: u32,
    ) -> Result<Self, OrganismStateAggregateError> {
        let binding = self.information.profile_binding().ok_or(
            OrganismStateAggregateError::BodyGeometryRequiresProfileBinding,
        )?;
        if binding.profile_id() != geometry.profile_id() {
            return Err(OrganismStateAggregateError::BodyGeometryProfileMismatch);
        }
        if expected_profile_version == 0 || geometry.profile_version() != expected_profile_version {
            return Err(OrganismStateAggregateError::BodyGeometryProfileVersionMismatch);
        }
        if let OrganismStructureContents::Present(structures) = self.structures.structures() {
            for structure in structures {
                if matches!(structure.kind(), StructureKind::CytoplasmicMembrane | StructureKind::PeptidoglycanSacculus) {
                    let regions = structure.surface_regions().ok_or(
                        OrganismStateAggregateError::MissingStructureSurfaceState(structure.kind()),
                    )?;
                    for region in regions {
                        if !geometry.surface_regions().iter().any(|candidate| candidate.id() == region.region_id()) {
                            return Err(OrganismStateAggregateError::UnknownStructureSurfaceRegion(region.region_id().to_owned()));
                        }
                    }
                }
            }
        }
        self.body_geometry = Some(geometry);
        Ok(self)
    }

    /// Validate the aggregate's explicit environmental footprint against its
    /// attached analytic body geometry and the supplied finite world.
    /// This method is pure and never rewrites the stored footprint.
    pub fn validate_body_footprint(
        &self,
        world: &crate::environment::World,
    ) -> Result<(), OrganismStateAggregateError> {
        let geometry = self.body_geometry.as_ref()
            .ok_or(OrganismStateAggregateError::BodyGeometryNotAttached)?;
        let coordinates = world.patches().iter().map(|patch| patch.coordinate()).collect::<Vec<_>>();
        let expected = project_capsule_footprint(
            geometry,
            self.spatial_state.position(),
            self.spatial_state.heading(),
            world.geometry(),
            &coordinates,
        ).map_err(OrganismStateAggregateError::BodyFootprintProjection)?;
        if expected != *self.spatial_state.footprint() {
            return Err(OrganismStateAggregateError::BodyFootprintProjection(
                BodyFootprintError::InvalidProjectionGeometry,
            ));
        }
        Ok(())
    }

    /// Return a replacement aggregate with a new spatial state only when its
    /// explicit footprint agrees with the body's projection in this world.
    /// The caller still commits the matching SpatialOccupancy update through
    /// its existing transaction boundary.
    pub fn with_validated_spatial_state(
        &self,
        spatial_state: crate::environment::OrganismSpatialState,
        world: &crate::environment::World,
    ) -> Result<Self, OrganismStateAggregateError> {
        let mut replacement = self.clone();
        replacement.spatial_state = spatial_state;
        replacement.validate_body_footprint(world)?;
        Ok(replacement)
    }

    pub fn materials(&self) -> &OrganismMaterialState {
        &self.materials
    }

    pub fn structures(&self) -> &OrganismStructureState {
        &self.structures
    }

    pub fn machinery(&self) -> &OrganismMachineryState {
        &self.machinery
    }

    pub fn information(&self) -> &OrganismInformationState {
        &self.information
    }

    pub fn condition(&self) -> &OrganismConditionState {
        &self.condition
    }

    pub fn cytosol(&self) -> Option<&OrganismCytosolState> {
        self.cytosol.as_ref()
    }

    /// Explicit compartment topology is optional at the aggregate level; a
    /// selected organism profile decides whether it is required. Boundaries
    /// must resolve to structures owned by this organism.
    pub fn compartment_topology(&self) -> Option<&CompartmentTopology> {
        self.compartment_topology.as_ref()
    }

    pub fn with_compartment_topology(
        mut self,
        topology: CompartmentTopology,
    ) -> Result<Self, OrganismStateAggregateError> {
        let validated = CompartmentTopology::new(
            topology.compartments().to_vec(),
            self.structures.structures(),
        ).map_err(OrganismStateAggregateError::InvalidCompartmentTopology)?;
        self.compartment_topology = Some(validated);
        Ok(self)
    }

    /// Attach explicitly owned cytosol evidence to this organism. The selected
    /// profile must match the organism's retained genome/profile binding.
    pub fn with_cytosol_state(
        mut self,
        cytosol: OrganismCytosolState,
    ) -> Result<Self, OrganismStateAggregateError> {
        let binding = self.information.profile_binding().ok_or(
            OrganismStateAggregateError::CytosolRequiresProfileBinding,
        )?;
        if binding.profile_id() != cytosol.profile_id() {
            return Err(OrganismStateAggregateError::InvalidCytosolState(
                CytosolStateError::ProfileScopeMismatch,
            ));
        }
        if let CytosolicFreeSubstrateContents::Present(entries) = cytosol.free_substrates() {
            let r6 = self.materials.resources().pool(InternalResourceType::UsableCarbohydrates);
            let r6_entries = match r6.contents() {
                ResourcePoolContents::Present(entries) => entries,
                ResourcePoolContents::Mixed(mixed) => mixed.identified(),
                ResourcePoolContents::ExplicitlyAbsent => {
                    return Err(OrganismStateAggregateError::InvalidCytosolState(
                        CytosolStateError::SubstrateNotBackedByR6,
                    ));
                }
                ResourcePoolContents::Unresolved | ResourcePoolContents::Adaptive(_) | ResourcePoolContents::Bounded(_) => {
                    return Err(OrganismStateAggregateError::InvalidCytosolState(
                        CytosolStateError::R6Unresolved,
                    ));
                }
            };
            for entry in entries {
                let Some(resource) = r6_entries.iter().find(|resource| {
                    resource.material_id() == entry.material_id()
                        && resource.material_version() == entry.material_version()
                }) else {
                    return Err(OrganismStateAggregateError::InvalidCytosolState(
                        CytosolStateError::SubstrateNotBackedByR6,
                    ));
                };
                let MaterialQuantity::Amount(resource_amount) = resource.quantity() else {
                    return Err(OrganismStateAggregateError::InvalidCytosolState(
                        CytosolStateError::R6QuantityBasisMismatch,
                    ));
                };
                let Some(free_amount) = entry.amount().value() else {
                    continue;
                };
                if free_amount.value() > resource_amount.value() {
                    return Err(OrganismStateAggregateError::InvalidCytosolState(
                        CytosolStateError::FreeSubstrateExceedsR6,
                    ));
                }
            }
        }
        let r6 = self.materials.resources().pool(InternalResourceType::UsableCarbohydrates);
        cytosol.validate_interval_bounds_against_r6(r6.contents()).map_err(
            OrganismStateAggregateError::InvalidCytosolState,
        )?;
        self.cytosol = Some(cytosol);
        Ok(self)
    }

    /// Rebuild the organism aggregate with replacement material/resource
    /// state while revalidating structures, machinery and information links.
    /// Rebuild the aggregate with a replacement structure state while
    /// preserving its other validated state and profile-pinned geometry.
    pub fn with_structure_state(
        &self,
        structures: OrganismStructureState,
    ) -> Result<Self, OrganismStateAggregateError> {
        let rebuilt = Self::new(
            self.organism_id.clone(),
            self.spatial_state.clone(),
            self.materials.clone(),
            structures,
            self.machinery.clone(),
            self.information.clone(),
            self.condition.clone(),
        )?;
        let rebuilt = if let Some(geometry) = &self.body_geometry {
            rebuilt.with_body_geometry(geometry.clone(), geometry.profile_version())?
        } else { rebuilt };
        let rebuilt = if let Some(topology) = &self.compartment_topology {
            rebuilt.with_compartment_topology(topology.clone())?
        } else { rebuilt };
        if let Some(cytosol) = &self.cytosol {
            rebuilt.with_cytosol_state(cytosol.clone())
        } else { Ok(rebuilt) }
    }

    pub fn with_materials(
        &self,
        materials: OrganismMaterialState,
    ) -> Result<Self, OrganismStateAggregateError> {
        let rebuilt = Self::new(
            self.organism_id.clone(),
            self.spatial_state.clone(),
            materials,
            self.structures.clone(),
            self.machinery.clone(),
            self.information.clone(),
            self.condition.clone(),
        )?;
        let rebuilt = if let Some(geometry) = &self.body_geometry {
            rebuilt.with_body_geometry(geometry.clone(), geometry.profile_version())?
        } else {
            rebuilt
        };
        let rebuilt = if let Some(topology) = &self.compartment_topology {
            rebuilt.with_compartment_topology(topology.clone())?
        } else {
            rebuilt
        };
        if let Some(cytosol) = &self.cytosol {
            rebuilt.with_cytosol_state(cytosol.clone())
        } else {
            Ok(rebuilt)
        }
    }
}

#[cfg(test)]
#[path = "organism_tests.rs"]
mod tests;


#[cfg(test)]
mod surface_region_tests {
    use super::*;

    #[test]
    fn structure_surface_state_rejects_empty_and_duplicate_regions() {
        let structure = || StructureState::new(
            StructureId::new("structure:pg").unwrap(),
            StructureKind::PeptidoglycanSacculus,
            1,
            StructureComposition::Unresolved,
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap();

        assert_eq!(
            structure().with_surface_regions(Vec::new()).unwrap_err(),
            StructureStateError::EmptySurfaceRegionStateSet,
        );
        let region = || StructureSurfaceRegionState::new(
            "axial-0-circumferential-0",
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap();
        assert_eq!(
            structure().with_surface_regions(vec![region(), region()]).unwrap_err(),
            StructureStateError::DuplicateSurfaceRegionState,
        );
    }
}

#[cfg(test)]
mod regional_pg_accounting_tests {
    use super::*;
    use crate::quantity::AmountOfSubstanceMol;

    fn entry(id: &str, amount: f64) -> MaterialInventoryEntry {
        MaterialInventoryEntry::new(
            MaterialDefinitionId::new(id).unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(amount).unwrap()),
        ).unwrap()
    }

    fn pg_structure() -> StructureState {
        StructureState::new(
            StructureId::new("structure:pg-regional-test").unwrap(),
            StructureKind::PeptidoglycanSacculus,
            1,
            StructureComposition::Present(vec![entry("material:pg-test", 10.0)]),
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap().with_surface_regions(vec![
            StructureSurfaceRegionState::new("region:a", StructuralIntegrity::Intact, StructuralFunction::Functional).unwrap(),
            StructureSurfaceRegionState::new("region:b", StructuralIntegrity::Intact, StructuralFunction::Functional).unwrap(),
        ]).unwrap()
    }

    #[test]
    fn regional_pg_allocations_conserve_parent_material_exactly() {
        let pg = pg_structure().with_regional_material_allocations(vec![
            StructureRegionMaterialAllocation::new("region:a", vec![entry("material:pg-test", 4.0)]).unwrap(),
            StructureRegionMaterialAllocation::new("region:b", vec![entry("material:pg-test", 6.0)]).unwrap(),
        ]).unwrap();
        assert_eq!(pg.regional_material_allocations().unwrap().len(), 2);
        assert_eq!(pg, pg.clone());
    }

    #[test]
    fn regional_pg_allocations_reject_underallocation_and_unknown_regions() {
        let underallocated = pg_structure().with_regional_material_allocations(vec![
            StructureRegionMaterialAllocation::new("region:a", vec![entry("material:pg-test", 4.0)]).unwrap(),
            StructureRegionMaterialAllocation::new("region:b", vec![entry("material:pg-test", 5.0)]).unwrap(),
        ]);
        assert_eq!(underallocated.unwrap_err(), StructureStateError::RegionalAccountingMaterialMismatch);

        let unknown_region = pg_structure().with_regional_material_allocations(vec![
            StructureRegionMaterialAllocation::new("region:a", vec![entry("material:pg-test", 4.0)]).unwrap(),
            StructureRegionMaterialAllocation::new("region:c", vec![entry("material:pg-test", 6.0)]).unwrap(),
        ]);
        assert_eq!(unknown_region.unwrap_err(), StructureStateError::RegionalAccountingRegionMismatch);
    }

    #[test]
    fn generic_composition_replacement_preserves_local_surface_condition() {
        let updated = pg_structure().with_composition(
            StructureComposition::Present(vec![entry("material:pg-test", 12.0)]),
        ).unwrap();
        assert_eq!(updated.surface_regions().unwrap().len(), 2);
        assert_eq!(updated.composition(), &StructureComposition::Present(vec![entry("material:pg-test", 12.0)]));
    }

    #[test]
    fn generic_composition_replacement_rejects_regional_pg_accounting() {
        let accounted = pg_structure().with_regional_material_allocations(vec![
            StructureRegionMaterialAllocation::new("region:a", vec![entry("material:pg-test", 4.0)]).unwrap(),
            StructureRegionMaterialAllocation::new("region:b", vec![entry("material:pg-test", 6.0)]).unwrap(),
        ]).unwrap();
        let updated = accounted.with_composition(
            StructureComposition::Present(vec![entry("material:pg-test", 11.0)]),
        );
        assert_eq!(updated.unwrap_err(), StructureStateError::RegionalAccountingRequiresRegionalOperation);
    }

    #[test]
    fn regional_pg_insert_and_remove_update_parent_and_region_together() {
        let accounted = pg_structure().with_regional_material_allocations(vec![
            StructureRegionMaterialAllocation::new("region:a", vec![entry("material:pg-test", 4.0)]).unwrap(),
            StructureRegionMaterialAllocation::new("region:b", vec![entry("material:pg-test", 6.0)]).unwrap(),
        ]).unwrap();
        let inserted = accounted.clone().apply_regional_material_change(
            "region:a", &MaterialDefinitionId::new("material:pg-test").unwrap(), 1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
            RegionalMaterialChange::Insert,
        ).unwrap();
        let StructureComposition::Present(parent) = inserted.composition() else { panic!("resolved composition expected"); };
        assert_eq!(parent[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(12.0).unwrap()));
        let region_a = inserted.regional_material_allocations().unwrap().iter()
            .find(|region| region.region_id() == "region:a").unwrap();
        assert_eq!(region_a.materials()[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(6.0).unwrap()));

        let removed = inserted.apply_regional_material_change(
            "region:b", &MaterialDefinitionId::new("material:pg-test").unwrap(), 1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.5).unwrap()),
            RegionalMaterialChange::Remove,
        ).unwrap();
        let StructureComposition::Present(parent) = removed.composition() else { panic!("resolved composition expected"); };
        assert_eq!(parent[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(10.5).unwrap()));
        let region_b = removed.regional_material_allocations().unwrap().iter()
            .find(|region| region.region_id() == "region:b").unwrap();
        assert_eq!(region_b.materials()[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.5).unwrap()));
        assert_eq!(accounted.composition(), &StructureComposition::Present(vec![entry("material:pg-test", 10.0)]));
    }

    #[test]
    fn regional_pg_changes_fail_closed_on_overdraw_or_unknown_region() {
        let accounted = pg_structure().with_regional_material_allocations(vec![
            StructureRegionMaterialAllocation::new("region:a", vec![entry("material:pg-test", 4.0)]).unwrap(),
            StructureRegionMaterialAllocation::new("region:b", vec![entry("material:pg-test", 6.0)]).unwrap(),
        ]).unwrap();
        let overdraw = accounted.clone().apply_regional_material_change(
            "region:a", &MaterialDefinitionId::new("material:pg-test").unwrap(), 1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.1).unwrap()),
            RegionalMaterialChange::Remove,
        );
        assert_eq!(overdraw.unwrap_err(), StructureStateError::RegionalMaterialQuantity(QuantityError::Negative));
        let unknown = accounted.apply_regional_material_change(
            "region:c", &MaterialDefinitionId::new("material:pg-test").unwrap(), 1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            RegionalMaterialChange::Insert,
        );
        assert_eq!(unknown.unwrap_err(), StructureStateError::RegionalAccountingRegionNotFound);
    }

    #[test]
    fn regional_pg_allocations_reject_non_pg_structures() {
        let membrane = StructureState::new(
            StructureId::new("structure:membrane-regional-test").unwrap(),
            StructureKind::CytoplasmicMembrane,
            1,
            StructureComposition::Present(vec![entry("material:membrane-test", 10.0)]),
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap().with_surface_regions(vec![
            StructureSurfaceRegionState::new("region:a", StructuralIntegrity::Intact, StructuralFunction::Functional).unwrap(),
        ]).unwrap();
        let result = membrane.with_regional_material_allocations(vec![
            StructureRegionMaterialAllocation::new("region:a", vec![entry("material:membrane-test", 10.0)]).unwrap(),
        ]);
        assert_eq!(result.unwrap_err(), StructureStateError::RegionalAccountingRequiresPeptidoglycan);
    }
}


#[cfg(test)]
mod regional_structure_effect_tests {
    use super::*;
    use crate::quantity::AmountOfSubstanceMol;

    fn entry(amount: f64) -> MaterialInventoryEntry {
        MaterialInventoryEntry::new(
            MaterialDefinitionId::new("material:regional-effect-test").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(amount).unwrap()),
        ).unwrap()
    }

    fn accounted_pg() -> StructureState {
        StructureState::new(
            StructureId::new("structure:regional-effect-test").unwrap(),
            StructureKind::PeptidoglycanSacculus,
            1,
            StructureComposition::Present(vec![entry(10.0)]),
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap()
        .with_surface_regions(vec![
            StructureSurfaceRegionState::new("region:repair", StructuralIntegrity::Damaged, StructuralFunction::Impaired).unwrap(),
            StructureSurfaceRegionState::new("region:other", StructuralIntegrity::Intact, StructuralFunction::Functional).unwrap(),
        ]).unwrap()
        .with_regional_material_allocations(vec![
            StructureRegionMaterialAllocation::new("region:repair", vec![entry(4.0)]).unwrap(),
            StructureRegionMaterialAllocation::new("region:other", vec![entry(6.0)]).unwrap(),
        ]).unwrap()
    }

    #[test]
    fn regional_pg_material_and_condition_transition_are_one_candidate_operation() {
        let original = accounted_pg();
        let repaired = original.clone().apply_regional_material_and_condition_change(
            "region:repair",
            &MaterialDefinitionId::new("material:regional-effect-test").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
            RegionalMaterialChange::Insert,
            StructuralIntegrity::Damaged,
            StructuralFunction::Impaired,
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap();

        let StructureComposition::Present(parent) = repaired.composition() else { panic!("resolved parent composition expected"); };
        assert_eq!(parent[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(12.0).unwrap()));
        let region = repaired.surface_regions().unwrap().iter()
            .find(|region| region.region_id() == "region:repair").unwrap();
        assert_eq!(region.integrity(), StructuralIntegrity::Intact);
        assert_eq!(region.function(), StructuralFunction::Functional);
        let allocation = repaired.regional_material_allocations().unwrap().iter()
            .find(|region| region.region_id() == "region:repair").unwrap();
        assert_eq!(allocation.materials()[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(6.0).unwrap()));

        // Candidate construction never mutates the source state.
        assert_eq!(original.surface_regions().unwrap()[0].integrity(), StructuralIntegrity::Damaged);
        assert_eq!(original.surface_regions().unwrap()[0].function(), StructuralFunction::Impaired);
    }

    #[test]
    fn localized_damage_removes_regional_material_and_marks_region_damaged_atomically() {
        let original = accounted_pg();
        let damaged = original.clone().apply_regional_material_and_condition_change(
            "region:repair",
            &MaterialDefinitionId::new("material:regional-effect-test").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.5).unwrap()),
            RegionalMaterialChange::Remove,
            StructuralIntegrity::Damaged,
            StructuralFunction::Impaired,
            StructuralIntegrity::Damaged,
            StructuralFunction::Impaired,
        ).unwrap();

        let StructureComposition::Present(parent) = damaged.composition() else {
            panic!("resolved parent composition expected");
        };
        assert_eq!(parent[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(8.5).unwrap()));
        let region = damaged.surface_regions().unwrap().iter()
            .find(|region| region.region_id() == "region:repair").unwrap();
        assert_eq!(region.integrity(), StructuralIntegrity::Damaged);
        assert_eq!(region.function(), StructuralFunction::Impaired);
        let allocation = damaged.regional_material_allocations().unwrap().iter()
            .find(|region| region.region_id() == "region:repair").unwrap();
        assert_eq!(allocation.materials()[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.5).unwrap()));

        // The operation returns a candidate; the source remains unchanged.
        assert_eq!(original.composition(), &StructureComposition::Present(vec![entry(10.0)]));
        assert_eq!(original.regional_material_allocations().unwrap()[0].materials()[0].quantity(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap()));
    }

    #[test]
    fn additional_damage_can_reduce_an_already_damaged_region_without_resetting_condition() {
        let first = accounted_pg().apply_regional_material_and_condition_change(
            "region:repair",
            &MaterialDefinitionId::new("material:regional-effect-test").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.5).unwrap()),
            RegionalMaterialChange::Remove,
            StructuralIntegrity::Damaged,
            StructuralFunction::Impaired,
            StructuralIntegrity::Damaged,
            StructuralFunction::Impaired,
        ).unwrap();
        let second = first.apply_regional_material_and_condition_change(
            "region:repair",
            &MaterialDefinitionId::new("material:regional-effect-test").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.5).unwrap()),
            RegionalMaterialChange::Remove,
            StructuralIntegrity::Damaged,
            StructuralFunction::Impaired,
            StructuralIntegrity::Damaged,
            StructuralFunction::Impaired,
        ).unwrap();

        let allocation = second.regional_material_allocations().unwrap().iter()
            .find(|region| region.region_id() == "region:repair").unwrap();
        assert_eq!(allocation.materials()[0].quantity(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()));
        let region = second.surface_regions().unwrap().iter()
            .find(|region| region.region_id() == "region:repair").unwrap();
        assert_eq!(region.integrity(), StructuralIntegrity::Damaged);
        assert_eq!(region.function(), StructuralFunction::Impaired);
    }

    #[test]
    fn regional_pg_condition_transition_rejects_stale_before_state_without_material_change() {
        let original = accounted_pg();
        let result = original.clone().apply_regional_material_and_condition_change(
            "region:repair",
            &MaterialDefinitionId::new("material:regional-effect-test").unwrap(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
            RegionalMaterialChange::Insert,
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        );
        assert_eq!(result.unwrap_err(), StructureStateError::RegionalConditionBeforeStateMismatch);
        assert_eq!(original.composition(), &StructureComposition::Present(vec![entry(10.0)]));
        assert_eq!(original.surface_regions().unwrap()[0].integrity(), StructuralIntegrity::Damaged);
    }
}


#[cfg(test)]
mod structure_architecture_tests {
    use super::*;
    use crate::identity::StructureId;

    #[test]
    fn internal_assembly_accepts_mreb_like_cortical_architecture() {
        let scaffold = StructureState::new(
            StructureId::new("structure:m1-internal-scaffold").unwrap(),
            StructureKind::InternalAssembly,
            1,
            StructureComposition::Unresolved,
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap().with_architecture(
            StructureArchitecture::MreBLikeCorticalFilamentNetwork,
        ).unwrap();

        assert_eq!(
            scaffold.architecture(),
            Some(StructureArchitecture::MreBLikeCorticalFilamentNetwork),
        );
        assert!(matches!(scaffold.composition(), StructureComposition::Unresolved));
    }

    #[test]
    fn structure_rejects_architecture_from_another_physical_kind() {
        let scaffold = StructureState::new(
            StructureId::new("structure:m1-invalid-scaffold").unwrap(),
            StructureKind::InternalAssembly,
            1,
            StructureComposition::Unresolved,
            StructuralIntegrity::Intact,
            StructuralFunction::Functional,
        ).unwrap();

        assert_eq!(
            scaffold.with_architecture(StructureArchitecture::PeptidoglycanSacculusShell).unwrap_err(),
            StructureStateError::StructureArchitectureKindMismatch,
        );
    }
}
