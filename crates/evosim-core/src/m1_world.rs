//! Production construction of the first M1 finite reference environment.
//!
//! The approved synthetic L-aspartate field and provisional 10 nM glucose
//! scenario are materialized as exact-version, finite patch inventories by the
//! M1 environment-configuration wrapper. Construction applies the approved initial-MVS
//! temperature, pH and pressure uniformly, and enforcing the approved closed
//! finite-world boundary. World identity and catalog-resolved chemical
//! identity/version remain explicit; no catalog or material-version default
//! is selected here.
//!
//! This creates environmental source stock only. It does not initialize a
//! founder, authorize uptake, infer kinetics, or execute D6 chemistry.

use std::{collections::HashSet, fmt};

use crate::{
    configuration::{MaterialSourceClass, ParameterStatus},
    d4_source::{molar_amount_from_nanomolar_concentration, D4AqueousSourceError},
    environment::{
        BoundaryCondition, EnvironmentalConditions, Patch,
        PatchMaterialPhase, PatchPhaseVolumes, PhaseMaterialInventoryEntry,
        World, WorldGeometry, WorldOrigin,
    },
    identity::{MaterialDefinitionId, PatchId, WorldId},
    m1_initial_field::{
        m1_reference_aspartate_initial_field, M1_REFERENCE_WORLD_PATCH_COUNT,
    },
    material::{
        MaterialCatalog, MaterialComposition, MaterialDefinitionError,
        MaterialInventoryEntry,
    },
    quantity::{MaterialQuantity, MaterialQuantityBasis, PhValue, PressurePascal, TemperatureKelvin, VolumeCubicMetre},
};

/// Exact ChEBI identities required for the M1 aqueous source fields.
pub const M1_ASPARTATE_CHEMICAL_IDENTITY: &str = "CHEBI:29991";
pub const M1_GLUCOSE_CHEMICAL_IDENTITY: &str = "CHEBI:4167";
/// Provisional finite glucose concentration selected for the first Founder run.
pub const M1_REFERENCE_GLUCOSE_NANOMOLAR: f64 = 10.0;

/// Approved initial-MVS conditions applied to every patch in the M1 world.
/// Canonical values: 293.15 K, pH 7.2, and 101325 Pa.
pub fn m1_initial_environmental_conditions() -> EnvironmentalConditions {
    EnvironmentalConditions::new(
        TemperatureKelvin::from_celsius(20.0).expect("20 °C is a valid temperature"),
        PhValue::new(7.2).expect("pH 7.2 is finite"),
        Some(PressurePascal::new(101_325.0).expect("101.325 kPa is a valid pressure")),
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum M1ReferenceWorldError {
    ZeroMaterialVersion,
    UnknownMaterialDefinition {
        material_id: String,
        material_version: u32,
    },
    MaterialChemicalIdentityMismatch {
        material_id: String,
        material_version: u32,
        actual_identity: Option<String>,
    },
    InvalidPatchIdentity(String),
    InvalidInventory(String),
    InvalidInventoryConversion(D4AqueousSourceError),
    InvalidPhaseAllocation(String),
    InvalidPhaseVolumes(String),
    InvalidWorld(String),
    InvalidMaterialField(String),
    DuplicateMaterialField(String),
}

impl fmt::Display for M1ReferenceWorldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for M1ReferenceWorldError {}


/// State of one patch-local entry in a versioned aqueous source field.
/// Explicit absence and unresolved availability are distinct from a present
/// zero quantity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum M1AqueousMaterialPatchState {
    Present(MaterialQuantity),
    ExplicitlyAbsent,
    Unresolved,
}

/// One patch's state for one material field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct M1AqueousMaterialPatchAssignment {
    coordinate: crate::environment::PatchCoordinate,
    state: M1AqueousMaterialPatchState,
}

impl M1AqueousMaterialPatchAssignment {
    pub const fn present(
        coordinate: crate::environment::PatchCoordinate,
        quantity: MaterialQuantity,
    ) -> Self {
        Self { coordinate, state: M1AqueousMaterialPatchState::Present(quantity) }
    }

    pub const fn explicitly_absent(
        coordinate: crate::environment::PatchCoordinate,
    ) -> Self {
        Self { coordinate, state: M1AqueousMaterialPatchState::ExplicitlyAbsent }
    }

    pub const fn unresolved(
        coordinate: crate::environment::PatchCoordinate,
    ) -> Self {
        Self { coordinate, state: M1AqueousMaterialPatchState::Unresolved }
    }

    pub const fn coordinate(self) -> crate::environment::PatchCoordinate { self.coordinate }
    pub const fn state(self) -> M1AqueousMaterialPatchState { self.state }
}

/// A complete, exact-version aqueous material field over the M1 reference
/// world. Every patch is explicit: present, explicitly absent, or unresolved.
/// This is a configuration-time source manifest, not an uptake capability.
#[derive(Debug, Clone, PartialEq)]
pub struct M1AqueousMaterialField {
    material_id: MaterialDefinitionId,
    material_version: u32,
    quantity_basis: MaterialQuantityBasis,
    source_class: MaterialSourceClass,
    source_reference: String,
    rationale: String,
    status: ParameterStatus,
    required: bool,
    assignments: Vec<M1AqueousMaterialPatchAssignment>,
}

impl M1AqueousMaterialField {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        material_id: MaterialDefinitionId,
        material_version: u32,
        quantity_basis: MaterialQuantityBasis,
        source_class: MaterialSourceClass,
        source_reference: impl Into<String>,
        rationale: impl Into<String>,
        status: ParameterStatus,
        required: bool,
        mut assignments: Vec<M1AqueousMaterialPatchAssignment>,
    ) -> Result<Self, M1ReferenceWorldError> {
        let source_reference = source_reference.into();
        let rationale = rationale.into();
        if material_version == 0
            || source_reference.trim().is_empty()
            || rationale.trim().is_empty()
            || status == ParameterStatus::Unresolved
            || assignments.len() != M1_REFERENCE_WORLD_PATCH_COUNT
        {
            return Err(M1ReferenceWorldError::InvalidMaterialField(
                material_id.as_str().to_owned(),
            ));
        }

        if source_class == MaterialSourceClass::Unresolved
            && assignments.iter().any(|assignment| {
                assignment.state() != M1AqueousMaterialPatchState::Unresolved
            })
        {
            return Err(M1ReferenceWorldError::InvalidMaterialField(
                material_id.as_str().to_owned(),
            ));
        }

        assignments.sort_by_key(|assignment| assignment.coordinate());
        let mut coordinates = HashSet::with_capacity(assignments.len());
        for assignment in &assignments {
            let coordinate = assignment.coordinate();
            if coordinate.distance(crate::environment::PatchCoordinate::new(0, 0))
                > u64::from(crate::m1_initial_field::M1_REFERENCE_WORLD_RADIUS)
                || !coordinates.insert(coordinate)
            {
                return Err(M1ReferenceWorldError::InvalidMaterialField(
                    material_id.as_str().to_owned(),
                ));
            }
            if let M1AqueousMaterialPatchState::Present(quantity) = assignment.state() {
                if quantity.basis() != quantity_basis {
                    return Err(M1ReferenceWorldError::InvalidMaterialField(
                        material_id.as_str().to_owned(),
                    ));
                }
            }
        }

        Ok(Self {
            material_id,
            material_version,
            quantity_basis,
            source_class,
            source_reference,
            rationale,
            status,
            required,
            assignments,
        })
    }

    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn quantity_basis(&self) -> MaterialQuantityBasis { self.quantity_basis }
    pub const fn source_class(&self) -> MaterialSourceClass { self.source_class }
    pub fn source_reference(&self) -> &str { &self.source_reference }
    pub fn rationale(&self) -> &str { &self.rationale }
    pub const fn status(&self) -> ParameterStatus { self.status }
    pub const fn is_required(&self) -> bool { self.required }
    pub fn assignments(&self) -> &[M1AqueousMaterialPatchAssignment] { &self.assignments }

    pub fn assignment_at(
        &self,
        coordinate: crate::environment::PatchCoordinate,
    ) -> Option<M1AqueousMaterialPatchAssignment> {
        self.assignments
            .binary_search_by_key(&coordinate, |assignment| assignment.coordinate())
            .ok()
            .map(|index| self.assignments[index])
    }
}

/// Convert the approved L-aspartate concentration field into a complete
/// versioned aqueous source field. The caller still supplies the exact
/// material ID/version and catalog revision; this helper selects neither.
pub fn m1_reference_aspartate_material_field(
    material_id: MaterialDefinitionId,
    material_version: u32,
    origin: WorldOrigin,
    material_catalog: &MaterialCatalog,
) -> Result<M1AqueousMaterialField, M1ReferenceWorldError> {
    if material_version == 0 {
        return Err(M1ReferenceWorldError::ZeroMaterialVersion);
    }
    let definition = material_catalog
        .resolve_definition(&material_id, material_version)
        .ok_or_else(|| M1ReferenceWorldError::UnknownMaterialDefinition {
            material_id: material_id.as_str().to_owned(),
            material_version,
        })?;
    let chemical_identity = match definition.composition() {
        Some(MaterialComposition::ChemicallyDefined(composition)) => {
            Some(composition.identity().to_owned())
        }
        Some(MaterialComposition::Heterogeneous(_)) => Some("heterogeneous composition".into()),
        None => None,
    };
    if !chemical_identity.as_deref().is_some_and(|identity| {
        identity
            .split(|character: char| {
                !character.is_ascii_alphanumeric() && character != ':' && character != '-'
            })
            .any(|token| token.eq_ignore_ascii_case(M1_ASPARTATE_CHEMICAL_IDENTITY))
    }) {
        return Err(M1ReferenceWorldError::MaterialChemicalIdentityMismatch {
            material_id: material_id.as_str().to_owned(),
            material_version,
            actual_identity: chemical_identity,
        });
    }

    let geometry = WorldGeometry::m1_reference(origin)
        .map_err(|error| M1ReferenceWorldError::InvalidWorld(error.to_string()))?;
    let assignments = m1_reference_aspartate_initial_field()
        .into_iter()
        .map(|assignment| {
            let amount = assignment
                .molar_inventory(geometry.patch_volume())
                .map_err(M1ReferenceWorldError::InvalidInventoryConversion)?;
            Ok(M1AqueousMaterialPatchAssignment::present(
                assignment.coordinate(),
                MaterialQuantity::Amount(amount),
            ))
        })
        .collect::<Result<Vec<_>, M1ReferenceWorldError>>()?;

    M1AqueousMaterialField::new(
        material_id,
        material_version,
        MaterialQuantityBasis::AmountOfSubstance,
        MaterialSourceClass::EnvironmentalStock,
        "derived:BCC192-field-and-BCC193-patch-volume",
        "Finite molar inventory derived from the approved synthetic nM field multiplied by the exact 1.0 nL geometric patch volume; hotspot concentrations remain scenario assumptions.",
        ParameterStatus::Derived,
        true,
        assignments,
    )
}

/// Convert the approved first-run glucose scenario into an exact-version,
/// finite aqueous source inventory across all 721 patches. The 10 nM value is
/// a provisional freshwater scenario allocation, not a direct glucose-only
/// measurement. It is materialized once at T0; this helper creates no
/// replenishment or uptake capability.
pub fn m1_reference_glucose_material_field(
    material_id: MaterialDefinitionId,
    material_version: u32,
    origin: WorldOrigin,
    material_catalog: &MaterialCatalog,
) -> Result<M1AqueousMaterialField, M1ReferenceWorldError> {
    if material_version == 0 {
        return Err(M1ReferenceWorldError::ZeroMaterialVersion);
    }
    let definition = material_catalog
        .resolve_definition(&material_id, material_version)
        .ok_or_else(|| M1ReferenceWorldError::UnknownMaterialDefinition {
            material_id: material_id.as_str().to_owned(),
            material_version,
        })?;
    let chemical_identity = match definition.composition() {
        Some(MaterialComposition::ChemicallyDefined(composition)) => {
            Some(composition.identity().to_owned())
        }
        Some(MaterialComposition::Heterogeneous(_)) => Some("heterogeneous composition".into()),
        None => None,
    };
    if !chemical_identity.as_deref().is_some_and(|identity| {
        identity
            .split(|character: char| {
                !character.is_ascii_alphanumeric() && character != ':' && character != '-'
            })
            .any(|token| token.eq_ignore_ascii_case(M1_GLUCOSE_CHEMICAL_IDENTITY))
    }) {
        return Err(M1ReferenceWorldError::MaterialChemicalIdentityMismatch {
            material_id: material_id.as_str().to_owned(),
            material_version,
            actual_identity: chemical_identity,
        });
    }

    let geometry = WorldGeometry::m1_reference(origin)
        .map_err(|error| M1ReferenceWorldError::InvalidWorld(error.to_string()))?;
    let assignments = m1_reference_aspartate_initial_field()
        .into_iter()
        .map(|assignment| {
            let amount = molar_amount_from_nanomolar_concentration(
                M1_REFERENCE_GLUCOSE_NANOMOLAR,
                geometry.patch_volume(),
            )
            .map_err(M1ReferenceWorldError::InvalidInventoryConversion)?;
            Ok(M1AqueousMaterialPatchAssignment::present(
                assignment.coordinate(),
                MaterialQuantity::Amount(amount),
            ))
        })
        .collect::<Result<Vec<_>, M1ReferenceWorldError>>()?;

    M1AqueousMaterialField::new(
        material_id,
        material_version,
        MaterialQuantityBasis::AmountOfSubstance,
        MaterialSourceClass::EnvironmentalStock,
        "derived:2026-12-12-M1-provisional-glucose-field",
        "Finite 10 nM D-glucose allocation in each 1.0 nL patch (1.0e-17 mol per patch); 5-20 nM is retained as an exploratory scenario bracket, not a glucose-specific measured interval.",
        ParameterStatus::Derived,
        true,
        assignments,
    )
}

/// Build the aspartate-only compatibility form of the 721-patch M1 world.
///
/// Production M1 environment configurations should use
/// `build_m1_reference_world_with_material_fields` with both the approved
/// aspartate field and the provisional glucose field. This compatibility
/// helper does not include glucose.
///
/// Applies the approved initial-MVS conditions (20 °C, pH 7.2, 101.325 kPa)
/// uniformly to every patch. The approved `Closed` boundary is enforced by
/// this constructor. The exact material ID and version must resolve in the
/// supplied immutable catalog and
/// its chemically defined identity must contain the exact CHEBI:29991 accession.
/// Additional formula/charge descriptors are retained and accepted; no
/// latest-version fallback occurs.
///
/// Each patch receives:
/// - one finite L-aspartate molar inventory derived from its approved nM field;
/// - an exact-version aqueous phase allocation matching that inventory;
/// - a resolved T0 phase-volume ledger with the full 1.0 nL patch capacity
///   aqueous and zero mineral, organic-particle, other-occupied, and
///   unoccupied-non-liquid volume.
pub fn build_m1_reference_world(
    world_id: WorldId,
    origin: WorldOrigin,
    aspartate_material_id: MaterialDefinitionId,
    aspartate_material_version: u32,
    material_catalog: &MaterialCatalog,
) -> Result<World, M1ReferenceWorldError> {
    let aspartate = m1_reference_aspartate_material_field(
        aspartate_material_id,
        aspartate_material_version,
        origin,
        material_catalog,
    )?;
    build_m1_reference_world_with_material_fields(
        world_id,
        origin,
        &[aspartate],
        material_catalog,
    )
}

/// Build the M1 finite world from one or more complete, exact-version aqueous
/// material fields. Every field explicitly covers all 721 patches. Present
/// inventories are materialized; absent and unresolved states remain metadata
/// and never become zero-valued inventory entries.
pub fn build_m1_reference_world_with_material_fields(
    world_id: WorldId,
    origin: WorldOrigin,
    fields: &[M1AqueousMaterialField],
    material_catalog: &MaterialCatalog,
) -> Result<World, M1ReferenceWorldError> {
    if fields.is_empty() {
        return Err(M1ReferenceWorldError::InvalidWorld(
            "M1 world requires at least one explicit material field".to_owned(),
        ));
    }

    let mut material_ids = HashSet::with_capacity(fields.len());
    for field in fields {
        if !material_ids.insert(field.material_id().clone()) {
            return Err(M1ReferenceWorldError::DuplicateMaterialField(
                field.material_id().as_str().to_owned(),
            ));
        }
        material_catalog
            .resolve_definition(field.material_id(), field.material_version())
            .ok_or_else(|| M1ReferenceWorldError::UnknownMaterialDefinition {
                material_id: field.material_id().as_str().to_owned(),
                material_version: field.material_version(),
            })?;
    }

    let coordinates: Vec<_> = fields[0]
        .assignments()
        .iter()
        .map(|assignment| assignment.coordinate())
        .collect();
    if coordinates.len() != M1_REFERENCE_WORLD_PATCH_COUNT {
        return Err(M1ReferenceWorldError::InvalidWorld(format!(
            "source field contains {} coordinates; expected {}",
            coordinates.len(),
            M1_REFERENCE_WORLD_PATCH_COUNT,
        )));
    }
    for field in fields.iter().skip(1) {
        if field.assignments().iter().map(|entry| entry.coordinate()).ne(coordinates.iter().copied()) {
            return Err(M1ReferenceWorldError::InvalidMaterialField(
                field.material_id().as_str().to_owned(),
            ));
        }
    }

    let geometry = WorldGeometry::m1_reference(origin)
        .map_err(|error| M1ReferenceWorldError::InvalidWorld(error.to_string()))?;
    let patch_volume = geometry.patch_volume();
    let zero_volume = VolumeCubicMetre::new(0.0)
        .map_err(|error| M1ReferenceWorldError::InvalidPhaseVolumes(error.to_string()))?;
    let phase_volumes = PatchPhaseVolumes::new(
        patch_volume,
        zero_volume,
        zero_volume,
        zero_volume,
        Some(zero_volume),
    )
    .map_err(|error| M1ReferenceWorldError::InvalidPhaseVolumes(error.to_string()))?;

    let mut patches = Vec::with_capacity(coordinates.len());
    for coordinate in coordinates {
        let mut aggregate_inventories = Vec::with_capacity(fields.len());
        let mut phase_inventories = Vec::with_capacity(fields.len());
        for field in fields {
            let assignment = field.assignment_at(coordinate).ok_or_else(|| {
                M1ReferenceWorldError::InvalidMaterialField(
                    field.material_id().as_str().to_owned(),
                )
            })?;
            if let M1AqueousMaterialPatchState::Present(quantity) = assignment.state() {
                let aggregate = MaterialInventoryEntry::new(
                    field.material_id().clone(),
                    field.material_version(),
                    quantity,
                )
                .map_err(|error: MaterialDefinitionError| {
                    M1ReferenceWorldError::InvalidInventory(error.to_string())
                })?;
                let phase = PhaseMaterialInventoryEntry::new(
                    field.material_id().clone(),
                    field.material_version(),
                    PatchMaterialPhase::Aqueous,
                    quantity,
                )
                .map_err(|error| M1ReferenceWorldError::InvalidPhaseAllocation(error.to_string()))?;
                aggregate_inventories.push(aggregate);
                phase_inventories.push(phase);
            }
        }

        let patch_id = PatchId::new(format!(
            "patch:m1-reference:q{}:r{}",
            coordinate.q(),
            coordinate.r(),
        ))
        .map_err(|error| M1ReferenceWorldError::InvalidPatchIdentity(error.to_string()))?;

        let patch = Patch::new(
            patch_id,
            coordinate,
            aggregate_inventories,
            m1_initial_environmental_conditions(),
        )
        .map_err(|error| M1ReferenceWorldError::InvalidWorld(error.to_string()))?
        .with_phase_volumes(phase_volumes)
        .with_phase_material_inventories(phase_inventories)
        .map_err(|error| M1ReferenceWorldError::InvalidPhaseAllocation(error.to_string()))?;

        patches.push(patch);
    }

    World::new(world_id, geometry, BoundaryCondition::Closed, patches)
        .map_err(|error| M1ReferenceWorldError::InvalidWorld(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        environment::PatchMaterialPhase,
        identity::CatalogVersionId,
        material::{ChemicalComposition, MaterialDefinition},
        quantity::AmountOfSubstanceMol,
    };

    fn catalog_with_aspartate(identity: &str) -> (MaterialCatalog, MaterialDefinitionId) {
        let id = MaterialDefinitionId::new("material:chebi-29991-l-aspartate").unwrap();
        let definition = MaterialDefinition::new(id.clone(), 1, "L-aspartate")
            .unwrap()
            .with_composition(MaterialComposition::ChemicallyDefined(
                ChemicalComposition::new(identity, None).unwrap(),
            ));
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:m1-world-test").unwrap(),
            vec![definition],
            vec![],
        )
        .unwrap();
        (catalog, id)
    }

    fn build(catalog: &MaterialCatalog, id: MaterialDefinitionId, version: u32) -> Result<World, M1ReferenceWorldError> {
        build_m1_reference_world(
            WorldId::new("world:m1-reference-test").unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
            id,
            version,
            catalog,
        )
    }

    #[test]
    fn applies_approved_closed_finite_world_boundary() {
        let (catalog, id) = catalog_with_aspartate(M1_ASPARTATE_CHEMICAL_IDENTITY);
        let world = build(&catalog, id, 1).unwrap();
        assert_eq!(world.boundary(), &BoundaryCondition::Closed);
    }

    #[test]
    fn applies_approved_initial_mvs_conditions_to_every_patch() {
        let (catalog, id) = catalog_with_aspartate(M1_ASPARTATE_CHEMICAL_IDENTITY);
        let world = build(&catalog, id, 1).unwrap();
        for patch in world.patches() {
            let conditions = patch.conditions();
            assert!((conditions.temperature().as_celsius() - 20.0).abs() < 1.0e-12);
            assert!((conditions.ph().value() - 7.2).abs() < 1.0e-12);
            assert_eq!(conditions.pressure().unwrap().value(), 101_325.0);
        }
    }

    #[test]
    fn materializes_all_721_patches_with_geometry_and_t0_phase_volume() {
        let (catalog, id) = catalog_with_aspartate(M1_ASPARTATE_CHEMICAL_IDENTITY);
        let world = build(&catalog, id, 1).unwrap();

        assert_eq!(world.patches().len(), M1_REFERENCE_WORLD_PATCH_COUNT);
        assert!((world.geometry().patch_area().value() - 1.0e-8).abs() < 1.0e-22);
        assert!((world.geometry().patch_volume().value() - 1.0e-12).abs() < 1.0e-26);

        for patch in world.patches() {
            let phases = patch.phase_volumes().unwrap();
            assert!((phases.aqueous().value() - 1.0e-12).abs() < 1.0e-26);
            assert_eq!(phases.mineral_solid().value(), 0.0);
            assert_eq!(phases.organic_particles().value(), 0.0);
            assert_eq!(phases.other_occupied().value(), 0.0);
            assert_eq!(phases.unoccupied_non_liquid().unwrap().value(), 0.0);

            let allocations = patch.phase_material_inventories().unwrap();
            assert_eq!(allocations.len(), 1);
            assert_eq!(allocations[0].phase(), PatchMaterialPhase::Aqueous);
            assert_eq!(allocations[0].material_version(), 1);
            let MaterialQuantity::Amount(phase_amount) = allocations[0].quantity() else {
                panic!("aqueous aspartate allocation must use molar amount");
            };
            let MaterialQuantity::Amount(aggregate_amount) = patch.material_inventories()[0].quantity() else {
                panic!("aggregate aspartate inventory must use molar amount");
            };
            assert_eq!(phase_amount.value(), aggregate_amount.value());
        }
    }

    #[test]
    fn materialized_world_preserves_approved_finite_aspartate_field() {
        let (catalog, id) = catalog_with_aspartate(M1_ASPARTATE_CHEMICAL_IDENTITY);
        let world = build(&catalog, id, 1).unwrap();
        let mut background_count = 0usize;
        let mut hotspot_count = 0usize;
        let mut total_moles = 0.0_f64;

        for patch in world.patches() {
            let inventory = &patch.material_inventories()[0];
            assert_eq!(inventory.material_version(), 1);
            let MaterialQuantity::Amount(amount) = inventory.quantity() else {
                panic!("M1 aspartate stock must use molar amount");
            };
            total_moles += amount.value();
            if (amount.value() - 2.0e-18).abs() < 1.0e-30 {
                background_count += 1;
            } else if (amount.value() - 1.5e-17).abs() < 1.0e-29 {
                hotspot_count += 1;
            } else {
                panic!("unexpected patch stock: {}", amount.value());
            }
        }

        assert_eq!(background_count, 663);
        assert_eq!(hotspot_count, 58);
        assert!((total_moles - 2.196e-15).abs() < 1.0e-27);
    }

    #[test]
    fn material_version_must_resolve_exactly_without_latest_fallback() {
        let (catalog, id) = catalog_with_aspartate(M1_ASPARTATE_CHEMICAL_IDENTITY);
        assert!(matches!(
            build(&catalog, id, 2),
            Err(M1ReferenceWorldError::UnknownMaterialDefinition {
                material_version: 2,
                ..
            })
        ));
    }

    #[test]
    fn catalog_definition_must_prove_the_exact_l_aspartate_chemical_identity() {
        let (catalog, id) = catalog_with_aspartate("CHEBI:29990");
        assert!(matches!(
            build(&catalog, id, 1),
            Err(M1ReferenceWorldError::MaterialChemicalIdentityMismatch { .. })
        ));
    }

    #[test]
    fn material_version_zero_is_rejected_before_catalog_resolution() {
        let (catalog, id) = catalog_with_aspartate(M1_ASPARTATE_CHEMICAL_IDENTITY);
        assert_eq!(
            build(&catalog, id, 0).unwrap_err(),
            M1ReferenceWorldError::ZeroMaterialVersion
        );
    }

    #[test]
    fn total_inventory_is_an_absolute_finite_amount_not_a_concentration() {
        let (catalog, id) = catalog_with_aspartate(M1_ASPARTATE_CHEMICAL_IDENTITY);
        let world = build(&catalog, id, 1).unwrap();
        let total = world.patches().iter().map(|patch| {
            let MaterialQuantity::Amount(amount) = patch.material_inventories()[0].quantity() else {
                unreachable!()
            };
            AmountOfSubstanceMol::new(amount.value()).unwrap()
        }).map(|amount| amount.value()).sum::<f64>();
        assert!((total - 2.196e-15).abs() < 1.0e-27);
    }
    #[test]
    fn provisional_glucose_field_is_finite_exact_versioned_and_uniform() {
        let catalog = crate::m1_catalog::build_m1_reference_material_catalog(
            CatalogVersionId::new("catalog:m1-glucose-field-test").unwrap(),
        ).unwrap();
        let id = MaterialDefinitionId::new("material:glucose").unwrap();
        let field = m1_reference_glucose_material_field(
            id.clone(),
            1,
            WorldOrigin::new(0.0, 0.0).unwrap(),
            &catalog,
        ).unwrap();

        assert_eq!(field.material_id(), &id);
        assert_eq!(field.material_version(), 1);
        assert_eq!(field.assignments().len(), M1_REFERENCE_WORLD_PATCH_COUNT);
        assert_eq!(field.source_class(), MaterialSourceClass::EnvironmentalStock);
        assert!(field.is_required());
        let mut total = 0.0;
        for assignment in field.assignments() {
            let M1AqueousMaterialPatchState::Present(MaterialQuantity::Amount(amount)) =
                assignment.state() else {
                    panic!("provisional glucose field must contain finite present stock");
                };
            assert!((amount.value() - 1.0e-17).abs() < 1.0e-30);
            total += amount.value();
        }
        assert!((total - 7.21e-15).abs() < 1.0e-27);
    }

    #[test]
    fn glucose_field_rejects_a_catalog_identity_that_is_not_d_glucose() {
        let id = MaterialDefinitionId::new("fixture:wrong-glucose-identity").unwrap();
        let definition = MaterialDefinition::new(id.clone(), 1, "misidentified glucose")
            .unwrap()
            .with_composition(MaterialComposition::ChemicallyDefined(
                ChemicalComposition::new("CHEBI:29991", None).unwrap(),
            ));
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:m1-wrong-glucose-test").unwrap(),
            vec![definition],
            vec![],
        ).unwrap();

        assert!(matches!(
            m1_reference_glucose_material_field(
                id,
                1,
                WorldOrigin::new(0.0, 0.0).unwrap(),
                &catalog,
            ),
            Err(M1ReferenceWorldError::MaterialChemicalIdentityMismatch { .. })
        ));
    }

}
