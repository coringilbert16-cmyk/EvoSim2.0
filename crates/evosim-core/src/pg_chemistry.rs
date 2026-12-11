//! Source-pinned chemical species for the Glm UDP-GlcNAc precursor route.
//!
//! These are production material identities, not test-fixture aliases. Each
//! species pins a ChEBI identity, elemental formula, formal charge and
//! stereochemical name where applicable. The formula is also represented in
//! the ordinary MaterialDefinition composition so shared constituent
//! accounting can resolve atoms. This module does not choose pH-dependent
//! distributions, invent kinetic laws, or make the reactions executable.
//!
//! Evidence: Rhea reactions 13238, 23424, 13725 and 13509; species identities
//! and formula/charge conventions are recorded in
//! docs/research/M1-PG-CHEMICAL-IDENTITY-REGISTER.md.

use crate::{
    identity::{CatalogVersionId, MaterialDefinitionId},
    material::{
        ChemicalComposition, ElementalStoichiometricAmount, MaterialCatalog,
        MaterialCatalogError, MaterialComposition, MaterialDefinition,
    },
};

#[derive(Debug, Clone, PartialEq)]
pub struct GlmChemicalSpecies {
    material: MaterialDefinition,
    chebi_id: &'static str,
    formula: &'static str,
    formal_charge: i8,
}

impl GlmChemicalSpecies {
    pub fn material(&self) -> &MaterialDefinition { &self.material }
    pub const fn chebi_id(&self) -> &'static str { self.chebi_id }
    pub const fn formula(&self) -> &'static str { self.formula }
    pub const fn formal_charge(&self) -> i8 { self.formal_charge }
}

fn species(
    material_id: &'static str,
    display_name: &'static str,
    chebi_id: &'static str,
    formula: &'static str,
    formal_charge: i8,
    elements: &[(&'static str, f64)],
) -> GlmChemicalSpecies {
    let elemental_stoichiometry = elements.iter()
        .map(|(symbol, amount)| ElementalStoichiometricAmount::new(*symbol, *amount)
            .expect("static Glm elemental formula is valid"))
        .collect();
    let identity = format!(
        "ChEBI:{chebi_id}; formula={formula}; formal_charge={formal_charge}"
    );
    let composition = ChemicalComposition::new(identity, Some(elemental_stoichiometry))
        .expect("static Glm chemical identity is valid");
    let material = MaterialDefinition::new(
        MaterialDefinitionId::new(material_id).expect("static material ID is valid"),
        1,
        display_name,
    ).expect("static material definition is valid")
        .with_composition(MaterialComposition::ChemicallyDefined(composition));
    GlmChemicalSpecies { material, chebi_id, formula, formal_charge }
}

/// Exact participant species for GlmS, GlmM and the two GlmU activities.
/// The selected ChEBI entries are the ionic participants in the curated Rhea
/// reaction equations; they are not asserted to be the only species present
/// at every intracellular pH.
pub fn glm_chemical_species() -> Vec<GlmChemicalSpecies> {
    vec![
        species("material:chebi-61527-d-fructose-6-phosphate", "D-fructose-6-phosphate", "61527", "C6H11O9P", -2,
            &[("C",6.0),("H",11.0),("O",9.0),("P",1.0)]),
        species("material:chebi-58359-l-glutamine", "L-glutamine", "58359", "C5H10N2O3", 0,
            &[("C",5.0),("H",10.0),("N",2.0),("O",3.0)]),
        species("material:chebi-58725-d-glucosamine-6-phosphate", "D-glucosamine-6-phosphate", "58725", "C6H13NO8P", -1,
            &[("C",6.0),("H",13.0),("N",1.0),("O",8.0),("P",1.0)]),
        species("material:chebi-29985-l-glutamate", "L-glutamate", "29985", "C5H8NO4", -1,
            &[("C",5.0),("H",8.0),("N",1.0),("O",4.0)]),
        species("material:chebi-58516-alpha-d-glucosamine-1-phosphate", "alpha-D-glucosamine-1-phosphate", "58516", "C6H13NO8P", -1,
            &[("C",6.0),("H",13.0),("N",1.0),("O",8.0),("P",1.0)]),
        species("material:chebi-57288-acetyl-coa", "acetyl-CoA", "57288", "C23H34N7O17P3S", -4,
            &[("C",23.0),("H",34.0),("N",7.0),("O",17.0),("P",3.0),("S",1.0)]),
        species("material:chebi-57776-n-acetyl-alpha-d-glucosamine-1-phosphate", "N-acetyl-alpha-D-glucosamine-1-phosphate", "57776", "C8H14NO9P", -2,
            &[("C",8.0),("H",14.0),("N",1.0),("O",9.0),("P",1.0)]),
        species("material:chebi-57287-coa", "CoA", "57287", "C21H32N7O16P3S", -4,
            &[("C",21.0),("H",32.0),("N",7.0),("O",16.0),("P",3.0),("S",1.0)]),
        species("material:chebi-15378-proton", "proton", "15378", "H", 1,
            &[("H",1.0)]),
        species("material:chebi-46398-utp", "uridine triphosphate", "46398", "C9H11N2O15P3", -4,
            &[("C",9.0),("H",11.0),("N",2.0),("O",15.0),("P",3.0)]),
        species("material:chebi-57705-udp-n-acetyl-alpha-d-glucosamine", "UDP-N-acetyl-alpha-D-glucosamine", "57705", "C17H25N3O17P2", -2,
            &[("C",17.0),("H",25.0),("N",3.0),("O",17.0),("P",2.0)]),
        species("material:chebi-33019-diphosphate", "diphosphate", "33019", "HO7P2", -3,
            &[("H",1.0),("O",7.0),("P",2.0)]),
    ]
}

/// Build an immutable catalog containing only the exact Glm-route species.
/// A caller composes this catalog with the rest of its run-pinned production
/// catalog; no implicit merge or version fallback occurs here.
pub fn glm_material_catalog() -> Result<MaterialCatalog, MaterialCatalogError> {
    let definitions = glm_chemical_species().into_iter()
        .map(|species| species.material)
        .collect();
    MaterialCatalog::new(
        CatalogVersionId::new("catalog:glm-udp-glcnac-species-v1")
            .expect("static catalog ID is valid"),
        definitions,
        Vec::new(),
    )
}

/// Extend an existing production catalog without mutating it or silently
/// replacing an existing identity. The caller supplies a new catalog version
/// so the combined catalog is explicitly pinned by the run configuration.
pub fn extend_material_catalog_with_glm_species(
    base: &MaterialCatalog,
    combined_version: CatalogVersionId,
) -> Result<MaterialCatalog, MaterialCatalogError> {
    let mut definitions = base.definitions().to_vec();
    definitions.extend(glm_chemical_species().into_iter().map(|species| species.material));
    MaterialCatalog::new(combined_version, definitions, base.density_properties().to_vec())
}

// Exact candidate mDAP species for the first profile's MurE substrate.
    // The meso-2,6-diaminopimelic-acid dizwitterion (ChEBI:57791; PubChem
    // CID 1549101) has formula C7H14N2O4 and net formal charge 0. PubChem/
    // ChEBI identifies it as the major species at pH 7.3. This pins a
    // chemically exact candidate, not the profile pH or a biosynthetic route.
    // Evidence: docs/research/M1-PG-CHEMICAL-IDENTITY-REGISTER.md.

#[derive(Debug, Clone, PartialEq)]
pub struct MesoDapChemicalSpecies {
    material: MaterialDefinition,
    chebi_id: &'static str,
    pubchem_cid: &'static str,
    formula: &'static str,
    formal_charge: i8,
}

impl MesoDapChemicalSpecies {
    pub fn material(&self) -> &MaterialDefinition { &self.material }
    pub const fn chebi_id(&self) -> &'static str { self.chebi_id }
    pub const fn pubchem_cid(&self) -> &'static str { self.pubchem_cid }
    pub const fn formula(&self) -> &'static str { self.formula }
    pub const fn formal_charge(&self) -> i8 { self.formal_charge }
}

/// The candidate meso-DAP dizwitterion, distinct from LL-DAP and the
/// meso-DAP dianion. The identity is pinned; no profile pH, route or quantity is implied.
pub fn meso_dap_chemical_species() -> MesoDapChemicalSpecies {
    let elemental_stoichiometry = [
        ("C", 7.0), ("H", 14.0), ("N", 2.0), ("O", 4.0),
    ].into_iter()
        .map(|(symbol, amount)| ElementalStoichiometricAmount::new(symbol, amount)
            .expect("static mDAP elemental formula is valid"))
        .collect();
    let composition = ChemicalComposition::new(
        "ChEBI:57791; PubChem CID 1549101; IUPAC=(2S,6R)-2,6-bis(azaniumyl)heptanedioate; formula=C7H14N2O4; formal_charge=0; InChIKey=GMKMEZVLHJARHF-SYDPRGILSA-N; species=meso-2,6-diaminopimelic-acid-dizwitterion",
        Some(elemental_stoichiometry),
    ).expect("static mDAP chemical identity is valid");
    let material = MaterialDefinition::new(
        MaterialDefinitionId::new("material:chebi-57791-meso-dap-dizwitterion")
            .expect("static mDAP material ID is valid"),
        1,
        "meso-2,6-diaminopimelate dizwitterion",
    ).expect("static mDAP material definition is valid")
        .with_composition(MaterialComposition::ChemicallyDefined(composition));
    MesoDapChemicalSpecies {
        material,
        chebi_id: "57791",
        pubchem_cid: "1549101",
        formula: "C7H14N2O4",
        formal_charge: 0,
    }
}

/// Extend a run-pinned production catalog with the exact mDAP species.
/// The caller supplies the new catalog version; existing catalogs are not
/// mutated and duplicate identities are rejected.
pub fn extend_material_catalog_with_meso_dap(
    base: &MaterialCatalog,
    combined_version: CatalogVersionId,
) -> Result<MaterialCatalog, MaterialCatalogError> {
    let mut definitions = base.definitions().to_vec();
    definitions.push(meso_dap_chemical_species().material);
    MaterialCatalog::new(combined_version, definitions, base.density_properties().to_vec())
}


/// Exact ChEBI participant identities for the first common-spine reaction,
/// aspartate kinase (LysC / RHEA:23776). These are canonical curated reaction
/// species, not a claim about the full pH-dependent distribution in the cell.
#[derive(Debug, Clone, PartialEq)]
pub struct DapCommonSpineChemicalSpecies {
    material: MaterialDefinition,
    chebi_id: &'static str,
    formula: &'static str,
    formal_charge: i8,
}

impl DapCommonSpineChemicalSpecies {
    pub fn material(&self) -> &MaterialDefinition { &self.material }
    pub const fn chebi_id(&self) -> &'static str { self.chebi_id }
    pub const fn formula(&self) -> &'static str { self.formula }
    pub const fn formal_charge(&self) -> i8 { self.formal_charge }
}

fn dap_common_spine_species(
    material_id: &'static str,
    display_name: &'static str,
    chebi_id: &'static str,
    formula: &'static str,
    formal_charge: i8,
    elements: &[(&'static str, f64)],
) -> DapCommonSpineChemicalSpecies {
    let elemental_stoichiometry = elements.iter()
        .map(|(symbol, amount)| ElementalStoichiometricAmount::new(*symbol, *amount)
            .expect("static DAP common-spine elemental formula is valid"))
        .collect();
    let identity = format!(
        "ChEBI:{chebi_id}; formula={formula}; formal_charge={formal_charge}"
    );
    let composition = ChemicalComposition::new(identity, Some(elemental_stoichiometry))
        .expect("static DAP common-spine chemical identity is valid");
    let material = MaterialDefinition::new(
        MaterialDefinitionId::new(material_id).expect("static material ID is valid"),
        1,
        display_name,
    ).expect("static material definition is valid")
        .with_composition(MaterialComposition::ChemicallyDefined(composition));
    DapCommonSpineChemicalSpecies { material, chebi_id, formula, formal_charge }
}

/// Exact participant set for LysC: L-aspartate + ATP → 4-phospho-L-aspartate + ADP.
/// Species and formula/charge values follow RHEA:23776.
pub fn dap_lys_c_chemical_species() -> Vec<DapCommonSpineChemicalSpecies> {
    vec![
        dap_common_spine_species(
            "material:chebi-29991-l-aspartate", "L-aspartate", "29991", "C4H6NO4", -1,
            &[("C",4.0),("H",6.0),("N",1.0),("O",4.0)],
        ),
        dap_common_spine_species(
            "material:chebi-30616-atp", "ATP", "30616", "C10H12N5O13P3", -4,
            &[("C",10.0),("H",12.0),("N",5.0),("O",13.0),("P",3.0)],
        ),
        dap_common_spine_species(
            "material:chebi-57535-4-phospho-l-aspartate", "4-phospho-L-aspartate", "57535", "C4H6NO7P", -2,
            &[("C",4.0),("H",6.0),("N",1.0),("O",7.0),("P",1.0)],
        ),
        dap_common_spine_species(
            "material:chebi-456216-adp", "ADP", "456216", "C10H12N5O10P2", -3,
            &[("C",10.0),("H",12.0),("N",5.0),("O",10.0),("P",2.0)],
        ),
    ]
}

/// Extend an existing run-pinned catalog with exact LysC participants.
pub fn extend_material_catalog_with_dap_lys_c(
    base: &MaterialCatalog,
    combined_version: CatalogVersionId,
) -> Result<MaterialCatalog, MaterialCatalogError> {
    let mut definitions = base.definitions().to_vec();
    definitions.extend(dap_lys_c_chemical_species().into_iter().map(|species| species.material));
    MaterialCatalog::new(combined_version, definitions, base.density_properties().to_vec())
}


/// Candidate exact catalytic-cofactor identity for the LysC/aspartokinase step.
/// This registers Mg2+ as a chemical species only; it does not select Mg2+ as
/// the profile cofactor, define a catalytic quantity, or add it as a net
/// stoichiometric reaction participant.
#[derive(Debug, Clone, PartialEq)]
pub struct DapLysCCatalyticCofactorCandidate {
    material: MaterialDefinition,
    chebi_id: &'static str,
    formula: &'static str,
    formal_charge: i8,
}

impl DapLysCCatalyticCofactorCandidate {
    pub fn material(&self) -> &MaterialDefinition { &self.material }
    pub const fn chebi_id(&self) -> &'static str { self.chebi_id }
    pub const fn formula(&self) -> &'static str { self.formula }
    pub const fn formal_charge(&self) -> i8 { self.formal_charge }
}

/// Exact Mg2+ identity (ChEBI:18420), retained as a candidate for the
/// MgATP-dependent LysC catalytic realization. The profile-level cofactor
/// choice and its available intracellular pool remain separate decisions.
pub fn dap_lys_c_magnesium_cofactor_candidate() -> DapLysCCatalyticCofactorCandidate {
    let composition = ChemicalComposition::new(
        "ChEBI:18420; formula=Mg; formal_charge=2",
        Some(vec![
            ElementalStoichiometricAmount::new("Mg", 1.0)
                .expect("static magnesium elemental formula is valid"),
        ]),
    ).expect("static magnesium chemical identity is valid");
    let material = MaterialDefinition::new(
        MaterialDefinitionId::new("material:chebi-18420-magnesium-2-plus")
            .expect("static magnesium material ID is valid"),
        1,
        "magnesium(2+) ion",
    ).expect("static magnesium material definition is valid")
        .with_composition(MaterialComposition::ChemicallyDefined(composition));
    DapLysCCatalyticCofactorCandidate {
        material, chebi_id: "18420", formula: "Mg", formal_charge: 2,
    }
}

/// Extend a run-pinned catalog with the exact Mg2+ candidate identity.
/// This does not declare it present in the environment or organism.
pub fn extend_material_catalog_with_dap_lys_c_magnesium_candidate(
    base: &MaterialCatalog,
    combined_version: CatalogVersionId,
) -> Result<MaterialCatalog, MaterialCatalogError> {
    let mut definitions = base.definitions().to_vec();
    definitions.push(dap_lys_c_magnesium_cofactor_candidate().material);
    MaterialCatalog::new(combined_version, definitions, base.density_properties().to_vec())
}



/// Exact additional participant identities for the Asd → DapA → DapB common-spine steps.
/// Proton is deliberately reused from the Glm catalog's existing ChEBI:15378 entry;
/// this extension does not create a second definition for the same material.
pub fn dap_asd_dapa_dapb_chemical_species() -> Vec<DapCommonSpineChemicalSpecies> {
    vec![
        dap_common_spine_species(
            "material:chebi-57783-nadph", "NADPH", "57783", "C21H26N7O17P3", -4,
            &[("C",21.0),("H",26.0),("N",7.0),("O",17.0),("P",3.0)],
        ),
        dap_common_spine_species(
            "material:chebi-537519-l-aspartate-4-semialdehyde",
            "L-aspartate 4-semialdehyde", "537519", "C4H7NO3", 0,
            &[("C",4.0),("H",7.0),("N",1.0),("O",3.0)],
        ),
        dap_common_spine_species(
            "material:chebi-43474-phosphate", "phosphate", "43474", "HO4P", -2,
            &[("H",1.0),("O",4.0),("P",1.0)],
        ),
        dap_common_spine_species(
            "material:chebi-58349-nadp-plus", "NADP+", "58349", "C21H25N7O17P3", -3,
            &[("C",21.0),("H",25.0),("N",7.0),("O",17.0),("P",3.0)],
        ),
        dap_common_spine_species(
            "material:chebi-15361-pyruvate", "pyruvate", "15361", "C3H3O3", -1,
            &[("C",3.0),("H",3.0),("O",3.0)],
        ),
        dap_common_spine_species(
            "material:chebi-67139-htpa", "(2S,4S)-4-hydroxy-2,3,4,5-tetrahydrodipicolinate",
            "67139", "C7H7NO5", -2,
            &[("C",7.0),("H",7.0),("N",1.0),("O",5.0)],
        ),
        dap_common_spine_species(
            "material:chebi-15377-water", "water", "15377", "H2O", 0,
            &[("H",2.0),("O",1.0)],
        ),
        dap_common_spine_species(
            "material:chebi-16845-s-tetrahydrodipicolinate",
            "(S)-2,3,4,5-tetrahydrodipicolinate", "16845", "C7H7NO4", -2,
            &[("C",7.0),("H",7.0),("N",1.0),("O",4.0)],
        ),
    ]
}

/// Extend a catalog that already contains the Glm and LysC participant identities.
/// The common proton definition is reused from the Glm catalog; all newly added
/// identities are version 1 and conflicting definitions are rejected.
pub fn extend_material_catalog_with_dap_asd_dapa_dapb(
    base: &MaterialCatalog,
    combined_version: CatalogVersionId,
) -> Result<MaterialCatalog, MaterialCatalogError> {
    let mut definitions = base.definitions().to_vec();
    definitions.extend(
        dap_asd_dapa_dapb_chemical_species().into_iter().map(|species| species.material),
    );
    MaterialCatalog::new(combined_version, definitions, base.density_properties().to_vec())
}



/// Exact additional participant identities for the selected oxidative pentose
/// phosphate route. NADP+, NADPH, water and proton are reused from the existing
/// DAP/Glm catalog; only the five pathway-specific species are added here.
pub fn oxppp_chemical_species() -> Vec<DapCommonSpineChemicalSpecies> {
    vec![
        dap_common_spine_species(
            "material:chebi-61548-d-glucose-6-phosphate", "D-glucose 6-phosphate",
            "61548", "C6H11O9P", -2,
            &[("C",6.0),("H",11.0),("O",9.0),("P",1.0)],
        ),
        dap_common_spine_species(
            "material:chebi-57955-6-phospho-d-glucono-1-5-lactone",
            "6-phospho-D-glucono-1,5-lactone", "57955", "C6H9O9P", -2,
            &[("C",6.0),("H",9.0),("O",9.0),("P",1.0)],
        ),
        dap_common_spine_species(
            "material:chebi-58759-6-phospho-d-gluconate",
            "6-phospho-D-gluconate", "58759", "C6H10O10P", -3,
            &[("C",6.0),("H",10.0),("O",10.0),("P",1.0)],
        ),
        dap_common_spine_species(
            "material:chebi-58121-d-ribulose-5-phosphate",
            "D-ribulose 5-phosphate", "58121", "C5H9O8P", -2,
            &[("C",5.0),("H",9.0),("O",8.0),("P",1.0)],
        ),
        dap_common_spine_species(
            "material:chebi-16526-carbon-dioxide", "carbon dioxide",
            "16526", "CO2", 0,
            &[("C",1.0),("O",2.0)],
        ),
    ]
}

/// Extend a catalog already containing the Glm, LysC and DAP common-spine
/// participants. Shared NADP(H), water and proton identities are not duplicated.
pub fn extend_material_catalog_with_oxppp(
    base: &MaterialCatalog,
    combined_version: CatalogVersionId,
) -> Result<MaterialCatalog, MaterialCatalogError> {
    let mut definitions = base.definitions().to_vec();
    definitions.extend(oxppp_chemical_species().into_iter().map(|species| species.material));
    MaterialCatalog::new(combined_version, definitions, base.density_properties().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_glm_species_have_exact_chemical_identity_and_formula() {
        let species = glm_chemical_species();
        assert_eq!(species.len(), 12);
        for entry in &species {
            assert_eq!(entry.material().version(), 1);
            let Some(MaterialComposition::ChemicallyDefined(composition)) =
                entry.material().composition() else {
                    panic!("Glm production species must be chemically defined");
                };
            assert!(composition.identity().contains(&format!("ChEBI:{}", entry.chebi_id())));
            assert!(composition.identity().contains(&format!("formula={}", entry.formula())));
            assert!(composition.identity().contains(&format!("formal_charge={}", entry.formal_charge())));
            let elements = composition.elemental_stoichiometry()
                .expect("production Glm species must carry elemental stoichiometry");
            assert!(!elements.is_empty());
        }
    }

    #[test]
    fn production_glm_catalog_resolves_every_exact_species_version() {
        let species = glm_chemical_species();
        let catalog = glm_material_catalog().expect("Glm catalog must be internally consistent");
        assert_eq!(catalog.definitions().len(), species.len());
        for entry in species {
            assert!(catalog.resolve_definition(entry.material().id(), 1).is_some());
            assert!(catalog.resolve_definition(entry.material().id(), 2).is_none());
        }
    }

    #[test]
    fn ionic_species_are_not_collapsed_into_neutral_parent_aliases() {
        let species = glm_chemical_species();
        let by_chebi = |id| species.iter().find(|entry| entry.chebi_id() == id).unwrap();
        assert_eq!(by_chebi("61527").formal_charge(), -2);
        assert_eq!(by_chebi("58725").formal_charge(), -1);
        assert_eq!(by_chebi("15378").formal_charge(), 1);
        assert_eq!(by_chebi("33019").formal_charge(), -3);
    }

    #[test]
    fn glm_species_extend_a_pinned_production_catalog_without_replacing_existing_entries() {
        let base = MaterialCatalog::new(
            CatalogVersionId::new("catalog:base").unwrap(),
            vec![MaterialDefinition::new(
                MaterialDefinitionId::new("material:existing").unwrap(), 1, "existing material",
            ).unwrap()],
            Vec::new(),
        ).unwrap();
        let combined = extend_material_catalog_with_glm_species(
            &base, CatalogVersionId::new("catalog:combined").unwrap(),
        ).unwrap();
        assert_eq!(base.definitions().len(), 1);
        assert_eq!(combined.definitions().len(), 13);
        assert!(combined.resolve_definition(
            &MaterialDefinitionId::new("material:existing").unwrap(), 1,
        ).is_some());
        assert!(combined.resolve_definition(
            &MaterialDefinitionId::new("material:chebi-57705-udp-n-acetyl-alpha-d-glucosamine").unwrap(), 1,
        ).is_some());
    }

    #[test]
    fn glm_catalog_extension_rejects_conflicting_material_identity() {
        let conflict = glm_chemical_species().into_iter().next().unwrap().material;
        let base = MaterialCatalog::new(
            CatalogVersionId::new("catalog:base-with-conflict").unwrap(),
            vec![conflict],
            Vec::new(),
        ).unwrap();
        let error = extend_material_catalog_with_glm_species(
            &base, CatalogVersionId::new("catalog:combined-conflict").unwrap(),
        ).unwrap_err();
        assert!(matches!(error, MaterialCatalogError::DuplicateDefinition { .. }));
    }


    #[test]
    fn candidate_meso_dap_species_pins_stereochemistry_formula_and_charge() {
            let species = meso_dap_chemical_species();
            assert_eq!(species.chebi_id(), "57791");
            assert_eq!(species.pubchem_cid(), "1549101");
            assert_eq!(species.formula(), "C7H14N2O4");
            assert_eq!(species.formal_charge(), 0);
            assert_eq!(species.material().id().as_str(), "material:chebi-57791-meso-dap-dizwitterion");
            assert_eq!(species.material().version(), 1);
            let Some(MaterialComposition::ChemicallyDefined(composition)) =
                species.material().composition() else {
                    panic!("mDAP must have a chemically defined identity");
                };
            assert!(composition.identity().contains("(2S,6R)"));
            assert!(composition.identity().contains("dizwitterion"));
            assert!(composition.identity().contains("GMKMEZVLHJARHF-SYDPRGILSA-N"));
            assert_eq!(
                composition.elemental_stoichiometry().unwrap().len(),
                4,
            );
        }

    #[test]
    fn meso_dap_catalog_extension_is_explicit_versioned_and_non_mutating() {
            let base = glm_material_catalog().unwrap();
            let combined = extend_material_catalog_with_meso_dap(
                &base,
                CatalogVersionId::new("catalog:glm-mdap-v1").unwrap(),
            ).unwrap();
            assert_eq!(base.definitions().len(), 12);
            assert_eq!(combined.definitions().len(), 13);
            assert!(combined.resolve_definition(
                &MaterialDefinitionId::new("material:chebi-57791-meso-dap-dizwitterion").unwrap(),
                1,
            ).is_some());
            assert!(combined.resolve_definition(
                &MaterialDefinitionId::new("material:chebi-57791-meso-dap-dizwitterion").unwrap(),
                2,
            ).is_none());
        }
    
        #[test]
    fn meso_dap_catalog_extension_rejects_duplicate_exact_identity() {
            let mdap = meso_dap_chemical_species().material;
            let base = MaterialCatalog::new(
                CatalogVersionId::new("catalog:base-with-mdap").unwrap(),
                vec![mdap],
                Vec::new(),
            ).unwrap();
            assert!(matches!(
                extend_material_catalog_with_meso_dap(
                    &base,
                    CatalogVersionId::new("catalog:duplicate-mdap").unwrap(),
                ),
                Err(MaterialCatalogError::DuplicateDefinition { .. }),
            ));
        }
    #[test]
    fn lys_c_participants_pin_exact_chemical_identity_and_balanced_formula() {
        let species = dap_lys_c_chemical_species();
        assert_eq!(species.len(), 4);
        let by_chebi = |id: &str| species.iter().find(|entry| entry.chebi_id() == id).unwrap();
        assert_eq!(by_chebi("29991").formal_charge(), -1);
        assert_eq!(by_chebi("30616").formal_charge(), -4);
        assert_eq!(by_chebi("57535").formal_charge(), -2);
        assert_eq!(by_chebi("456216").formal_charge(), -3);
        assert_eq!(by_chebi("29991").formula(), "C4H6NO4");
        assert_eq!(by_chebi("30616").formula(), "C10H12N5O13P3");
        assert_eq!(by_chebi("57535").formula(), "C4H6NO7P");
        assert_eq!(by_chebi("456216").formula(), "C10H12N5O10P2");
        for entry in &species {
            assert_eq!(entry.material().version(), 1);
            let Some(MaterialComposition::ChemicallyDefined(composition)) =
                entry.material().composition() else {
                    panic!("LysC participants must have chemically defined identities");
                };
            assert!(composition.identity().contains(&format!("ChEBI:{}", entry.chebi_id())));
            assert!(composition.identity().contains(&format!("formula={}", entry.formula())));
            assert!(composition.identity().contains(&format!("formal_charge={}", entry.formal_charge())));
        }
    }

    #[test]
    fn lys_c_catalog_extension_is_versioned_non_mutating_and_rejects_duplicates() {
        let base = glm_material_catalog().unwrap();
        let combined = extend_material_catalog_with_dap_lys_c(
            &base, CatalogVersionId::new("catalog:glm-dap-lys-c-v1").unwrap(),
        ).unwrap();
        assert_eq!(base.definitions().len(), 12);
        assert_eq!(combined.definitions().len(), 16);
        assert!(combined.resolve_definition(
            &MaterialDefinitionId::new("material:chebi-29991-l-aspartate").unwrap(), 1,
        ).is_some());
        assert!(combined.resolve_definition(
            &MaterialDefinitionId::new("material:chebi-29991-l-aspartate").unwrap(), 2,
        ).is_none());

        let conflict = dap_lys_c_chemical_species().into_iter().next().unwrap().material;
        let conflicting_base = MaterialCatalog::new(
            CatalogVersionId::new("catalog:base-with-lys-c-conflict").unwrap(),
            vec![conflict],
            Vec::new(),
        ).unwrap();
        let error = extend_material_catalog_with_dap_lys_c(
            &conflicting_base, CatalogVersionId::new("catalog:combined-lys-c-conflict").unwrap(),
        ).unwrap_err();
        assert!(matches!(error, MaterialCatalogError::DuplicateDefinition { .. }));
    }


    #[test]
    fn lys_c_magnesium_candidate_pins_exact_ionic_identity_without_selecting_usage() {
        let candidate = dap_lys_c_magnesium_cofactor_candidate();
        assert_eq!(candidate.chebi_id(), "18420");
        assert_eq!(candidate.formula(), "Mg");
        assert_eq!(candidate.formal_charge(), 2);
        assert_eq!(
            candidate.material().id().as_str(),
            "material:chebi-18420-magnesium-2-plus",
        );
        assert_eq!(candidate.material().version(), 1);
        let Some(MaterialComposition::ChemicallyDefined(composition)) =
            candidate.material().composition() else {
                panic!("Mg2+ candidate must have a chemically defined identity");
            };
        assert!(composition.identity().contains("ChEBI:18420"));
        assert!(composition.identity().contains("formal_charge=2"));
        assert_eq!(composition.elemental_stoichiometry().unwrap().len(), 1);
    }

    #[test]
    fn lys_c_magnesium_candidate_catalog_extension_is_explicit_and_rejects_duplicates() {
        let base = glm_material_catalog().unwrap();
        let combined = extend_material_catalog_with_dap_lys_c_magnesium_candidate(
            &base, CatalogVersionId::new("catalog:glm-lys-c-mg-candidate-v1").unwrap(),
        ).unwrap();
        assert_eq!(base.definitions().len(), 12);
        assert_eq!(combined.definitions().len(), 13);
        assert!(combined.resolve_definition(
            &MaterialDefinitionId::new("material:chebi-18420-magnesium-2-plus").unwrap(), 1,
        ).is_some());
        assert!(combined.resolve_definition(
            &MaterialDefinitionId::new("material:chebi-18420-magnesium-2-plus").unwrap(), 2,
        ).is_none());

        let conflict = dap_lys_c_magnesium_cofactor_candidate().material;
        let conflicting_base = MaterialCatalog::new(
            CatalogVersionId::new("catalog:base-with-magnesium-candidate").unwrap(),
            vec![conflict],
            Vec::new(),
        ).unwrap();
        assert!(matches!(
            extend_material_catalog_with_dap_lys_c_magnesium_candidate(
                &conflicting_base,
                CatalogVersionId::new("catalog:duplicate-magnesium-candidate").unwrap(),
            ),
            Err(MaterialCatalogError::DuplicateDefinition { .. }),
        ));
    }

    fn formula_totals(entries: &[(&str, i8)]) -> (std::collections::BTreeMap<String, i32>, i32) {
        let mut atoms = std::collections::BTreeMap::new();
        let mut charge = 0;
        for (formula, formal_charge) in entries {
            charge += i32::from(*formal_charge);
            let mut element = String::new();
            let mut count = String::new();
            let flush = |element: &mut String, count: &mut String,
                         atoms: &mut std::collections::BTreeMap<String, i32>| {
                if !element.is_empty() {
                    let amount = if count.is_empty() { 1 } else { count.parse::<i32>().unwrap() };
                    *atoms.entry(element.clone()).or_insert(0) += amount;
                    element.clear();
                    count.clear();
                }
            };
            for ch in formula.chars() {
                if ch.is_ascii_uppercase() {
                    flush(&mut element, &mut count, &mut atoms);
                    element.push(ch);
                } else if ch.is_ascii_lowercase() {
                    element.push(ch);
                } else if ch.is_ascii_digit() {
                    count.push(ch);
                }
            }
            flush(&mut element, &mut count, &mut atoms);
        }
        (atoms, charge)
    }

    #[test]
    fn asd_dapa_and_dapb_species_pin_exact_rhea_identities() {
        let species = dap_asd_dapa_dapb_chemical_species();
        assert_eq!(species.len(), 8);
        let by_chebi = |id: &str| species.iter().find(|entry| entry.chebi_id() == id).unwrap();
        assert_eq!(by_chebi("57783").formula(), "C21H26N7O17P3");
        assert_eq!(by_chebi("57783").formal_charge(), -4);
        assert_eq!(by_chebi("537519").formula(), "C4H7NO3");
        assert_eq!(by_chebi("537519").formal_charge(), 0);
        assert_eq!(by_chebi("43474").formula(), "HO4P");
        assert_eq!(by_chebi("43474").formal_charge(), -2);
        assert_eq!(by_chebi("58349").formula(), "C21H25N7O17P3");
        assert_eq!(by_chebi("58349").formal_charge(), -3);
        assert_eq!(by_chebi("15361").formula(), "C3H3O3");
        assert_eq!(by_chebi("15361").formal_charge(), -1);
        assert_eq!(by_chebi("67139").formula(), "C7H7NO5");
        assert_eq!(by_chebi("67139").formal_charge(), -2);
        assert_eq!(by_chebi("15377").formula(), "H2O");
        assert_eq!(by_chebi("15377").formal_charge(), 0);
        assert_eq!(by_chebi("16845").formula(), "C7H7NO4");
        assert_eq!(by_chebi("16845").formal_charge(), -2);
        for entry in &species {
            assert_eq!(entry.material().version(), 1);
            let Some(MaterialComposition::ChemicallyDefined(composition)) =
                entry.material().composition() else {
                    panic!("common-spine participants must have chemically defined identities");
                };
            assert!(composition.identity().contains(&format!("ChEBI:{}", entry.chebi_id())));
            assert!(composition.identity().contains(&format!("formula={}", entry.formula())));
            assert!(composition.identity().contains(&format!("formal_charge={}", entry.formal_charge())));
        }
    }

    #[test]
    fn asd_dapa_and_dapb_reaction_participants_balance_formula_and_charge() {
        let asd_reactants = formula_totals(&[
            ("C4H6NO7P", -2), ("C21H26N7O17P3", -4), ("H", 1),
        ]);
        let asd_products = formula_totals(&[
            ("C4H7NO3", 0), ("HO4P", -2), ("C21H25N7O17P3", -3),
        ]);
        assert_eq!(asd_reactants, asd_products);

        let dapa_reactants = formula_totals(&[("C4H7NO3", 0), ("C3H3O3", -1)]);
        let dapa_products = formula_totals(&[("C7H7NO5", -2), ("H2O", 0), ("H", 1)]);
        assert_eq!(dapa_reactants, dapa_products);

        let dapb_reactants = formula_totals(&[
            ("C7H7NO5", -2), ("C21H26N7O17P3", -4), ("H", 1),
        ]);
        let dapb_products = formula_totals(&[
            ("C7H7NO4", -2), ("C21H25N7O17P3", -3), ("H2O", 0),
        ]);
        assert_eq!(dapb_reactants, dapb_products);
    }

    #[test]
    fn asd_dapa_dapb_catalog_extension_is_versioned_and_rejects_duplicates() {
        let glm = glm_material_catalog().unwrap();
        let lys_c = extend_material_catalog_with_dap_lys_c(
            &glm, CatalogVersionId::new("catalog:glm-lys-c-v1").unwrap(),
        ).unwrap();
        let combined = extend_material_catalog_with_dap_asd_dapa_dapb(
            &lys_c, CatalogVersionId::new("catalog:glm-dap-common-spine-v1").unwrap(),
        ).unwrap();
        assert_eq!(glm.definitions().len(), 12);
        assert_eq!(lys_c.definitions().len(), 16);
        assert_eq!(combined.definitions().len(), 24);
        for id in [
            "material:chebi-57783-nadph",
            "material:chebi-537519-l-aspartate-4-semialdehyde",
            "material:chebi-43474-phosphate",
            "material:chebi-58349-nadp-plus",
            "material:chebi-15361-pyruvate",
            "material:chebi-67139-htpa",
            "material:chebi-15377-water",
            "material:chebi-16845-s-tetrahydrodipicolinate",
        ] {
            assert!(combined.resolve_definition(&MaterialDefinitionId::new(id).unwrap(), 1).is_some());
            assert!(combined.resolve_definition(&MaterialDefinitionId::new(id).unwrap(), 2).is_none());
        }

        let conflict = dap_asd_dapa_dapb_chemical_species().into_iter().next().unwrap().material;
        let conflicting_base = MaterialCatalog::new(
            CatalogVersionId::new("catalog:base-with-nadph").unwrap(),
            vec![conflict],
            Vec::new(),
        ).unwrap();
        assert!(matches!(
            extend_material_catalog_with_dap_asd_dapa_dapb(
                &conflicting_base,
                CatalogVersionId::new("catalog:duplicate-nadph").unwrap(),
            ),
            Err(MaterialCatalogError::DuplicateDefinition { .. }),
        ));
    }


    #[test]
    fn oxppp_species_pin_exact_rhea_chemical_identities() {
        let species = oxppp_chemical_species();
        assert_eq!(species.len(), 5);
        let by_chebi = |id: &str| species.iter().find(|entry| entry.chebi_id() == id).unwrap();
        assert_eq!(by_chebi("61548").formula(), "C6H11O9P");
        assert_eq!(by_chebi("61548").formal_charge(), -2);
        assert_eq!(by_chebi("57955").formula(), "C6H9O9P");
        assert_eq!(by_chebi("57955").formal_charge(), -2);
        assert_eq!(by_chebi("58759").formula(), "C6H10O10P");
        assert_eq!(by_chebi("58759").formal_charge(), -3);
        assert_eq!(by_chebi("58121").formula(), "C5H9O8P");
        assert_eq!(by_chebi("58121").formal_charge(), -2);
        assert_eq!(by_chebi("16526").formula(), "CO2");
        assert_eq!(by_chebi("16526").formal_charge(), 0);
        for entry in &species {
            assert_eq!(entry.material().version(), 1);
            let Some(MaterialComposition::ChemicallyDefined(composition)) =
                entry.material().composition() else {
                    panic!("oxPPP participants must have chemically defined identities");
                };
            assert!(composition.identity().contains(&format!("ChEBI:{}", entry.chebi_id())));
            assert!(composition.identity().contains(&format!("formula={}", entry.formula())));
            assert!(composition.identity().contains(&format!("formal_charge={}", entry.formal_charge())));
        }
    }

    #[test]
    fn oxppp_zwf_pgl_and_gnd_reactions_balance_formula_and_charge() {
        let zwf_reactants = formula_totals(&[
            ("C6H11O9P", -2), ("C21H25N7O17P3", -3),
        ]);
        let zwf_products = formula_totals(&[
            ("C6H9O9P", -2), ("C21H26N7O17P3", -4), ("H", 1),
        ]);
        assert_eq!(zwf_reactants, zwf_products);

        let pgl_reactants = formula_totals(&[("C6H9O9P", -2), ("H2O", 0)]);
        let pgl_products = formula_totals(&[("C6H10O10P", -3), ("H", 1)]);
        assert_eq!(pgl_reactants, pgl_products);

        let gnd_reactants = formula_totals(&[
            ("C6H10O10P", -3), ("C21H25N7O17P3", -3),
        ]);
        let gnd_products = formula_totals(&[
            ("C5H9O8P", -2), ("CO2", 0), ("C21H26N7O17P3", -4),
        ]);
        assert_eq!(gnd_reactants, gnd_products);

        let overall_reactants = formula_totals(&[
            ("C6H11O9P", -2), ("C21H25N7O17P3", -3),
            ("C21H25N7O17P3", -3), ("H2O", 0),
        ]);
        let overall_products = formula_totals(&[
            ("C5H9O8P", -2), ("CO2", 0),
            ("C21H26N7O17P3", -4), ("C21H26N7O17P3", -4),
            ("H", 1), ("H", 1),
        ]);
        assert_eq!(overall_reactants, overall_products);
    }

    #[test]
    fn oxppp_catalog_extension_reuses_shared_cofactors_and_rejects_duplicates() {
        let glm = glm_material_catalog().unwrap();
        let lys_c = extend_material_catalog_with_dap_lys_c(
            &glm, CatalogVersionId::new("catalog:glm-lys-c-v1").unwrap(),
        ).unwrap();
        let dap = extend_material_catalog_with_dap_asd_dapa_dapb(
            &lys_c, CatalogVersionId::new("catalog:glm-dap-common-spine-v1").unwrap(),
        ).unwrap();
        let combined = extend_material_catalog_with_oxppp(
            &dap, CatalogVersionId::new("catalog:glm-dap-oxppp-v1").unwrap(),
        ).unwrap();
        assert_eq!(dap.definitions().len(), 24);
        assert_eq!(combined.definitions().len(), 29);
        for id in [
            "material:chebi-61548-d-glucose-6-phosphate",
            "material:chebi-57955-6-phospho-d-glucono-1-5-lactone",
            "material:chebi-58759-6-phospho-d-gluconate",
            "material:chebi-58121-d-ribulose-5-phosphate",
            "material:chebi-16526-carbon-dioxide",
            "material:chebi-57783-nadph",
            "material:chebi-58349-nadp-plus",
            "material:chebi-15377-water",
            "material:chebi-15378-proton",
        ] {
            assert!(combined.resolve_definition(&MaterialDefinitionId::new(id).unwrap(), 1).is_some());
            assert!(combined.resolve_definition(&MaterialDefinitionId::new(id).unwrap(), 2).is_none());
        }

        let conflict = oxppp_chemical_species().into_iter().next().unwrap().material;
        let conflicting_base = MaterialCatalog::new(
            CatalogVersionId::new("catalog:base-with-g6p").unwrap(),
            vec![conflict],
            Vec::new(),
        ).unwrap();
        assert!(matches!(
            extend_material_catalog_with_oxppp(
                &conflicting_base,
                CatalogVersionId::new("catalog:duplicate-g6p").unwrap(),
            ),
            Err(MaterialCatalogError::DuplicateDefinition { .. }),
        ));
    }


}


/// Exact D-glucose identity for the approved first-profile glucokinase entry
/// step. The material ID intentionally matches D1's existing whole-glucose
/// inventory (material:glucose, version 1); this is an identity refinement,
/// not a second source or an additional glucose stock.
pub fn glucokinase_chemical_species() -> Vec<DapCommonSpineChemicalSpecies> {
    vec![
        dap_common_spine_species(
            "material:glucose", "D-glucose", "4167", "C6H12O6", 0,
            &[("C",6.0),("H",12.0),("O",6.0)],
        ),
    ]
}

/// Extend a catalog already containing the LysC/DAP/oxPPP participant
/// identities with the exact D1 glucose identity used by glucokinase.
/// ATP, ADP, proton and glucose-6-phosphate are reused from existing entries;
/// no duplicate definitions or extra environmental stock are created.
pub fn extend_material_catalog_with_glucokinase(
    base: &MaterialCatalog,
    combined_version: CatalogVersionId,
) -> Result<MaterialCatalog, MaterialCatalogError> {
    let mut definitions = base.definitions().to_vec();
    definitions.extend(glucokinase_chemical_species().into_iter().map(|species| species.material));
    MaterialCatalog::new(combined_version, definitions, base.density_properties().to_vec())
}

#[cfg(test)]
mod glucokinase_identity_tests {
    use super::*;

    #[test]
    fn glucokinase_uses_the_existing_d1_glucose_identity() {
        let species = glucokinase_chemical_species();
        assert_eq!(species.len(), 1);
        let glucose = &species[0];
        assert_eq!(glucose.material().id().as_str(), "material:glucose");
        assert_eq!(glucose.material().version(), 1);
        assert_eq!(glucose.chebi_id(), "4167");
        assert_eq!(glucose.formula(), "C6H12O6");
        assert_eq!(glucose.formal_charge(), 0);
        let Some(MaterialComposition::ChemicallyDefined(composition)) = glucose.material().composition() else {
            panic!("D1 glucose must have a chemically defined production identity");
        };
        assert!(composition.identity().contains("ChEBI:4167"));
        assert!(composition.identity().contains("formula=C6H12O6"));
        assert!(composition.identity().contains("formal_charge=0"));
    }

    #[test]
    fn glucokinase_catalog_extension_reuses_existing_reaction_participants() {
        let base = glm_material_catalog().unwrap();
        let lysc = extend_material_catalog_with_dap_lys_c(
            &base, CatalogVersionId::new("catalog:test-glucokinase-lysc").unwrap()
        ).unwrap();
        let dap = extend_material_catalog_with_dap_asd_dapa_dapb(
            &lysc, CatalogVersionId::new("catalog:test-glucokinase-dap").unwrap()
        ).unwrap();
        let oxppp = extend_material_catalog_with_oxppp(
            &dap, CatalogVersionId::new("catalog:test-glucokinase-oxppp").unwrap()
        ).unwrap();
        let combined = extend_material_catalog_with_glucokinase(
            &oxppp, CatalogVersionId::new("catalog:test-glucokinase-combined").unwrap()
        ).unwrap();

        for id in [
            "material:glucose",
            "material:chebi-30616-atp",
            "material:chebi-61548-d-glucose-6-phosphate",
            "material:chebi-456216-adp",
            "material:chebi-15378-proton",
        ] {
            assert!(combined.definitions().iter().any(|entry| entry.id().as_str() == id));
        }
        assert_eq!(
            combined.definitions().iter().filter(|entry| entry.id().as_str() == "material:glucose").count(),
            1,
        );
    }

    #[test]
    fn glucokinase_reaction_is_formula_and_charge_balanced() {
        // D-glucose + ATP -> glucose-6-phosphate + ADP + H+.
        let glucose = [6_i32, 12, 0, 6, 0];
        let atp = [10_i32, 12, 5, 13, 3];
        let glucose_6_phosphate = [6_i32, 11, 0, 9, 1];
        let adp = [10_i32, 12, 5, 10, 2];
        let proton = [0_i32, 1, 0, 0, 0];
        let left_formula = std::array::from_fn::<_, 5, _>(|i| glucose[i] + atp[i]);
        let right_formula = std::array::from_fn::<_, 5, _>(|i| {
            glucose_6_phosphate[i] + adp[i] + proton[i]
        });
        let left_charge = 0 - 4;
        let right_charge = -2 - 3 + 1;
        assert_eq!(left_formula, right_formula);
        assert_eq!(left_charge, right_charge);
    }
}


/// Exact additional ChEBI participants for the selected mDAP succinylase route:
/// DapD, DapC, DapE and DapF. Shared L-glutamate, CoA, water, THDPA and mDAP
/// identities are reused from the existing Glm/DAP common-spine catalog.
/// This function registers identities only; it does not declare sources,
/// enzyme capability, PLP/metal occupancy, flux, or reaction execution.
pub fn dap_succinylase_chemical_species() -> Vec<DapCommonSpineChemicalSpecies> {
    vec![
        dap_common_spine_species(
            "material:chebi-57292-succinyl-coa", "succinyl-CoA", "57292",
            "C25H35N7O19P3S", -5,
            &[("C",25.0),("H",35.0),("N",7.0),("O",19.0),("P",3.0),("S",1.0)],
        ),
        dap_common_spine_species(
            "material:chebi-15685-n-succinyl-2-amino-6-oxoheptanedioate",
            "N-succinyl-2-amino-6-oxoheptanedioate", "15685",
            "C11H12NO8", -3,
            &[("C",11.0),("H",12.0),("N",1.0),("O",8.0)],
        ),
        dap_common_spine_species(
            "material:chebi-16810-2-oxoglutarate", "2-oxoglutarate", "16810",
            "C5H4O5", -2,
            &[("C",5.0),("H",4.0),("O",5.0)],
        ),
        dap_common_spine_species(
            "material:chebi-58087-n-succinyl-ll-dap",
            "N-succinyl-(2S,6S)-2,6-diaminopimelate", "58087",
            "C11H16N2O7", -2,
            &[("C",11.0),("H",16.0),("N",2.0),("O",7.0)],
        ),
        dap_common_spine_species(
            "material:chebi-57609-ll-dap", "(2S,6S)-2,6-diaminopimelate", "57609",
            "C7H14N2O4", 0,
            &[("C",7.0),("H",14.0),("N",2.0),("O",4.0)],
        ),
        dap_common_spine_species(
            "material:chebi-30031-succinate", "succinate", "30031",
            "C4H4O4", -2,
            &[("C",4.0),("H",4.0),("O",4.0)],
        ),
    ]
}

/// Extend a catalog already containing the Glm, LysC, Asd/DapA/DapB, oxPPP,
/// glucokinase and mDAP identities. Common species are not duplicated.
pub fn extend_material_catalog_with_dap_succinylase(
    base: &MaterialCatalog,
    combined_version: CatalogVersionId,
) -> Result<MaterialCatalog, MaterialCatalogError> {
    let mut definitions = base.definitions().to_vec();
    definitions.extend(
        dap_succinylase_chemical_species().into_iter().map(|species| species.material),
    );
    MaterialCatalog::new(combined_version, definitions, base.density_properties().to_vec())
}

#[cfg(test)]
mod dap_succinylase_identity_tests {
    use super::*;

    #[test]
    fn succinylase_species_pin_exact_rhea_participants_and_versions() {
        let species = dap_succinylase_chemical_species();
        assert_eq!(species.len(), 6);
        let by_chebi = |id: &str| species.iter().find(|entry| entry.chebi_id() == id).unwrap();
        for (id, formula, charge) in [
            ("57292", "C25H35N7O19P3S", -5),
            ("15685", "C11H12NO8", -3),
            ("16810", "C5H4O5", -2),
            ("58087", "C11H16N2O7", -2),
            ("57609", "C7H14N2O4", 0),
            ("30031", "C4H4O4", -2),
        ] {
            let entry = by_chebi(id);
            assert_eq!(entry.formula(), formula);
            assert_eq!(entry.formal_charge(), charge);
            assert_eq!(entry.material().version(), 1);
            let Some(MaterialComposition::ChemicallyDefined(composition)) =
                entry.material().composition() else {
                    panic!("succinylase participants must have chemically defined identities");
                };
            assert!(composition.identity().contains(&format!("ChEBI:{id}")));
            assert!(composition.identity().contains(&format!("formula={formula}")));
            assert!(composition.identity().contains(&format!("formal_charge={charge}")));
        }
    }

    #[test]
    fn dapd_dapc_dape_and_dapf_reactions_balance_formula_and_formal_charge() {
        // Formula vectors use [C, H, N, O, P, S], matching the Rhea
        // participant convention for each net reaction.
        let dapd_left = [
            [7, 7, 1, 4, 0, 0],       // THDPA, ChEBI:16845
            [25, 35, 7, 19, 3, 1],    // succinyl-CoA, ChEBI:57292
            [0, 2, 0, 1, 0, 0],       // H2O, ChEBI:15377
        ].into_iter().fold([0; 6], |mut total, formula| {
            for i in 0..6 { total[i] += formula[i]; }
            total
        });
        let dapd_right = [
            [11, 12, 1, 8, 0, 0],     // N-succinyl-2-amino-6-oxoheptanedioate
            [21, 32, 7, 16, 3, 1],    // CoA, ChEBI:57287
        ].into_iter().fold([0; 6], |mut total, formula| {
            for i in 0..6 { total[i] += formula[i]; }
            total
        });
        assert_eq!(dapd_left, dapd_right);
        let dapd_left_charge: i8 = [-2, -5, 0].into_iter().sum();
        let dapd_right_charge: i8 = [-3, -4].into_iter().sum();
        assert_eq!(dapd_left_charge, dapd_right_charge);

        // Biosynthetic DapC direction: keto-succinyl intermediate + L-glutamate
        // -> N-succinyl-LL-DAP + 2-oxoglutarate (Rhea 11962).
        let dapc_left = [
            [11, 12, 1, 8, 0, 0],     // N-succinyl-2-amino-6-oxoheptanedioate
            [5, 8, 1, 4, 0, 0],       // L-glutamate, ChEBI:29985
        ].into_iter().fold([0; 6], |mut total, formula| {
            for i in 0..6 { total[i] += formula[i]; }
            total
        });
        let dapc_right = [
            [11, 16, 2, 7, 0, 0],    // N-succinyl-LL-DAP
            [5, 4, 0, 5, 0, 0],      // 2-oxoglutarate
        ].into_iter().fold([0; 6], |mut total, formula| {
            for i in 0..6 { total[i] += formula[i]; }
            total
        });
        assert_eq!(dapc_left, dapc_right);
        let dapc_left_charge: i8 = [-3, -1].into_iter().sum();
        let dapc_right_charge: i8 = [-2, -2].into_iter().sum();
        assert_eq!(dapc_left_charge, dapc_right_charge);

        let dape_left = [
            [11, 16, 2, 7, 0, 0],     // N-succinyl-LL-DAP
            [0, 2, 0, 1, 0, 0],       // H2O
        ].into_iter().fold([0; 6], |mut total, formula| {
            for i in 0..6 { total[i] += formula[i]; }
            total
        });
        let dape_right = [
            [7, 14, 2, 4, 0, 0],      // LL-DAP, ChEBI:57609
            [4, 4, 0, 4, 0, 0],       // succinate, ChEBI:30031
        ].into_iter().fold([0; 6], |mut total, formula| {
            for i in 0..6 { total[i] += formula[i]; }
            total
        });
        assert_eq!(dape_left, dape_right);
        let dape_left_charge: i8 = [-2, 0].into_iter().sum();
        let dape_right_charge: i8 = [0, -2].into_iter().sum();
        assert_eq!(dape_left_charge, dape_right_charge);

        // DapF epimerization changes stereochemistry only; atoms and charge
        // remain identical between LL-DAP and the selected meso-DAP species.
        let meso_dap = meso_dap_chemical_species();
        assert_eq!(meso_dap.chebi_id(), "57791");
        assert_eq!(meso_dap.formula(), "C7H14N2O4");
        assert_eq!(meso_dap.formal_charge(), 0);
        let ll_dap_formula = [7, 14, 2, 4, 0, 0];
        let meso_dap_formula = [7, 14, 2, 4, 0, 0];
        assert_eq!(ll_dap_formula, meso_dap_formula);
        assert_eq!(0, meso_dap.formal_charge());
    }

    #[test]
    fn succinylase_catalog_extension_reuses_shared_species_and_rejects_duplicates() {
        let glm = glm_material_catalog().unwrap();
        let lysc = extend_material_catalog_with_dap_lys_c(
            &glm, CatalogVersionId::new("catalog:succ-test-lysc").unwrap(),
        ).unwrap();
        let dap = extend_material_catalog_with_dap_asd_dapa_dapb(
            &lysc, CatalogVersionId::new("catalog:succ-test-dap").unwrap(),
        ).unwrap();
        let oxppp = extend_material_catalog_with_oxppp(
            &dap, CatalogVersionId::new("catalog:succ-test-oxppp").unwrap(),
        ).unwrap();
        let glucose = extend_material_catalog_with_glucokinase(
            &oxppp, CatalogVersionId::new("catalog:succ-test-glucose").unwrap(),
        ).unwrap();
        let with_meso = extend_material_catalog_with_meso_dap(
            &glucose, CatalogVersionId::new("catalog:succ-test-meso").unwrap(),
        ).unwrap();
        let combined = extend_material_catalog_with_dap_succinylase(
            &with_meso, CatalogVersionId::new("catalog:succ-test-combined").unwrap(),
        ).unwrap();

        for id in [
            "material:chebi-57292-succinyl-coa",
            "material:chebi-15685-n-succinyl-2-amino-6-oxoheptanedioate",
            "material:chebi-16810-2-oxoglutarate",
            "material:chebi-58087-n-succinyl-ll-dap",
            "material:chebi-57609-ll-dap",
            "material:chebi-30031-succinate",
            "material:chebi-29985-l-glutamate",
            "material:chebi-57287-coa",
            "material:chebi-15377-water",
            "material:chebi-16845-s-tetrahydrodipicolinate",
            "material:chebi-57791-meso-dap-dizwitterion",
        ] {
            assert!(combined.definitions().iter().any(|entry| entry.id().as_str() == id));
        }
        assert_eq!(
            combined.definitions().iter()
                .filter(|entry| entry.id().as_str() == "material:chebi-29985-l-glutamate")
                .count(),
            1,
        );

        let duplicate = dap_succinylase_chemical_species().into_iter().next().unwrap().material;
        let base = MaterialCatalog::new(
            CatalogVersionId::new("catalog:duplicate-succinyl-coa").unwrap(),
            vec![duplicate], Vec::new(),
        ).unwrap();
        assert!(matches!(
            extend_material_catalog_with_dap_succinylase(
                &base, CatalogVersionId::new("catalog:reject-duplicate-succinyl-coa").unwrap(),
            ),
            Err(MaterialCatalogError::DuplicateDefinition { .. }),
        ));
    }
}


/// Exact retained catalytic cofactor candidate for the DapC succinyl-DAP
/// aminotransferase. The selected Rhea participant convention is PLP(2-),
/// ChEBI:597326. Registration does not imply a pool, concentration, renewal
/// route, or net stoichiometric consumption.
#[derive(Debug, Clone, PartialEq)]
pub struct DapCCatalyticCofactorCandidate {
    material: MaterialDefinition,
    chebi_id: &'static str,
    formula: &'static str,
    formal_charge: i8,
}

impl DapCCatalyticCofactorCandidate {
    pub fn material(&self) -> &MaterialDefinition { &self.material }
    pub const fn chebi_id(&self) -> &'static str { self.chebi_id }
    pub const fn formula(&self) -> &'static str { self.formula }
    pub const fn formal_charge(&self) -> i8 { self.formal_charge }
}

/// PLP(2-) is the curated active cofactor species for the DapC
/// aminotransferase (ChEBI:597326; C8H8NO6P; charge -2).
pub fn dap_c_plp_cofactor_candidate() -> DapCCatalyticCofactorCandidate {
    let composition = ChemicalComposition::new(
        "ChEBI:597326; formula=C8H8NO6P; formal_charge=-2",
        Some(vec![
            ElementalStoichiometricAmount::new("C", 8.0).expect("static PLP carbon formula is valid"),
            ElementalStoichiometricAmount::new("H", 8.0).expect("static PLP hydrogen formula is valid"),
            ElementalStoichiometricAmount::new("N", 1.0).expect("static PLP nitrogen formula is valid"),
            ElementalStoichiometricAmount::new("O", 6.0).expect("static PLP oxygen formula is valid"),
            ElementalStoichiometricAmount::new("P", 1.0).expect("static PLP phosphorus formula is valid"),
        ]),
    ).expect("static PLP chemical identity is valid");
    let material = MaterialDefinition::new(
        MaterialDefinitionId::new("material:chebi-597326-pyridoxal-5-phosphate-2-minus")
            .expect("static PLP material ID is valid"),
        1,
        "pyridoxal 5'-phosphate(2-)",
    ).expect("static PLP material definition is valid")
        .with_composition(MaterialComposition::ChemicallyDefined(composition));
    DapCCatalyticCofactorCandidate {
        material,
        chebi_id: "597326",
        formula: "C8H8NO6P",
        formal_charge: -2,
    }
}

/// Extend a run-pinned catalog with the exact DapC PLP(2-) cofactor identity.
/// This does not declare environmental or intracellular availability.
pub fn extend_material_catalog_with_dap_c_plp_candidate(
    base: &MaterialCatalog,
    combined_version: CatalogVersionId,
) -> Result<MaterialCatalog, MaterialCatalogError> {
    let mut definitions = base.definitions().to_vec();
    definitions.push(dap_c_plp_cofactor_candidate().material);
    MaterialCatalog::new(combined_version, definitions, base.density_properties().to_vec())
}

#[cfg(test)]
mod dap_c_plp_cofactor_tests {
    use super::*;

    #[test]
    fn dapc_plp_candidate_pins_exact_rhea_chebi_identity() {
        let candidate = dap_c_plp_cofactor_candidate();
        assert_eq!(candidate.chebi_id(), "597326");
        assert_eq!(candidate.formula(), "C8H8NO6P");
        assert_eq!(candidate.formal_charge(), -2);
        assert_eq!(
            candidate.material().id().as_str(),
            "material:chebi-597326-pyridoxal-5-phosphate-2-minus",
        );
        assert_eq!(candidate.material().version(), 1);
        let Some(MaterialComposition::ChemicallyDefined(composition)) =
            candidate.material().composition() else {
                panic!("DapC PLP cofactor must have an exact chemical identity");
            };
        assert!(composition.identity().contains("ChEBI:597326"));
        assert!(composition.identity().contains("formula=C8H8NO6P"));
        assert!(composition.identity().contains("formal_charge=-2"));
    }

    #[test]
    fn dapc_plp_catalog_extension_reuses_the_mapped_route_and_rejects_duplicates() {
        let glm = glm_material_catalog().unwrap();
        let lysc = extend_material_catalog_with_dap_lys_c(
            &glm, CatalogVersionId::new("catalog:plp-test-lysc").unwrap(),
        ).unwrap();
        let dap = extend_material_catalog_with_dap_asd_dapa_dapb(
            &lysc, CatalogVersionId::new("catalog:plp-test-dap").unwrap(),
        ).unwrap();
        let oxppp = extend_material_catalog_with_oxppp(
            &dap, CatalogVersionId::new("catalog:plp-test-oxppp").unwrap(),
        ).unwrap();
        let glucose = extend_material_catalog_with_glucokinase(
            &oxppp, CatalogVersionId::new("catalog:plp-test-glucose").unwrap(),
        ).unwrap();
        let meso = extend_material_catalog_with_meso_dap(
            &glucose, CatalogVersionId::new("catalog:plp-test-meso").unwrap(),
        ).unwrap();
        let succinylase = extend_material_catalog_with_dap_succinylase(
            &meso, CatalogVersionId::new("catalog:plp-test-succinylase").unwrap(),
        ).unwrap();
        let combined = extend_material_catalog_with_dap_c_plp_candidate(
            &succinylase, CatalogVersionId::new("catalog:plp-test-combined").unwrap(),
        ).unwrap();
        assert!(combined.definitions().iter().any(|entry|
            entry.id().as_str() == "material:chebi-597326-pyridoxal-5-phosphate-2-minus"
        ));
        assert_eq!(
            combined.definitions().iter()
                .filter(|entry| entry.id().as_str() == "material:chebi-597326-pyridoxal-5-phosphate-2-minus")
                .count(),
            1,
        );

        let duplicate = dap_c_plp_cofactor_candidate().material;
        let base = MaterialCatalog::new(
            CatalogVersionId::new("catalog:duplicate-dapc-plp").unwrap(),
            vec![duplicate], Vec::new(),
        ).unwrap();
        assert!(matches!(
            extend_material_catalog_with_dap_c_plp_candidate(
                &base, CatalogVersionId::new("catalog:reject-duplicate-dapc-plp").unwrap(),
            ),
            Err(MaterialCatalogError::DuplicateDefinition { .. }),
        ));
    }
}


/// Exact retained catalytic metal candidate for the first-profile DapE
/// desuccinylase. Zinc(2+) is selected for this profile; Co(2+) remains a
/// supported alternative for other profiles. No occupancy or pool is implied.
#[derive(Debug, Clone, PartialEq)]
pub struct DapEZincCofactorCandidate {
    material: MaterialDefinition,
    chebi_id: &'static str,
    formula: &'static str,
    formal_charge: i8,
}

impl DapEZincCofactorCandidate {
    pub fn material(&self) -> &MaterialDefinition { &self.material }
    pub const fn chebi_id(&self) -> &'static str { self.chebi_id }
    pub const fn formula(&self) -> &'static str { self.formula }
    pub const fn formal_charge(&self) -> i8 { self.formal_charge }
}

/// First-profile DapE catalytic metal identity: zinc(2+), ChEBI:29105.
pub fn dap_e_zinc_cofactor_candidate() -> DapEZincCofactorCandidate {
    let composition = ChemicalComposition::new(
        "ChEBI:29105; formula=Zn; formal_charge=2",
        Some(vec![
            ElementalStoichiometricAmount::new("Zn", 1.0)
                .expect("static zinc elemental formula is valid"),
        ]),
    ).expect("static zinc chemical identity is valid");
    let material = MaterialDefinition::new(
        MaterialDefinitionId::new("material:chebi-29105-zinc-2-plus")
            .expect("static zinc material ID is valid"),
        1,
        "zinc(2+) ion",
    ).expect("static zinc material definition is valid")
        .with_composition(MaterialComposition::ChemicallyDefined(composition));
    DapEZincCofactorCandidate {
        material,
        chebi_id: "29105",
        formula: "Zn",
        formal_charge: 2,
    }
}

/// Extend a run-pinned catalog with the exact first-profile DapE Zn2+ identity.
/// This does not declare metal occupancy, abundance or environmental availability.
pub fn extend_material_catalog_with_dap_e_zinc_candidate(
    base: &MaterialCatalog,
    combined_version: CatalogVersionId,
) -> Result<MaterialCatalog, MaterialCatalogError> {
    let mut definitions = base.definitions().to_vec();
    definitions.push(dap_e_zinc_cofactor_candidate().material);
    MaterialCatalog::new(combined_version, definitions, base.density_properties().to_vec())
}

#[cfg(test)]
mod dap_e_zinc_cofactor_tests {
    use super::*;

    #[test]
    fn dape_zinc_candidate_pins_exact_chebi_identity() {
        let candidate = dap_e_zinc_cofactor_candidate();
        assert_eq!(candidate.chebi_id(), "29105");
        assert_eq!(candidate.formula(), "Zn");
        assert_eq!(candidate.formal_charge(), 2);
        assert_eq!(
            candidate.material().id().as_str(),
            "material:chebi-29105-zinc-2-plus",
        );
        assert_eq!(candidate.material().version(), 1);
        let Some(MaterialComposition::ChemicallyDefined(composition)) =
            candidate.material().composition() else {
                panic!("DapE zinc cofactor must have an exact chemical identity");
            };
        assert!(composition.identity().contains("ChEBI:29105"));
        assert!(composition.identity().contains("formula=Zn"));
        assert!(composition.identity().contains("formal_charge=2"));
    }

    #[test]
    fn dape_zinc_catalog_extension_rejects_duplicate_exact_identity() {
        let base = glm_material_catalog().unwrap();
        let combined = extend_material_catalog_with_dap_e_zinc_candidate(
            &base, CatalogVersionId::new("catalog:dape-zinc-candidate").unwrap(),
        ).unwrap();
        assert!(combined.definitions().iter().any(|entry|
            entry.id().as_str() == "material:chebi-29105-zinc-2-plus"
        ));
        let duplicate = dap_e_zinc_cofactor_candidate().material;
        let duplicate_base = MaterialCatalog::new(
            CatalogVersionId::new("catalog:duplicate-dape-zinc").unwrap(),
            vec![duplicate], Vec::new(),
        ).unwrap();
        assert!(matches!(
            extend_material_catalog_with_dap_e_zinc_candidate(
                &duplicate_base,
                CatalogVersionId::new("catalog:reject-duplicate-dape-zinc").unwrap(),
            ),
            Err(MaterialCatalogError::DuplicateDefinition { .. }),
        ));
    }
}
