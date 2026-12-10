//! Canonical material definitions required by the initial M1 reference field.
//!
//! The initial M1 world contains L-aspartate. Its exact chemical identity is
//! already registered as the first participant of the curated LysC reaction.
//! This module admits that production species definition (and the other exact
//! LysC participant identities) into a caller-versioned immutable catalog.
//! The catalog version is deliberately supplied by the caller: this factory
//! does not invent a persistent catalog revision or imply that ATP/ADP are
//! present in the initial environment.

use crate::{
    identity::CatalogVersionId,
    material::{MaterialCatalog, MaterialCatalogError},
    pg_chemistry::dap_lys_c_chemical_species,
};

/// Build the M1 reference material catalog using the canonical, version-1
/// ChEBI identities for L-aspartate, ATP, 4-phospho-L-aspartate and ADP.
///
/// The caller must provide the catalog revision that will be pinned by the
/// environment configuration and run. Every material definition is version
/// 1; changing a definition requires a new material version and catalog
/// revision. Catalog membership does not imply inventory presence.
pub fn build_m1_reference_material_catalog(
    catalog_version_id: CatalogVersionId,
) -> Result<MaterialCatalog, MaterialCatalogError> {
    let definitions = dap_lys_c_chemical_species()
        .into_iter()
        .map(|species| species.material().clone())
        .collect();

    MaterialCatalog::new(catalog_version_id, definitions, Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::MaterialComposition;

    #[test]
    fn catalog_contains_exact_versioned_lys_c_participants() {
        let catalog = build_m1_reference_material_catalog(
            CatalogVersionId::new("test:m1-reference-catalog-v1").unwrap(),
        ).unwrap();

        assert_eq!(catalog.version_id().as_str(), "test:m1-reference-catalog-v1");
        assert_eq!(catalog.definitions().len(), 4);

        let expected = [
            ("29991", "material:chebi-29991-l-aspartate", "C4H6NO4", -1),
            ("30616", "material:chebi-30616-atp", "C10H12N5O13P3", -4),
            ("57535", "material:chebi-57535-4-phospho-l-aspartate", "C4H6NO7P", -2),
            ("456216", "material:chebi-456216-adp", "C10H12N5O10P2", -3),
        ];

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
    }
}
