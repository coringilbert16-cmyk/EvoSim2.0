//! Evidence-bounded T0 structural quantities for the first M1 founder.
//!
//! Counts are explicit coarse-grained molecule/repeat-unit equivalents. They
//! do not imply unresolved acyl-chain identities, PG crosslink topology or
//! MreB polymerized fraction. See docs/M1-FOUNDER-T0-STRUCTURAL-BASELINE.md.

use crate::{
    identity::MaterialDefinitionId,
    material::{MaterialDefinitionError, MaterialInventoryEntry},
    quantity::MaterialQuantity,
};

pub const M1_FOUNDER_CAPSULE_LENGTH_METRES: f64 = 2.0e-6;
pub const M1_FOUNDER_CAPSULE_DIAMETER_METRES: f64 = 0.8e-6;
pub const M1_FOUNDER_SURFACE_AREA_SQUARE_METRES: f64 = 5.026_548_245_743_669e-12;
pub const M1_FOUNDER_VOLUME_CUBIC_METRES: f64 = 8.712_676_813_284_27e-19;

pub const M1_FOUNDER_MEMBRANE_PE_LIPID_COUNT: u64 = 12_566_370;
pub const M1_FOUNDER_MEMBRANE_PG_LIPID_COUNT: u64 = 3_351_032;
pub const M1_FOUNDER_MEMBRANE_CL_LIPID_COUNT: u64 = 837_758;
pub const M1_FOUNDER_PG_REPEAT_UNIT_COUNT: u64 = 2_010_619;

/// Low-end working allocation from published whole-cell MreB abundance
/// estimates. The assumption that this full count belongs to the cortical
/// assembly is provisional and is not a measured polymerized fraction.
pub const M1_FOUNDER_MREB_MOLECULE_COUNT: u64 = 8_000;

pub const M1_FOUNDER_MEMBRANE_PE_ID: &str = "material:cg-phosphatidylethanolamine";
pub const M1_FOUNDER_MEMBRANE_PG_ID: &str = "material:cg-phosphatidylglycerol";
pub const M1_FOUNDER_MEMBRANE_CL_ID: &str = "material:cg-cardiolipin";
pub const M1_FOUNDER_PG_REPEAT_UNIT_ID: &str = "material:cg-peptidoglycan-repeat-unit";
pub const M1_FOUNDER_MREB_ID: &str = "material:ecoli-k12-mreb-protein";

fn count_entry(id: &str, count: u64) -> Result<MaterialInventoryEntry, MaterialDefinitionError> {
    MaterialInventoryEntry::new(
        MaterialDefinitionId::new(id).expect("static material IDs are non-empty"),
        1,
        MaterialQuantity::Count(count),
    )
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

/// Finite MreB molecular count assigned to the initial cortical-assembly
/// model. Its polymerized fraction and organization remain uncertain.
pub fn mreb_assembly_material_entries(
) -> Result<Vec<MaterialInventoryEntry>, MaterialDefinitionError> {
    Ok(vec![count_entry(
        M1_FOUNDER_MREB_ID,
        M1_FOUNDER_MREB_MOLECULE_COUNT,
    )?])
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(
            mreb_assembly_material_entries().unwrap()[0].quantity(),
            MaterialQuantity::Count(8_000),
        );
        let all = membrane.into_iter()
            .chain(peptidoglycan_material_entries().unwrap())
            .chain(mreb_assembly_material_entries().unwrap())
            .collect::<Vec<_>>();
        for (index, entry) in all.iter().enumerate() {
            assert!(!all[..index].iter().any(|prior|
                prior.material_id() == entry.material_id()
                    && prior.material_version() == entry.material_version()
            ));
        }
    }
}
