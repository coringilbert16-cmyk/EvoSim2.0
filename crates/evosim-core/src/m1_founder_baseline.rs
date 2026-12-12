//! Evidence-bounded T0 structural quantities for the first M1 founder.
//!
//! Counts are explicit coarse-grained molecule/repeat-unit equivalents. They
//! do not imply unresolved acyl-chain identities, PG crosslink topology or
//! MreB polymerized fraction. See docs/M1-FOUNDER-T0-STRUCTURAL-BASELINE.md.

use crate::{
    configuration::{ConfigurationError, ConfigurationParameter, MaterialQuantityParameterRange, ParameterEvidence, ParameterProvenance, ParameterStatus},
    body_geometry::{
        BodyGeometryError, BodyShape, GeometryStatus, OrganismBodyGeometry,
        SurfaceCoordinateRegion,
    },
    identity::{MaterialDefinitionId, ParameterId, ProfileId, StructureId},
    material::{MaterialCatalog, MaterialDefinitionError, MaterialInventoryEntry},
    quantity::{AmountOfSubstanceMol, MassKg, MaterialQuantity, MaterialQuantityInterval, QuantityError},
    organism::{
        AtpReserve, OrganismMaterialState, OrganismStructureContents, OrganismStructureState,
        PeptidoglycanCarrierContents, StructureArchitecture, StructureComposition,
        StructureKind, StructureRegionMaterialAllocation, StructureState,
        StructureStateError, StructureSurfaceRegionState, StructuralFunction,
        StructuralIntegrity,
    },
};

pub const M1_FOUNDER_CAPSULE_LENGTH_METRES: f64 = 2.0e-6;
pub const M1_FOUNDER_CAPSULE_DIAMETER_METRES: f64 = 0.8e-6;
pub const M1_FOUNDER_SURFACE_AREA_SQUARE_METRES: f64 = 5.026_548_245_743_669e-12;
pub const M1_FOUNDER_VOLUME_CUBIC_METRES: f64 = 8.712_683_625_955_692e-19;

pub const M1_FOUNDER_MEMBRANE_PE_ID: &str = "material:cg-phosphatidylethanolamine";
pub const M1_FOUNDER_MEMBRANE_PG_ID: &str = "material:cg-phosphatidylglycerol";
pub const M1_FOUNDER_MEMBRANE_CL_ID: &str = "material:cg-cardiolipin";
pub const M1_FOUNDER_PG_REPEAT_UNIT_ID: &str = "material:cg-peptidoglycan-repeat-unit";
pub const M1_FOUNDER_PG_CARRIER_ID: &str = "material:cg-undecaprenyl-carrier";
pub const M1_FOUNDER_MEMBRANE_OTHER_ID: &str = "material:cg-other-membrane-lipid-family";
pub const M1_FOUNDER_MEMBRANE_PG_EQUIVALENTS: u64 = 11_256_000;
pub const M1_FOUNDER_MEMBRANE_OTHER_EQUIVALENTS: u64 = 5_544_000;
pub const M1_FOUNDER_PG_MASS_KG: f64 = 3.28e-17;
pub const M1_FOUNDER_PG_CARRIER_TOTAL: u64 = 150_000;
/// E. coli K-12 MreB is used only as a single-protein mechanism comparator for
/// the synthetic M1 MReB-like scaffold; it is not a whole-organism template.
pub const M1_FOUNDER_MREB_ID: &str = "material:ecoli-k12-mreb-protein";
/// 7.3 detected polymers × 500 nm / 5.1 nm axial spacing × two antiparallel strands.
pub const M1_FOUNDER_MREB_SCAFFOLD_EQUIVALENTS: u64 = 1_432;
/// Mutant contour-length sensitivity (328–690 nm), two strands per polymer.
pub const M1_FOUNDER_MREB_SCAFFOLD_MIN: u64 = 938;
pub const M1_FOUNDER_MREB_SCAFFOLD_MAX: u64 = 1_974;
/// Nominal first-run ATP reserve: 3.5 mM × 0.600 fL intracellular aqueous
/// volume. This is a provisional literature-comparator point, not an ATP
/// production yield or a maintenance-viability claim.
pub const M1_FOUNDER_ATP_RESERVE_MOL: f64 = 2.10e-18;

/// Evidence-bearing ATP reserve candidate for the first Founder attempt.
/// The same typed amount is used to initialize the authoritative ATP reserve
/// and retained as configuration metadata for initializer validation.
pub fn m1_provisional_founder_atp_parameter(
    profile_id: ProfileId,
) -> Result<ConfigurationParameter<AmountOfSubstanceMol>, ConfigurationError> {
    ConfigurationParameter::new(
        ParameterId::new("parameter:m1-atp-reserve").expect("static M1 ATP parameter ID"),
        ParameterStatus::Provisional,
        Some(AmountOfSubstanceMol::new(M1_FOUNDER_ATP_RESERVE_MOL)
            .expect("static positive M1 ATP reserve")),
        ParameterProvenance::new(
            "mol",
            "docs/research/M1-PROVISIONAL-FOUNDER-STARTING-CONFIGURATION-2026-12-12.md",
            "3.5 mM comparator concentration multiplied by the model-derived 0.600 fL intracellular aqueous volume at the 200 fg nominal dry-mass point.",
            profile_id,
        )?,
        true,
    )
}

/// Build the authoritative ATP reserve from the same provisional parameter
/// record that the strict Founder initializer validates.
pub fn m1_provisional_founder_atp_reserve(
    profile_id: ProfileId,
) -> Result<(AtpReserve, ConfigurationParameter<AmountOfSubstanceMol>), ConfigurationError> {
    let parameter = m1_provisional_founder_atp_parameter(profile_id)?;
    let amount = *parameter.value().expect("resolved provisional ATP parameter");
    Ok((AtpReserve::new(amount), parameter))
}

#[derive(Debug)]
pub enum M1FounderBaselineBuildError {
    PgCarrierUnresolved,
    PgCarrierAbsent,
    PgCarrierNotPositive,
    StructureCompositionUnresolved(StructureKind),
    PgRegionalAllocationsUnresolved,
    MrebCompositionInvalid,
    Structure(StructureStateError),
    Geometry(BodyGeometryError),
    MaterialIdentityUnavailable { material_id: String, material_version: u32 },
    MaterialInventory(MaterialDefinitionError),
    Quantity(QuantityError),
    Configuration(ConfigurationError),
}

impl std::fmt::Display for M1FounderBaselineBuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PgCarrierUnresolved => f.write_str("M1 founder requires an explicitly quantified PG carrier pool"),
            Self::PgCarrierAbsent => f.write_str("M1 founder cannot start without a PG carrier pool"),
            Self::PgCarrierNotPositive => f.write_str("M1 founder PG carrier pool must have positive total stock"),
            Self::StructureCompositionUnresolved(kind) => write!(f, "M1 founder {kind:?} composition is unresolved or has no positive material"),
            Self::PgRegionalAllocationsUnresolved => f.write_str("M1 founder PG regional material allocation is unresolved"),
            Self::MrebCompositionInvalid => f.write_str("M1 provisional MReB scaffold must be one positive, versioned MReB reference-material inventory entry"),
            Self::Structure(error) => write!(f, "founder baseline structure construction failed: {error}"),
            Self::Geometry(error) => write!(f, "founder baseline geometry construction failed: {error:?}"),
            Self::MaterialIdentityUnavailable { material_id, material_version } => write!(f, "provisional Founder material {material_id}@{material_version} is absent from the pinned catalog"),
            Self::MaterialInventory(error) => write!(f, "provisional Founder material inventory construction failed: {error}"),
            Self::Quantity(error) => write!(f, "provisional Founder quantity construction failed: {error}"),
            Self::Configuration(error) => write!(f, "provisional Founder parameter range construction failed: {error}"),
        }
    }
}

impl std::error::Error for M1FounderBaselineBuildError {}

impl From<StructureStateError> for M1FounderBaselineBuildError {
    fn from(error: StructureStateError) -> Self { Self::Structure(error) }
}
impl From<BodyGeometryError> for M1FounderBaselineBuildError {
    fn from(error: BodyGeometryError) -> Self { Self::Geometry(error) }
}
impl From<MaterialDefinitionError> for M1FounderBaselineBuildError {
    fn from(error: MaterialDefinitionError) -> Self { Self::MaterialInventory(error) }
}
impl From<QuantityError> for M1FounderBaselineBuildError {
    fn from(error: QuantityError) -> Self { Self::Quantity(error) }
}
impl From<ConfigurationError> for M1FounderBaselineBuildError {
    fn from(error: ConfigurationError) -> Self { Self::Configuration(error) }
}

/// Explicit structural T0 inputs. Quantities are supplied by the selected
/// profile with evidence and provenance; this type does not choose defaults.
pub struct M1FounderStructureT0Inputs {
    pub membrane_composition: StructureComposition,
    pub peptidoglycan_composition: StructureComposition,
    pub pg_regional_material_allocations: Vec<StructureRegionMaterialAllocation>,
    pub mreb_composition: StructureComposition,
    pub pg_carrier: PeptidoglycanCarrierContents,
}

fn require_positive_composition(
    composition: &StructureComposition,
    kind: StructureKind,
) -> Result<(), M1FounderBaselineBuildError> {
    match composition {
        StructureComposition::Present(entries)
            if !entries.is_empty() && entries.iter().any(|entry| entry.quantity().is_positive()) => Ok(()),
        StructureComposition::Present(_) | StructureComposition::Unresolved => {
            Err(M1FounderBaselineBuildError::StructureCompositionUnresolved(kind))
        }
    }
}

/// Build the provisional M1 MReB-like scaffold composition from the
/// evidence-bounded first-run count. The reference protein identity is a
/// mechanism comparator; its sequence is not asserted as the synthetic M1
/// genome. The soluble comparator pool is deliberately not initialized here.
pub fn m1_provisional_founder_mreb_composition(
    material_catalog: &MaterialCatalog,
    material_version: u32,
) -> Result<StructureComposition, M1FounderBaselineBuildError> {
    let material_id = MaterialDefinitionId::new(M1_FOUNDER_MREB_ID)
        .expect("static M1 MReB reference identity");
    if material_version == 0 || material_catalog.resolve_definition(&material_id, material_version).is_none() {
        return Err(M1FounderBaselineBuildError::MaterialIdentityUnavailable {
            material_id: M1_FOUNDER_MREB_ID.to_owned(),
            material_version,
        });
    }
    Ok(StructureComposition::Present(vec![
        MaterialInventoryEntry::new(
            material_id,
            material_version,
            MaterialQuantity::Count(M1_FOUNDER_MREB_SCAFFOLD_EQUIVALENTS),
        )?,
    ]))
}

fn provisional_mreb_material_version(
    composition: &StructureComposition,
) -> Result<u32, M1FounderBaselineBuildError> {
    let StructureComposition::Present(entries) = composition else {
        return Err(M1FounderBaselineBuildError::MrebCompositionInvalid);
    };
    if entries.len() != 1
        || entries[0].material_id().as_str() != M1_FOUNDER_MREB_ID
        || !matches!(entries[0].quantity(), MaterialQuantity::Count(_))
        || !entries[0].quantity().is_positive()
    {
        return Err(M1FounderBaselineBuildError::MrebCompositionInvalid);
    }
    Ok(entries[0].material_version())
}

/// Build a publishable structural set only from caller-supplied, positive,
/// evidence-backed compositions and a complete PG regional material partition.
pub fn build_m1_founder_structures_with_t0_inputs(
    materials: &OrganismMaterialState,
    inputs: M1FounderStructureT0Inputs,
) -> Result<OrganismStructureState, M1FounderBaselineBuildError> {
    match &inputs.pg_carrier {
        PeptidoglycanCarrierContents::Present(carrier) if carrier.has_positive_total() => {}
        PeptidoglycanCarrierContents::Present(_) => return Err(M1FounderBaselineBuildError::PgCarrierNotPositive),
        PeptidoglycanCarrierContents::ExplicitlyAbsent => return Err(M1FounderBaselineBuildError::PgCarrierAbsent),
        PeptidoglycanCarrierContents::Unresolved => return Err(M1FounderBaselineBuildError::PgCarrierUnresolved),
    }
    require_positive_composition(&inputs.membrane_composition, StructureKind::CytoplasmicMembrane)?;
    require_positive_composition(&inputs.peptidoglycan_composition, StructureKind::PeptidoglycanSacculus)?;
    require_positive_composition(&inputs.mreb_composition, StructureKind::InternalAssembly)?;
    if inputs.pg_regional_material_allocations.is_empty() {
        return Err(M1FounderBaselineBuildError::PgRegionalAllocationsUnresolved);
    }
    build_m1_founder_structures_inner(
        materials,
        inputs.membrane_composition,
        inputs.peptidoglycan_composition,
        Some(inputs.pg_regional_material_allocations),
        inputs.mreb_composition,
        inputs.pg_carrier,
    )
}

/// Assemble the evidence-backed membrane, PG and carrier candidate values
/// from the provisional first-run configuration. The MReB composition is
/// deliberately caller-supplied because the approved profile reference still
/// leaves scaffold incorporation unresolved. Passing Unresolved preserves
/// that blocker; this helper never invents a scaffold quantity.
pub fn build_m1_provisional_founder_structure_t0_inputs(
    material_catalog: &MaterialCatalog,
    membrane_material_version: u32,
    pg_material_version: u32,
    carrier_material_version: u32,
    mreb_composition: StructureComposition,
) -> Result<M1FounderStructureT0Inputs, M1FounderBaselineBuildError> {
    let resolve = |id: &str, version: u32| -> Result<MaterialDefinitionId, M1FounderBaselineBuildError> {
        let material_id = MaterialDefinitionId::new(id).expect("static M1 material identity");
        if version == 0 || material_catalog.resolve_definition(&material_id, version).is_none() {
            return Err(M1FounderBaselineBuildError::MaterialIdentityUnavailable {
                material_id: id.to_owned(),
                material_version: version,
            });
        }
        Ok(material_id)
    };

    let pg_lipid_id = resolve(M1_FOUNDER_MEMBRANE_PG_ID, membrane_material_version)?;
    let other_lipid_id = resolve(M1_FOUNDER_MEMBRANE_OTHER_ID, membrane_material_version)?;
    let pg_id = resolve(M1_FOUNDER_PG_REPEAT_UNIT_ID, pg_material_version)?;
    let carrier_id = resolve(M1_FOUNDER_PG_CARRIER_ID, carrier_material_version)?;

    let membrane_composition = StructureComposition::Present(vec![
        MaterialInventoryEntry::new(
            pg_lipid_id,
            membrane_material_version,
            MaterialQuantity::Count(M1_FOUNDER_MEMBRANE_PG_EQUIVALENTS),
        )?,
        MaterialInventoryEntry::new(
            other_lipid_id,
            membrane_material_version,
            MaterialQuantity::Count(M1_FOUNDER_MEMBRANE_OTHER_EQUIVALENTS),
        )?,
    ]);
    let pg_entry = MaterialInventoryEntry::new(
        pg_id,
        pg_material_version,
        MaterialQuantity::Mass(MassKg::new(M1_FOUNDER_PG_MASS_KG)?),
    )?;
    let peptidoglycan_composition = StructureComposition::Present(vec![pg_entry.clone()]);
    let pg_regional_material_allocations = vec![StructureRegionMaterialAllocation::new(
        "surface:whole",
        vec![pg_entry],
    )?];
    let pg_carrier = PeptidoglycanCarrierContents::Present(
        crate::organism::PeptidoglycanCarrierPool::new(
            carrier_id,
            carrier_material_version,
            MaterialQuantity::Count(M1_FOUNDER_PG_CARRIER_TOTAL),
            MaterialQuantity::Count(0),
            MaterialQuantity::Count(0),
        )?,
    );

    Ok(M1FounderStructureT0Inputs {
        membrane_composition,
        peptidoglycan_composition,
        pg_regional_material_allocations,
        mreb_composition,
        pg_carrier,
    })
}

/// Build the provisional structural T0 inputs and their matching profile-scoped
/// parameter ranges together, so the selected catalog versions and values
/// cannot drift between the two records. The caller supplies the MReB
/// composition; use the from_evidence convenience builder for the selected
/// 1,432-equivalent first-run point.
pub fn build_m1_provisional_founder_structural_t0_bundle(
    material_catalog: &MaterialCatalog,
    profile_id: ProfileId,
    membrane_material_version: u32,
    pg_material_version: u32,
    carrier_material_version: u32,
    mreb_composition: StructureComposition,
) -> Result<
    (M1FounderStructureT0Inputs, Vec<MaterialQuantityParameterRange>),
    M1FounderBaselineBuildError,
> {
    let mreb_material_version = provisional_mreb_material_version(&mreb_composition)?;
    let structural_inputs = build_m1_provisional_founder_structure_t0_inputs(
        material_catalog,
        membrane_material_version,
        pg_material_version,
        carrier_material_version,
        mreb_composition,
    )?;
    let parameter_ranges = m1_provisional_founder_structural_parameter_ranges(
        profile_id,
        membrane_material_version,
        pg_material_version,
        carrier_material_version,
        mreb_material_version,
    )?;
    Ok((structural_inputs, parameter_ranges))
}

/// The single first-run bundle for provisional structural inventories and
/// ATP reserve. It includes an evidence-bounded MReB scaffold composition and
/// matching range; no soluble MReB reserve is initialized. This is not a
/// complete Founder seed: genome, machinery, acquired-stock and capability
/// inputs remain owned by the strict Founder initializer caller.
pub struct M1FounderStructuralEnergyT0Bundle {
    pub structural_inputs: M1FounderStructureT0Inputs,
    pub structural_parameter_ranges: Vec<MaterialQuantityParameterRange>,
    pub atp_reserve: AtpReserve,
    pub atp_reserve_parameter: ConfigurationParameter<AmountOfSubstanceMol>,
}

/// Convenience first-run builder: selects the evidence-bounded MReB scaffold
/// point and builds the matching structural parameter range automatically.
pub fn build_m1_provisional_founder_structural_energy_t0_bundle_from_evidence(
    material_catalog: &MaterialCatalog,
    profile_id: ProfileId,
    membrane_material_version: u32,
    pg_material_version: u32,
    carrier_material_version: u32,
    mreb_material_version: u32,
) -> Result<M1FounderStructuralEnergyT0Bundle, M1FounderBaselineBuildError> {
    let mreb_composition = m1_provisional_founder_mreb_composition(
        material_catalog,
        mreb_material_version,
    )?;
    build_m1_provisional_founder_structural_energy_t0_bundle(
        material_catalog,
        profile_id,
        membrane_material_version,
        pg_material_version,
        carrier_material_version,
        mreb_composition,
    )
}

/// Assemble all currently assignable structural and energy T0 values together
/// against the exact material catalog versions and selected profile.
pub fn build_m1_provisional_founder_structural_energy_t0_bundle(
    material_catalog: &MaterialCatalog,
    profile_id: ProfileId,
    membrane_material_version: u32,
    pg_material_version: u32,
    carrier_material_version: u32,
    mreb_composition: StructureComposition,
) -> Result<M1FounderStructuralEnergyT0Bundle, M1FounderBaselineBuildError> {
    let (structural_inputs, structural_parameter_ranges) =
        build_m1_provisional_founder_structural_t0_bundle(
            material_catalog,
            profile_id.clone(),
            membrane_material_version,
            pg_material_version,
            carrier_material_version,
            mreb_composition,
        )?;
    let (atp_reserve, atp_reserve_parameter) =
        m1_provisional_founder_atp_reserve(profile_id)?;
    Ok(M1FounderStructuralEnergyT0Bundle {
        structural_inputs,
        structural_parameter_ranges,
        atp_reserve,
        atp_reserve_parameter,
    })
}
/// Construct the profile-scoped parameter ranges for the material quantities
/// selected by the provisional first-run structural configuration. These are
/// evidence-bearing bounds, not probability distributions or viability claims.
pub fn m1_provisional_founder_structural_parameter_ranges(
    profile_id: ProfileId,
    membrane_material_version: u32,
    pg_material_version: u32,
    carrier_material_version: u32,
    mreb_material_version: u32,
) -> Result<Vec<MaterialQuantityParameterRange>, M1FounderBaselineBuildError> {
    let range = |parameter_id: &str,
                 material_id: &str,
                 material_version: u32,
                 minimum: MaterialQuantity,
                 maximum: MaterialQuantity,
                 unit: &str,
                 rationale: &str,
                 evidence: ParameterEvidence|
     -> Result<MaterialQuantityParameterRange, M1FounderBaselineBuildError> {
        let interval = MaterialQuantityInterval::new(minimum, maximum)?;
        let provenance = ParameterProvenance::new(
            unit,
            "docs/research/M1-PROVISIONAL-FOUNDER-STARTING-CONFIGURATION-2026-12-12.md",
            rationale,
            profile_id.clone(),
        )?;
        Ok(MaterialQuantityParameterRange::new(
            ParameterId::new(parameter_id).expect("static M1 parameter ID"),
            MaterialDefinitionId::new(material_id).expect("static M1 material ID"),
            material_version,
            interval,
            provenance,
            evidence,
            true,
        )?)
    };

    Ok(vec![
        range(
            "parameter:m1-membrane-pg-family",
            M1_FOUNDER_MEMBRANE_PG_ID,
            membrane_material_version,
            MaterialQuantity::Count(9_648_000),
            MaterialQuantity::Count(13_467_000),
            "count",
            "67% PG-family allocation applied to the 14.4-20.1 million total membrane-lipid sensitivity interval.",
            ParameterEvidence::ModelDerived {
                derivation: "Two-leaflet surface-area estimate with 0.5-0.7 nm^2 lipid footprint and 67% provisional PG-family comparator fraction.".into(),
                assumptions: "The 67% fraction is held constant across the total-lipid sensitivity interval; exact lipid species and acyl chains remain unresolved.".into(),
            },
        )?,
        range(
            "parameter:m1-membrane-other-family",
            M1_FOUNDER_MEMBRANE_OTHER_ID,
            membrane_material_version,
            MaterialQuantity::Count(4_752_000),
            MaterialQuantity::Count(6_633_000),
            "count",
            "Remainder of the two-leaflet membrane-lipid sensitivity interval after the provisional 67% PG-family allocation.",
            ParameterEvidence::ModelDerived {
                derivation: "33% residual coarse-grained membrane-lipid-family allocation applied to the 14.4-20.1 million total lipid interval.".into(),
                assumptions: "This is an unresolved family aggregate, not a PE, cardiolipin or other exact lipid-species assignment.".into(),
            },
        )?,
        range(
            "parameter:m1-pg-sacculus-mass",
            M1_FOUNDER_PG_REPEAT_UNIT_ID,
            pg_material_version,
            MaterialQuantity::Mass(MassKg::new(1.72e-17)?),
            MaterialQuantity::Mass(MassKg::new(4.71e-17)?),
            "kg",
            "Model-derived full-PG mass interval from the dry-mass and amino-sugar comparator calculation.",
            ParameterEvidence::ProvisionalEstimate {
                rationale: "The 8.2% measured amino-sugar comparator is multiplied by an explicit approximate 2x peptide-stem/glycan mass conversion and the 105-287 fg dry-mass interval.".into(),
                uncertainty: "Low-to-moderate confidence; exact mDAP stem composition, crosslinking, hydration and full PG mass fraction are not measured for M1.".into(),
            },
        )?,
        range(
            "parameter:m1-pg-carrier-total",
            M1_FOUNDER_PG_CARRIER_ID,
            carrier_material_version,
            MaterialQuantity::Count(M1_FOUNDER_PG_CARRIER_TOTAL),
            MaterialQuantity::Count(M1_FOUNDER_PG_CARRIER_TOTAL),
            "count",
            "First-run point candidate for the finite total UndP/UndPP carrier pool; the available/engaged/recycling values partition this same total.",
            ParameterEvidence::ProvisionalEstimate {
                rationale: "150,000 carrier equivalents retained as a whole-cell bacterial comparator for the first experimental T0 point.".into(),
                uncertainty: "Low confidence; no M1-specific carrier census or measured interval is available. The equal bounds encode only the selected test point, not biological certainty.".into(),
            },
        )?,
        range(
            "parameter:m1-mreb-scaffold-subunits",
            M1_FOUNDER_MREB_ID,
            mreb_material_version,
            MaterialQuantity::Count(M1_FOUNDER_MREB_SCAFFOLD_MIN),
            MaterialQuantity::Count(M1_FOUNDER_MREB_SCAFFOLD_MAX),
            "count",
            "Two-strand monomer-equivalent estimate for the synthetic MReB-like scaffold; derived from native E. coli polymer number/length and antiparallel double-filament evidence.",
            ParameterEvidence::ModelDerived {
                derivation: "7.3 detected polymers per cell × 500 nm mean contour length ÷ 5.1 nm axial spacing × 2 antiparallel strands = 1,432 monomer equivalents; 328–690 nm mutant contour lengths propagate to 938–1,974 equivalents.".into(),
                assumptions: "E. coli K-12 is used only as a single-protein mechanism comparator. Transfer to synthetic M1 is uncertain; polymer bundles and M1-specific expression are not directly measured. No soluble MReB pool is initialized in this first T0 candidate.".into(),
            },
        )?,
    ])
}

/// Provisional architecture-only builder. It preserves the three approved
/// structures but deliberately leaves all material compositions, PG regional
/// allocation and the carrier pool unresolved. It cannot publish an M1 founder.
pub fn build_m1_founder_structures(
    materials: &OrganismMaterialState,
) -> Result<OrganismStructureState, M1FounderBaselineBuildError> {
    build_m1_founder_structures_inner(
        materials,
        StructureComposition::Unresolved,
        StructureComposition::Unresolved,
        None,
        mreb_assembly_composition(),
        PeptidoglycanCarrierContents::Unresolved,
    )
}

fn build_m1_founder_structures_inner(
    materials: &OrganismMaterialState,
    membrane_composition: StructureComposition,
    pg_composition: StructureComposition,
    pg_regional_allocations: Option<Vec<StructureRegionMaterialAllocation>>,
    mreb_composition: StructureComposition,
    pg_carrier: PeptidoglycanCarrierContents,
) -> Result<OrganismStructureState, M1FounderBaselineBuildError> {
    let membrane = StructureState::new(
        StructureId::new("structure:cytoplasmic-membrane").expect("static structure ID"),
        StructureKind::CytoplasmicMembrane,
        1,
        membrane_composition,
        StructuralIntegrity::Intact,
        StructuralFunction::Functional,
    )?
    .with_architecture(StructureArchitecture::CytoplasmicMembraneBilayer)?
    .with_surface_regions(vec![StructureSurfaceRegionState::new(
        "surface:whole",
        StructuralIntegrity::Intact,
        StructuralFunction::Functional,
    )?])?;

    let mut pg = StructureState::new(
        StructureId::new("structure:peptidoglycan-sacculus").expect("static structure ID"),
        StructureKind::PeptidoglycanSacculus,
        1,
        pg_composition,
        StructuralIntegrity::Intact,
        StructuralFunction::Functional,
    )?
    .with_architecture(StructureArchitecture::PeptidoglycanSacculusShell)?
    .with_surface_regions(vec![StructureSurfaceRegionState::new(
        "surface:whole",
        StructuralIntegrity::Intact,
        StructuralFunction::Functional,
    )?])?;
    if let Some(allocations) = pg_regional_allocations {
        pg = pg.with_regional_material_allocations(allocations)?;
    }

    let mreb = StructureState::new(
        StructureId::new("structure:mreb-cortical-assembly").expect("static structure ID"),
        StructureKind::InternalAssembly,
        1,
        mreb_composition,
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

    fn test_material(id: &str) -> crate::material::MaterialInventoryEntry {
        crate::material::MaterialInventoryEntry::new(
            crate::identity::MaterialDefinitionId::new(id).unwrap(),
            1,
            crate::quantity::MaterialQuantity::Count(1),
        ).unwrap()
    }

    fn test_carrier() -> PeptidoglycanCarrierContents {
        PeptidoglycanCarrierContents::Present(crate::organism::PeptidoglycanCarrierPool::new(
            crate::identity::MaterialDefinitionId::new(M1_FOUNDER_PG_CARRIER_ID).unwrap(),
            1,
            crate::quantity::MaterialQuantity::Count(1),
            crate::quantity::MaterialQuantity::Count(0),
            crate::quantity::MaterialQuantity::Count(0),
        ).unwrap())
    }

    fn empty_material_state() -> OrganismMaterialState {
        use crate::organism::{
            AcquiredMaterialContents, AcquiredMaterialInventory, AtpReserve,
            InternalResourceType, OrganismResourceState, ResourcePoolContents, ResourcePoolState,
        };
        let pools = InternalResourceType::ALL.into_iter()
            .map(|kind| ResourcePoolState::new(kind, ResourcePoolContents::ExplicitlyAbsent).unwrap())
            .collect();
        let resources = OrganismResourceState::new(
            pools, AtpReserve::new(crate::quantity::AmountOfSubstanceMol::new(0.0).unwrap()),
        ).unwrap();
        OrganismMaterialState::new(
            resources,
            AcquiredMaterialInventory::new(AcquiredMaterialContents::ExplicitlyAbsent).unwrap(),
        ).unwrap()
    }

    #[test]
    fn provisional_builder_preserves_architecture_without_inventing_structural_stocks() {
        use crate::{identity::ProfileId, organism::StructureArchitecture};
        let materials = empty_material_state();
        let structures = build_m1_founder_structures(&materials).unwrap();
        assert!(matches!(structures.pg_carrier(), PeptidoglycanCarrierContents::Unresolved));
        let OrganismStructureContents::Present(records) = structures.structures() else {
            panic!("the architecture-only structure set is present");
        };
        assert_eq!(records.len(), 3);
        assert_eq!(records[0].architecture(), Some(StructureArchitecture::CytoplasmicMembraneBilayer));
        assert_eq!(records[1].architecture(), Some(StructureArchitecture::PeptidoglycanSacculusShell));
        assert_eq!(records[2].architecture(), Some(StructureArchitecture::MreBLikeCorticalFilamentNetwork));
        assert!(records.iter().all(|record| matches!(record.composition(), StructureComposition::Unresolved)));
        assert!(records[1].regional_material_allocations().is_none());
        assert!(!structures.is_locally_resolved());

        let geometry = m1_founder_body_geometry(
            ProfileId::new("profile:m1-founder-baseline").unwrap(), 1,
        ).unwrap();
        assert_eq!(geometry.status(), GeometryStatus::Approved);
        assert_eq!(geometry.surface_regions().len(), 1);
        assert!((geometry.volume_cubic_metres() - M1_FOUNDER_VOLUME_CUBIC_METRES).abs() < 1.0e-30);
    }

    #[test]
    fn strict_builder_rejects_unresolved_composition_even_with_a_positive_carrier_fixture() {
        let materials = empty_material_state();
        let inputs = M1FounderStructureT0Inputs {
            membrane_composition: StructureComposition::Unresolved,
            peptidoglycan_composition: StructureComposition::Unresolved,
            pg_regional_material_allocations: Vec::new(),
            mreb_composition: StructureComposition::Unresolved,
            pg_carrier: test_carrier(),
        };
        assert!(matches!(
            build_m1_founder_structures_with_t0_inputs(&materials, inputs),
            Err(M1FounderBaselineBuildError::StructureCompositionUnresolved(StructureKind::CytoplasmicMembrane)),
        ));
    }

    #[test]
    fn strict_builder_requires_complete_positive_pg_region_partition() {
        let materials = empty_material_state();
        let inputs = M1FounderStructureT0Inputs {
            membrane_composition: StructureComposition::Present(vec![test_material("material:test-membrane")]),
            peptidoglycan_composition: StructureComposition::Present(vec![test_material("material:test-pg")]),
            pg_regional_material_allocations: Vec::new(),
            mreb_composition: StructureComposition::Present(vec![test_material("material:test-mreb")]),
            pg_carrier: test_carrier(),
        };
        assert!(matches!(
            build_m1_founder_structures_with_t0_inputs(&materials, inputs),
            Err(M1FounderBaselineBuildError::PgRegionalAllocationsUnresolved),
        ));
    }

    #[test]
    fn strict_builder_accepts_explicit_composition_and_conservative_pg_partition() {
        let materials = empty_material_state();
        let pg = test_material("material:test-pg");
        let inputs = M1FounderStructureT0Inputs {
            membrane_composition: StructureComposition::Present(vec![test_material("material:test-membrane")]),
            peptidoglycan_composition: StructureComposition::Present(vec![pg.clone()]),
            pg_regional_material_allocations: vec![StructureRegionMaterialAllocation::new(
                "surface:whole", vec![pg],
            ).unwrap()],
            mreb_composition: StructureComposition::Present(vec![test_material("material:test-mreb")]),
            pg_carrier: test_carrier(),
        };
        let structures = build_m1_founder_structures_with_t0_inputs(&materials, inputs).unwrap();
        assert!(structures.is_locally_resolved());
        let OrganismStructureContents::Present(records) = structures.structures() else {
            panic!("strict structure set is present");
        };
        assert_eq!(records[1].regional_material_allocations().unwrap().len(), 1);
    }
    #[test]
    fn provisional_t0_inputs_assign_membrane_pg_and_carrier_without_inventing_mreb() {
        let catalog = crate::m1_catalog::build_m1_reference_material_catalog(
            crate::identity::CatalogVersionId::new("catalog:m1-provisional-structure-test").unwrap(),
        ).unwrap();
        let inputs = build_m1_provisional_founder_structure_t0_inputs(
            &catalog,
            1,
            1,
            1,
            StructureComposition::Unresolved,
        ).unwrap();

        let StructureComposition::Present(membrane) = inputs.membrane_composition else {
            panic!("provisional membrane composition is explicit");
        };
        assert_eq!(membrane.len(), 2);
        let pg_lipid = membrane.iter().find(|entry|
            entry.material_id().as_str() == M1_FOUNDER_MEMBRANE_PG_ID
        ).unwrap();
        let other_lipid = membrane.iter().find(|entry|
            entry.material_id().as_str() == M1_FOUNDER_MEMBRANE_OTHER_ID
        ).unwrap();
        assert_eq!(pg_lipid.quantity(), MaterialQuantity::Count(11_256_000));
        assert_eq!(other_lipid.quantity(), MaterialQuantity::Count(5_544_000));
        assert_eq!(
            pg_lipid.quantity().checked_add(other_lipid.quantity()).unwrap(),
            MaterialQuantity::Count(16_800_000),
        );

        let StructureComposition::Present(pg) = inputs.peptidoglycan_composition else {
            panic!("provisional PG mass is explicit");
        };
        assert_eq!(pg.len(), 1);
        assert_eq!(
            pg[0].quantity(),
            MaterialQuantity::Mass(MassKg::new(3.28e-17).unwrap()),
        );
        assert_eq!(inputs.pg_regional_material_allocations.len(), 1);
        assert_eq!(inputs.pg_regional_material_allocations[0].region_id(), "surface:whole");
        assert_eq!(
            inputs.pg_regional_material_allocations[0].materials(),
            pg.as_slice(),
        );

        let PeptidoglycanCarrierContents::Present(carrier) = inputs.pg_carrier else {
            panic!("provisional PG carrier pool is explicit");
        };
        assert_eq!(carrier.total().unwrap(), MaterialQuantity::Count(150_000));
        assert_eq!(carrier.available(), MaterialQuantity::Count(150_000));
        assert_eq!(carrier.engaged(), MaterialQuantity::Count(0));
        assert_eq!(carrier.recovery_recycling(), MaterialQuantity::Count(0));
        assert!(matches!(inputs.mreb_composition, StructureComposition::Unresolved));
    }

    #[test]
    fn provisional_t0_inputs_require_exact_material_catalog_versions() {
        let catalog = crate::m1_catalog::build_m1_reference_material_catalog(
            crate::identity::CatalogVersionId::new("catalog:m1-provisional-version-test").unwrap(),
        ).unwrap();
        assert!(matches!(
            build_m1_provisional_founder_structure_t0_inputs(
                &catalog,
                2,
                1,
                1,
                StructureComposition::Unresolved,
            ),
            Err(M1FounderBaselineBuildError::MaterialIdentityUnavailable {
                material_version: 2,
                ..
            })
        ));
    }

    #[test]
    fn structural_energy_bundle_combines_exact_catalog_structures_ranges_and_atp() {
        let catalog = crate::m1_catalog::build_m1_reference_material_catalog(
            crate::identity::CatalogVersionId::new("catalog:m1-structural-energy-bundle-test").unwrap(),
        ).unwrap();
        let profile_id = ProfileId::new("profile:m1-structural-energy-bundle-test").unwrap();
        let bundle = build_m1_provisional_founder_structural_energy_t0_bundle_from_evidence(
            &catalog, profile_id.clone(), 1, 1, 1, 1,
        ).unwrap();
        assert_eq!(bundle.structural_parameter_ranges.len(), 5);
        assert_eq!(bundle.atp_reserve.amount().value(), M1_FOUNDER_ATP_RESERVE_MOL);
        assert_eq!(
            bundle.atp_reserve_parameter.value().unwrap().value(),
            bundle.atp_reserve.amount().value(),
        );
        assert_eq!(bundle.atp_reserve_parameter.provenance().profile_scope(), &profile_id);
        let StructureComposition::Present(mreb_entries) = bundle.structural_inputs.mreb_composition else {
            panic!("provisional MReB scaffold composition is present");
        };
        assert_eq!(mreb_entries.len(), 1);
        assert_eq!(mreb_entries[0].material_id().as_str(), M1_FOUNDER_MREB_ID);
        assert_eq!(mreb_entries[0].quantity(), MaterialQuantity::Count(M1_FOUNDER_MREB_SCAFFOLD_EQUIVALENTS));
        let PeptidoglycanCarrierContents::Present(carrier) = bundle.structural_inputs.pg_carrier else {
            panic!("provisional carrier pool is present");
        };
        assert_eq!(carrier.total().unwrap(), MaterialQuantity::Count(M1_FOUNDER_PG_CARRIER_TOTAL));
    }
    #[test]
    fn provisional_structural_parameter_ranges_are_profile_scoped_and_evidence_complete() {
        use crate::{configuration::RunParameterSet, identity::ProfileId};
        let profile_id = ProfileId::new("profile:m1-provisional-ranges").unwrap();
        let ranges = m1_provisional_founder_structural_parameter_ranges(
            profile_id.clone(),
            1,
            1,
            1,
            1,
        ).unwrap();

        assert_eq!(ranges.len(), 5);
        assert_eq!(ranges.profile_id().unwrap(), &profile_id);
        ranges.validate_for_run().unwrap();
        assert!(ranges.iter().all(|range| range.is_required()));
        assert!(ranges.iter().any(|range|
            range.material_id().as_str() == M1_FOUNDER_MEMBRANE_PG_ID
                && range.interval().minimum() == MaterialQuantity::Count(9_648_000)
                && range.interval().maximum() == MaterialQuantity::Count(13_467_000)
        ));
        assert!(ranges.iter().any(|range|
            range.material_id().as_str() == M1_FOUNDER_MEMBRANE_OTHER_ID
                && range.interval().minimum() == MaterialQuantity::Count(4_752_000)
                && range.interval().maximum() == MaterialQuantity::Count(6_633_000)
        ));
        assert!(ranges.iter().any(|range|
            range.material_id().as_str() == M1_FOUNDER_PG_REPEAT_UNIT_ID
                && range.interval().minimum() == MaterialQuantity::Mass(MassKg::new(1.72e-17).unwrap())
                && range.interval().maximum() == MaterialQuantity::Mass(MassKg::new(4.71e-17).unwrap())
        ));
        assert!(ranges.iter().any(|range|
            range.material_id().as_str() == M1_FOUNDER_PG_CARRIER_ID
                && range.interval().minimum() == MaterialQuantity::Count(150_000)
                && range.interval().maximum() == MaterialQuantity::Count(150_000)
        ));
        assert!(ranges.iter().any(|range|
            range.material_id().as_str() == M1_FOUNDER_MREB_ID
                && range.interval().minimum() == MaterialQuantity::Count(M1_FOUNDER_MREB_SCAFFOLD_MIN)
                && range.interval().maximum() == MaterialQuantity::Count(M1_FOUNDER_MREB_SCAFFOLD_MAX)
        ));
    }

    #[test]
    fn provisional_mreb_composition_uses_double_strand_count_and_exact_catalog_version() {
        let catalog = crate::m1_catalog::build_m1_reference_material_catalog(
            crate::identity::CatalogVersionId::new("catalog:m1-mreb-t0-test").unwrap(),
        ).unwrap();
        let composition = m1_provisional_founder_mreb_composition(&catalog, 1).unwrap();
        let StructureComposition::Present(entries) = composition else {
            panic!("provisional MReB composition is present");
        };
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].material_id().as_str(), M1_FOUNDER_MREB_ID);
        assert_eq!(entries[0].material_version(), 1);
        assert_eq!(
            entries[0].quantity(),
            MaterialQuantity::Count(M1_FOUNDER_MREB_SCAFFOLD_EQUIVALENTS)
        );
        assert_eq!(M1_FOUNDER_MREB_SCAFFOLD_EQUIVALENTS, 1_432);
        assert_eq!(M1_FOUNDER_MREB_SCAFFOLD_MIN, 938);
        assert_eq!(M1_FOUNDER_MREB_SCAFFOLD_MAX, 1_974);
        assert!(matches!(
            m1_provisional_founder_mreb_composition(&catalog, 2),
            Err(M1FounderBaselineBuildError::MaterialIdentityUnavailable { material_version: 2, .. })
        ));
    }

    #[test]
    fn provisional_structural_bundle_rejects_unresolved_mreb_composition() {
        let catalog = crate::m1_catalog::build_m1_reference_material_catalog(
            crate::identity::CatalogVersionId::new("catalog:m1-mreb-unresolved-test").unwrap(),
        ).unwrap();
        assert!(matches!(
            build_m1_provisional_founder_structural_t0_bundle(
                &catalog,
                ProfileId::new("profile:m1-mreb-unresolved-test").unwrap(),
                1, 1, 1,
                StructureComposition::Unresolved,
            ),
            Err(M1FounderBaselineBuildError::MrebCompositionInvalid)
        ));
    }

}
