//! Canonical, version-pinned material definitions for the M1 reference profile.
//!
//! This factory composes the existing Glm, glucose, common-spine, oxPPP,
//! succinylase and catalytic-cofactor definitions. Catalog membership records
//! chemical identity only; it never implies environmental or intracellular
//! inventory, source accessibility, transporter capability or route activity.
//! The caller supplies the final catalog revision pinned by the configuration/run.

pub mod mreb_reference;

use crate::{
    identity::{CatalogVersionId, MaterialDefinitionId},
    material::{ChemicalComposition, MaterialCatalog, MaterialCatalogError, MaterialComposition, MaterialDefinition},
    pg_chemistry::{
        extend_material_catalog_with_dap_asd_dapa_dapb,
        extend_material_catalog_with_dap_c_plp_candidate,
        extend_material_catalog_with_dap_e_zinc_candidate,
        extend_material_catalog_with_dap_lys_c,
        extend_material_catalog_with_dap_lys_c_magnesium_candidate,
        extend_material_catalog_with_dap_succinylase,
        extend_material_catalog_with_glucokinase,
        extend_material_catalog_with_meso_dap,
        extend_material_catalog_with_oxppp,
        glm_material_catalog,
    },
};

/// Build the caller-versioned M1 material identity catalog for chemistry
/// components currently represented by production definitions.
///
/// This composes Glm, glucose phosphorylation, oxPPP, the DAP common spine,
/// the mDAP succinylase route, retained cofactor candidates, and the
/// profile-scoped E. coli K-12 MreB reference protein identity. It is not the
/// complete D6/peptidoglycan catalog: MurA/B, MurC-F, the full
/// UDP-MurNAc-pentapeptide chain, undecaprenyl carrier, lipid I/II and envelope
/// assembly/turnover identities remain outside this factory. Catalog
/// membership never implies an environmental or intracellular inventory,
/// source accessibility, transporter capability or route activity.
pub fn build_m1_reference_material_catalog(
    catalog_version_id: CatalogVersionId,
) -> Result<MaterialCatalog, MaterialCatalogError> {
    let glm = glm_material_catalog()?;
    let lysc = extend_material_catalog_with_dap_lys_c(&glm, catalog_version_id.clone())?;
    let magnesium = extend_material_catalog_with_dap_lys_c_magnesium_candidate(
        &lysc, catalog_version_id.clone(),
    )?;
    let common_spine = extend_material_catalog_with_dap_asd_dapa_dapb(
        &magnesium, catalog_version_id.clone(),
    )?;
    let oxppp = extend_material_catalog_with_oxppp(&common_spine, catalog_version_id.clone())?;
    let glucose = extend_material_catalog_with_glucokinase(&oxppp, catalog_version_id.clone())?;
    let meso_dap = extend_material_catalog_with_meso_dap(&glucose, catalog_version_id.clone())?;
    let succinylase = extend_material_catalog_with_dap_succinylase(
        &meso_dap, catalog_version_id.clone(),
    )?;
    let plp = extend_material_catalog_with_dap_c_plp_candidate(
        &succinylase, catalog_version_id.clone(),
    )?;
    let base = extend_material_catalog_with_dap_e_zinc_candidate(&plp, catalog_version_id.clone())?;

    // This single-protein reference identity is used as a coarse-grained
    // MReB-like subunit comparator for the provisional synthetic M1 scaffold.
    // It is not a whole-organism template or an assertion of exact M1 sequence.
    // The provisional scaffold count/range and transfer limits are documented
    // in m1_founder_baseline.rs and BCC206. No soluble MReB pool is seeded.
    let mreb = MaterialDefinition::new(
        MaterialDefinitionId::new("material:ecoli-k12-mreb-protein").unwrap(),
        1,
        "E. coli K-12 MreB protein (reference identity)",
    ).unwrap().with_composition(MaterialComposition::ChemicallyDefined(
        ChemicalComposition::new(
            "E. coli K-12 MreB; 347 amino acids; molecular mass 36,958 Da;              profile-scoped protein identity; see BCC206 for evidence and limits",
            None,
        ).unwrap(),
    ));
    let mut definitions = base.definitions().to_vec();
    definitions.push(mreb);

    // Explicit coarse-grained founder inventory tokens. Their Count basis is
    // a molecule/repeat-unit equivalent, not an exact molecular species.
    // Molecular-species detail remains unresolved in the T0 baseline document.
    for (id, name) in [
        (
            "material:cg-phosphatidylethanolamine",
            "Coarse-grained phosphatidylethanolamine lipid-family equivalent",
        ),
        (
            "material:cg-phosphatidylglycerol",
            "Coarse-grained phosphatidylglycerol lipid-family equivalent",
        ),
        (
            "material:cg-other-membrane-lipid-family",
            "Coarse-grained other membrane lipid-family equivalent (unresolved species aggregate)",
        ),
        (
            "material:cg-cardiolipin",
            "Coarse-grained cardiolipin lipid-family equivalent",
        ),
        (
            "material:cg-peptidoglycan-repeat-unit",
            "Coarse-grained peptidoglycan disaccharide-peptide repeat-unit equivalent",
        ),
        (
            "material:cg-undecaprenyl-carrier",
            "Coarse-grained undecaprenyl phosphate/pyrophosphate carrier equivalent",
        ),
    ] {
        definitions.push(MaterialDefinition::new(
            MaterialDefinitionId::new(id).unwrap(),
            1,
            name,
        ).unwrap());
    }

    MaterialCatalog::new(
        catalog_version_id,
        definitions,
        base.density_properties().to_vec(),
    )?.with_failure_strength_properties(base.failure_strength_properties().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_contains_exact_versioned_m1_source_and_route_identities() {
        let catalog = build_m1_reference_material_catalog(
            CatalogVersionId::new("test:m1-reference-catalog-v1").unwrap(),
        ).unwrap();

        assert_eq!(catalog.version_id().as_str(), "test:m1-reference-catalog-v1");
        assert!(catalog.definitions().len() >= 36);

        let expected = [
            ("29991", "material:chebi-29991-l-aspartate", "C4H6NO4", -1),
            ("30616", "material:chebi-30616-atp", "C10H12N5O13P3", -4),
            ("57535", "material:chebi-57535-4-phospho-l-aspartate", "C4H6NO7P", -2),
            ("456216", "material:chebi-456216-adp", "C10H12N5O10P2", -3),
        ];

        for id in [
            "material:glucose",
            "material:chebi-58359-l-glutamine",
            "material:chebi-29985-l-glutamate",
            "material:chebi-43474-phosphate",
            "material:chebi-57783-nadph",
            "material:chebi-15361-pyruvate",
            "material:chebi-57292-succinyl-coa",
            "material:chebi-18420-magnesium-2-plus",
            "material:chebi-597326-pyridoxal-5-phosphate-2-minus",
            "material:chebi-29105-zinc-2-plus",
        ] {
            let definition = catalog.definitions().iter()
                .find(|entry| entry.id().as_str() == id)
                .unwrap_or_else(|| panic!("M1 identity catalog is missing {id}"));
            assert_eq!(definition.version(), 1);
        }

        for (chebi, material_id, formula, charge) in expected {
            let definition = catalog.definitions().iter()
                .find(|entry| entry.id().as_str() == material_id)
                .expect("canonical LysC material is admitted");
            assert_eq!(definition.version(), 1);
            let Some(MaterialComposition::ChemicallyDefined(composition)) = definition.composition() else {
                panic!("LysC participant must have a chemical composition");
            };
            let identity = composition.identity();
            assert!(identity.contains(&format!("ChEBI:{chebi}")));
            assert!(identity.contains(&format!("formula={formula}")));
            assert!(identity.contains(&format!("formal_charge={charge}")));
        }

        let mreb = catalog.definitions().iter()
            .find(|entry| entry.id().as_str() == "material:ecoli-k12-mreb-protein")
            .expect("profile-scoped MreB protein identity is admitted");
        assert_eq!(mreb.version(), 1);
        let Some(MaterialComposition::ChemicallyDefined(composition)) = mreb.composition() else {
            panic!("MreB protein must retain its chemical identity");
        };
        assert!(composition.identity().contains("347 amino acids"));
        assert!(composition.identity().contains("36,958 Da"));

        for id in [
            "material:cg-phosphatidylethanolamine",
            "material:cg-phosphatidylglycerol",
            "material:cg-other-membrane-lipid-family",
            "material:cg-cardiolipin",
            "material:cg-peptidoglycan-repeat-unit",
            "material:cg-undecaprenyl-carrier",
        ] {
            let definition = catalog.definitions().iter()
                .find(|entry| entry.id().as_str() == id)
                .unwrap_or_else(|| panic!("coarse-grained founder identity {id} is admitted"));
            assert_eq!(definition.version(), 1);
            assert!(definition.composition().is_none());
        }
    }

    #[test]
    fn caller_controls_catalog_revision_without_latest_version_fallback() {
        let catalog = build_m1_reference_material_catalog(
            CatalogVersionId::new("catalog:m1-reference:2026-12-10").unwrap(),
        ).unwrap();
        let aspartate = catalog.definitions().iter()
            .find(|entry| entry.id().as_str() == "material:chebi-29991-l-aspartate")
            .unwrap();
        assert_eq!(aspartate.version(), 1);
        assert_eq!(catalog.version_id().as_str(), "catalog:m1-reference:2026-12-10");
        let mreb = catalog.definitions().iter()
            .find(|entry| entry.id().as_str() == "material:ecoli-k12-mreb-protein")
            .unwrap();
        assert_eq!(mreb.version(), 1);
    }
}
