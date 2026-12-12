//! Evidence-bounded T0 structural quantities for the first M1 founder.
//!
//! Counts are explicit coarse-grained molecule/repeat-unit equivalents. They
//! do not imply unresolved acyl-chain identities, PG crosslink topology or
//! MreB polymerized fraction. See docs/M1-FOUNDER-T0-STRUCTURAL-BASELINE.md.

use crate::{
    body_geometry::{
        BodyGeometryError, BodyShape, GeometryStatus, OrganismBodyGeometry,
        SurfaceCoordinateRegion,
    },
    identity::{MaterialDefinitionId, ProfileId, StructureId},
    material::{MaterialDefinitionError, MaterialInventoryEntry},
    organism::{
        OrganismMaterialState, OrganismStructureContents, OrganismStructureState,
        PeptidoglycanCarrierContents, PeptidoglycanCarrierPool, StructureArchitecture, StructureComposition,
        StructureKind, StructureRegionMaterialAllocation, StructureState,
        StructureStateError, StructureSurfaceRegionState, StructuralFunction,
        StructuralIntegrity,
    },
    quantity::MaterialQuantity,
};

pub const M1_FOUNDER_CAPSULE_LENGTH_METRES: f64 = 2.0e-6;
pub const M1_FOUNDER_CAPSULE_DIAMETER_METRES: f64 = 0.8e-6;
pub const M1_FOUNDER_SURFACE_AREA_SQUARE_METRES: f64 = 5.026_548_245_743_669e-12;
pub const M1_FOUNDER_VOLUME_CUBIC_METRES: f64 = 8.712_683_625_955_692e-19;

pub const M1_FOUNDER_MEMBRANE_PE_LIPID_COUNT: u64 = 12_566_370;
pub const M1_FOUNDER_MEMBRANE_PG_LIPID_COUNT: u64 = 3_351_032;
pub const M1_FOUNDER_MEMBRANE_CL_LIPID_COUNT: u64 = 837_758;
pub const M1_FOUNDER_PG_REPEAT_UNIT_COUNT: u64 = 2_010_619;
/// Approximate whole-cell UndP/UndPP carrier pool from E. coli literature.
pub const M1_FOUNDER_PG_CARRIER_COUNT: u64 = 150_000;


pub const M1_FOUNDER_MEMBRANE_PE_ID: &str = "material:cg-phosphatidylethanolamine";
pub const M1_FOUNDER_MEMBRANE_PG_ID: &str = "material:cg-phosphatidylglycerol";
pub const M1_FOUNDER_MEMBRANE_CL_ID: &str = "material:cg-cardiolipin";
pub const M1_FOUNDER_PG_REPEAT_UNIT_ID: &str = "material:cg-peptidoglycan-repeat-unit";
pub const M1_FOUNDER_PG_CARRIER_ID: &str = "material:cg-undecaprenyl-carrier";
/// Profile-scoped reference identity only; not a T0 scaffold inventory.
pub const M1_FOUNDER_MREB_ID: &str = "material:ecoli-k12-mreb-protein";

fn count_entry(id: &str, count: u64) -> Result<MaterialInventoryEntry, MaterialDefinitionError> {
    MaterialInventoryEntry::new(
        MaterialDefinitionId::new(id).expect("static material IDs are non-empty"),
        1,
        MaterialQuantity::Count(count),
    )
}


#[derive(Debug)]
pub enum M1FounderBaselineBuildError {
    PgCarrierUnresolved,
    PgCarrierAbsent,
    PgCarrierNotPositive,
    Material(MaterialDefinitionError),
    Structure(StructureStateError),
    Geometry(BodyGeometryError),
}

impl std::fmt::Display for M1FounderBaselineBuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PgCarrierUnresolved => f.write_str("M1 founder requires an explicitly quantified PG carrier pool"),
            Self::PgCarrierAbsent => f.write_str("M1 founder cannot start without a PG carrier pool"),
            Self::PgCarrierNotPositive => f.write_str("M1 founder PG carrier pool must have positive total stock"),
            Self::Material(error) => write!(f, "founder baseline material construction failed: {error}"),
            Self::Structure(error) => write!(f, "founder baseline structure construction failed: {error}"),
            Self::Geometry(error) => write!(f, "founder baseline geometry construction failed: {error:?}"),
        }
    }
}

impl std::error::Error for M1FounderBaselineBuildError {}

impl From<MaterialDefinitionError> for M1FounderBaselineBuildError {
    fn from(error: MaterialDefinitionError) -> Self { Self::Material(error) }
}
impl From<StructureStateError> for M1FounderBaselineBuildError {
    fn from(error: StructureStateError) -> Self { Self::Structure(error) }
}
impl From<BodyGeometryError> for M1FounderBaselineBuildError {
    fn from(error: BodyGeometryError) -> Self { Self::Geometry(error) }
}

/// Build the finite T0 membrane, PG sacculus and MreB-like cortical assembly
/// using the existing structure/material owner model. No resource or acquired
/// stock is created; each quantity has exactly one structural owner.
/// The carrier state is explicit and must be supplied by the founder initializer.
pub fn build_m1_founder_structures_with_pg_carrier(
    materials: &OrganismMaterialState,
    pg_carrier: PeptidoglycanCarrierContents,
) -> Result<OrganismStructureState, M1FounderBaselineBuildError> {
    match &pg_carrier {
        PeptidoglycanCarrierContents::Present(carrier) if carrier.has_positive_total() => {}
        PeptidoglycanCarrierContents::Present(_) => return Err(M1FounderBaselineBuildError::PgCarrierNotPositive),
        PeptidoglycanCarrierContents::ExplicitlyAbsent => return Err(M1FounderBaselineBuildError::PgCarrierAbsent),
        PeptidoglycanCarrierContents::Unresolved => return Err(M1FounderBaselineBuildError::PgCarrierUnresolved),
    }
    build_m1_founder_structures_inner(materials, pg_carrier)
}

/// Provisional structural-only builder. Retains an unresolved carrier and
/// therefore cannot by itself produce a publishable M1 founder.
pub fn build_m1_founder_structures(
    materials: &OrganismMaterialState,
) -> Result<OrganismStructureState, M1FounderBaselineBuildError> {
    build_m1_founder_structures_inner(materials, PeptidoglycanCarrierContents::Unresolved)
}

fn build_m1_founder_structures_inner(
    materials: &OrganismMaterialState,
    pg_carrier: PeptidoglycanCarrierContents,
) -> Result<OrganismStructureState, M1FounderBaselineBuildError> {
    let membrane_entries = membrane_material_entries()?;
    let membrane = StructureState::new(
        StructureId::new("structure:cytoplasmic-membrane").expect("static structure ID"),
        StructureKind::CytoplasmicMembrane,
        1,
        StructureComposition::Present(membrane_entries),
        StructuralIntegrity::Intact,
        StructuralFunction::Functional,
    )?
    .with_architecture(StructureArchitecture::CytoplasmicMembraneBilayer)?
    .with_surface_regions(vec![StructureSurfaceRegionState::new(
        "surface:whole",
        StructuralIntegrity::Intact,
        StructuralFunction::Functional,
    )?])?;

    let pg_entries = peptidoglycan_material_entries()?;
    let pg = StructureState::new(
        StructureId::new("structure:peptidoglycan-sacculus").expect("static structure ID"),
        StructureKind::PeptidoglycanSacculus,
        1,
        StructureComposition::Present(pg_entries.clone()),
        StructuralIntegrity::Intact,
        StructuralFunction::Functional,
    )?
    .with_architecture(StructureArchitecture::PeptidoglycanSacculusShell)?
    .with_surface_regions(vec![StructureSurfaceRegionState::new(
        "surface:whole",
        StructuralIntegrity::Intact,
        StructuralFunction::Functional,
    )?])?
    .with_regional_material_allocations(vec![
        StructureRegionMaterialAllocation::new("surface:whole", pg_entries)?,
    ])?;

    let mreb = StructureState::new(
        StructureId::new("structure:mreb-cortical-assembly").expect("static structure ID"),
        StructureKind::InternalAssembly,
        1,
        mreb_assembly_composition(),
        StructuralIntegrity::Intact,
        StructuralFunction::Functional,
    )?
    .with_architecture(StructureArchitecture::MreBLikeCorticalFilamentNetwork)?;

    Ok(OrganismStructureState::new(
        OrganismStructureContents::Present(vec![membrane, pg, mreb]),
        pg_carrier,
        materials,
    )?)
}

/// Construct the approved analytic capsule geometry bound to an exact profile
/// version. The surface region ID matches the membrane and PG owner records.
pub fn m1_founder_body_geometry(
    profile_id: ProfileId,
    profile_version: u32,
) -> Result<OrganismBodyGeometry, M1FounderBaselineBuildError> {
    Ok(OrganismBodyGeometry::new(
        profile_id,
        profile_version,
        GeometryStatus::Approved,
        BodyShape::Capsule {
            total_length_metres: M1_FOUNDER_CAPSULE_LENGTH_METRES,
            diameter_metres: M1_FOUNDER_CAPSULE_DIAMETER_METRES,
        },
        vec![SurfaceCoordinateRegion::new(
            "surface:whole", 0.0, 1.0, 0.0, 1.0,
        )?],
    )?)
}

/// Provisional whole-cell E. coli UndP/UndPP carrier estimate used as a
/// reference extrapolation for the synthetic founder; applicability remains open. The T0 initialization convention starts the complete
/// carrier pool in the available state; engaged and recycling states begin at
/// zero because no PG synthesis transaction is active at the initial tick.
/// The coarse-grained identity does not distinguish phosphorylation state.
pub fn m1_founder_pg_carrier_pool(
) -> Result<PeptidoglycanCarrierContents, M1FounderBaselineBuildError> {
    Ok(PeptidoglycanCarrierContents::Present(PeptidoglycanCarrierPool::new(
        MaterialDefinitionId::new(M1_FOUNDER_PG_CARRIER_ID).expect("static material ID"),
        1,
        MaterialQuantity::Count(M1_FOUNDER_PG_CARRIER_COUNT),
        MaterialQuantity::Count(0),
        MaterialQuantity::Count(0),
    )?))
}

/// Three finite membrane lipid-family allocations. Counts represent
/// coarse-grained lipid molecule-equivalents, not exact acyl-chain species.
pub fn membrane_material_entries(
) -> Result<Vec<MaterialInventoryEntry>, MaterialDefinitionError> {
    Ok(vec![
        count_entry(M1_FOUNDER_MEMBRANE_PE_ID, M1_FOUNDER_MEMBRANE_PE_LIPID_COUNT)?,
        count_entry(M1_FOUNDER_MEMBRANE_PG_ID, M1_FOUNDER_MEMBRANE_PG_LIPID_COUNT)?,
        count_entry(M1_FOUNDER_MEMBRANE_CL_ID, M1_FOUNDER_MEMBRANE_CL_LIPID_COUNT)?,
    ])
}

/// Finite geometry-scaled sacculus amount in repeat-unit equivalents. It does
/// not resolve crosslinks, stem variants or glycan strand organization.
pub fn peptidoglycan_material_entries(
) -> Result<Vec<MaterialInventoryEntry>, MaterialDefinitionError> {
    Ok(vec![count_entry(
        M1_FOUNDER_PG_REPEAT_UNIT_ID,
        M1_FOUNDER_PG_REPEAT_UNIT_COUNT,
    )?])
}

/// The approved MReB-like architecture has no evidenced scaffold quantity or
/// metric organization yet. The ~17,000 molecule reference is total cellular
/// abundance, not scaffold stock. Composition-dependent operations and founder
/// structural readiness must remain blocked.
pub fn mreb_assembly_composition() -> StructureComposition {
    StructureComposition::Unresolved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn founder_structure_builder_uses_the_finite_baseline_and_exact_pg_partition() {
        use crate::{
            identity::ProfileId,
            organism::{
                AcquiredMaterialContents, AcquiredMaterialInventory, AtpReserve,
                InternalResourceType, OrganismResourceState, ResourcePoolContents,
                ResourcePoolState, StructureArchitecture,
            },
            quantity::AmountOfSubstanceMol,
        };

        let pools = InternalResourceType::ALL.into_iter()
            .map(|kind| ResourcePoolState::new(
                kind, ResourcePoolContents::ExplicitlyAbsent,
            ).unwrap())
            .collect();
        let resources = OrganismResourceState::new(
            pools,
            AtpReserve::new(AmountOfSubstanceMol::new(0.0).unwrap()),
        ).unwrap();
        let materials = OrganismMaterialState::new(
            resources,
            AcquiredMaterialInventory::new(AcquiredMaterialContents::ExplicitlyAbsent).unwrap(),
        ).unwrap();

        let carrier = m1_founder_pg_carrier_pool().unwrap();
        let PeptidoglycanCarrierContents::Present(carrier_pool) = &carrier else {
            panic!("T0 carrier baseline is present");
        };
        assert_eq!(carrier_pool.available(), MaterialQuantity::Count(M1_FOUNDER_PG_CARRIER_COUNT));
        assert_eq!(carrier_pool.engaged(), MaterialQuantity::Count(0));
        assert_eq!(carrier_pool.recovery_recycling(), MaterialQuantity::Count(0));
        assert!(matches!(
            build_m1_founder_structures_with_pg_carrier(
                &materials, PeptidoglycanCarrierContents::Unresolved,
            ),
            Err(M1FounderBaselineBuildError::PgCarrierUnresolved),
        ));
        let strict_structures = build_m1_founder_structures_with_pg_carrier(
            &materials, carrier,
        ).unwrap();
        assert!(matches!(
            strict_structures.pg_carrier(),
            PeptidoglycanCarrierContents::Present(pool)
                if pool.total().unwrap() == MaterialQuantity::Count(M1_FOUNDER_PG_CARRIER_COUNT)
        ));
        let OrganismStructureContents::Present(strict_records) = strict_structures.structures() else {
            panic!("strict T0 structure records are present");
        };
        assert!(matches!(strict_records[2].composition(), StructureComposition::Unresolved));
        assert!(!strict_structures.is_locally_resolved());

        let structures = build_m1_founder_structures(&materials).unwrap();
        let OrganismStructureContents::Present(structures) = structures.structures() else {
            panic!("baseline structures are explicitly present");
        };
        assert_eq!(structures.len(), 3);
        assert_eq!(structures[0].architecture(), Some(StructureArchitecture::CytoplasmicMembraneBilayer));
        assert_eq!(structures[1].architecture(), Some(StructureArchitecture::PeptidoglycanSacculusShell));
        assert_eq!(structures[2].architecture(), Some(StructureArchitecture::MreBLikeCorticalFilamentNetwork));
        assert_eq!(structures[1].regional_material_allocations().unwrap().len(), 1);
        assert_eq!(
            structures[1].regional_material_allocations().unwrap()[0].materials()[0].quantity(),
            MaterialQuantity::Count(M1_FOUNDER_PG_REPEAT_UNIT_COUNT),
        );

        let geometry = m1_founder_body_geometry(
            ProfileId::new("profile:m1-founder-baseline").unwrap(), 1,
        ).unwrap();
        assert_eq!(geometry.status(), GeometryStatus::Approved);
        assert_eq!(geometry.surface_regions().len(), 1);
        assert!((geometry.volume_cubic_metres() - M1_FOUNDER_VOLUME_CUBIC_METRES).abs() < 1.0e-30);
        assert!(matches!(
            structures[1].composition(),
            StructureComposition::Present(entries)
                if entries[0].quantity() == MaterialQuantity::Count(M1_FOUNDER_PG_REPEAT_UNIT_COUNT)
        ));
    }

    #[test]
    fn structural_baseline_has_finite_nonduplicated_material_owners() {
        let membrane = membrane_material_entries().unwrap();
        assert_eq!(membrane.len(), 3);
        assert_eq!(
            membrane.iter().map(|entry| match entry.quantity() {
                MaterialQuantity::Count(value) => value,
                _ => panic!("membrane baseline uses molecule-equivalent counts"),
            }).sum::<u64>(),
            16_755_160,
        );
        assert_eq!(
            peptidoglycan_material_entries().unwrap()[0].quantity(),
            MaterialQuantity::Count(2_010_619),
        );
        assert!(matches!(mreb_assembly_composition(), StructureComposition::Unresolved));
        let all = membrane.into_iter()
            .chain(peptidoglycan_material_entries().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(all.len(), 4);
        assert!(!all.iter().any(|entry| entry.material_id().as_str() == M1_FOUNDER_MREB_ID));
        for (index, entry) in all.iter().enumerate() {
            assert!(!all[..index].iter().any(|prior|
                prior.material_id() == entry.material_id()
                    && prior.material_version() == entry.material_version()
            ));
        }
    }
}
