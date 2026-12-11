//! Versioned material definitions and identity-preserving inventory entries.
//!
//! This layer deliberately does not classify or prescribe the ten internal
//! resource types. A material definition identifies a modeled substance;
//! whether and how it is usable is specified by other approved contracts.
//! Scientific traceability: EVO-MAT-001. See `docs/DECISION-STATUS-REGISTER.md`.

use crate::{
    identity::{CatalogVersionId, MaterialDefinitionId},
    quantity::{MassDensityKgPerCubicMetre, MaterialQuantity, PressurePascal, StressPascal, TemperatureKelvin},
};
use std::{collections::HashSet, fmt};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaterialDefinitionError {
    EmptyDisplayName,
    ZeroVersion,
    EmptyDensitySource,
    EmptyUncertaintyRationale,
    InvalidDensityRange,
    EmptyChemicalIdentity,
    EmptyElementalStoichiometry,
    EmptyElementSymbol,
    InvalidStoichiometricAmount,
    EmptyHeterogeneousComposition,
    InvalidConstituentMassFraction,
    CompleteCompositionDoesNotSumToOne,
    PartialCompositionExceedsOne,
    EmptyElementalMassComposition,
    DuplicateElementalMassFraction,
    ElementalMassCompositionDoesNotSumToOne,
    EmptyElementalMassCompositionSource,
    EmptyElementalMassCompositionContext,
}

impl fmt::Display for MaterialDefinitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDisplayName => f.write_str("material display name must not be empty"),
            Self::ZeroVersion => {
                f.write_str("material definition version must be greater than zero")
            }
            Self::EmptyDensitySource => f.write_str("material density source must not be empty"),
            Self::EmptyUncertaintyRationale => {
                f.write_str("unreported density uncertainty requires an explicit rationale")
            }
            Self::InvalidDensityRange => {
                f.write_str("density uncertainty range must contain the stated density")
            }
            Self::EmptyChemicalIdentity => f.write_str("chemical identity must not be empty"),
            Self::EmptyElementSymbol => f.write_str("element symbol must not be empty"),
            Self::EmptyElementalStoichiometry => {
                f.write_str("elemental stoichiometry must contain at least one element")
            }
            Self::InvalidStoichiometricAmount => {
                f.write_str("elemental stoichiometric amount must be finite and positive")
            }
            Self::EmptyHeterogeneousComposition => f.write_str(
                "heterogeneous composition must contain at least one characterized constituent",
            ),
            Self::InvalidConstituentMassFraction => {
                f.write_str("constituent mass fraction must be finite and within [0, 1]")
            }
            Self::CompleteCompositionDoesNotSumToOne => {
                f.write_str("complete heterogeneous composition must sum to one by mass")
            }
            Self::PartialCompositionExceedsOne => {
                f.write_str("characterized constituent mass fractions must not exceed one")
            }
            Self::EmptyElementalMassComposition => f.write_str("elemental mass composition must contain at least one element"),
            Self::DuplicateElementalMassFraction => f.write_str("elemental mass composition must not repeat an element"),
            Self::ElementalMassCompositionDoesNotSumToOne => f.write_str("complete elemental mass composition must sum to one"),
            Self::EmptyElementalMassCompositionSource => f.write_str("elemental mass composition requires a source reference"),
            Self::EmptyElementalMassCompositionContext => f.write_str("elemental mass composition requires an evidence context"),
        }
    }
}

impl std::error::Error for MaterialDefinitionError {}

/// Composition detail is deliberately profile-appropriate: chemical identity
/// may be sufficient, while heterogeneous materials identify versioned
/// constituent materials and their characterized mass fractions.
#[derive(Debug, Clone, PartialEq)]
pub enum MaterialComposition {
    ChemicallyDefined(ChemicalComposition),
    Heterogeneous(HeterogeneousComposition),
}

/// A chemically defined material need not carry a full molecular model.
/// Elemental stoichiometry is optional and is recorded only when required.
#[derive(Debug, Clone, PartialEq)]
pub struct ChemicalComposition {
    identity: String,
    elemental_stoichiometry: Option<Vec<ElementalStoichiometricAmount>>,
    elemental_mass_composition: Option<ElementalMassComposition>,
}

impl ChemicalComposition {
    pub fn new(
        identity: impl Into<String>,
        elemental_stoichiometry: Option<Vec<ElementalStoichiometricAmount>>,
    ) -> Result<Self, MaterialDefinitionError> {
        let identity = identity.into();
        if identity.trim().is_empty() {
            return Err(MaterialDefinitionError::EmptyChemicalIdentity);
        }
        if let Some(elements) = &elemental_stoichiometry {
            if elements.is_empty() {
                return Err(MaterialDefinitionError::EmptyElementalStoichiometry);
            }
        }
        Ok(Self {
            identity,
            elemental_stoichiometry,
            elemental_mass_composition: None,
        })
    }

    pub fn identity(&self) -> &str {
        &self.identity
    }
    pub fn elemental_stoichiometry(&self) -> Option<&[ElementalStoichiometricAmount]> {
        self.elemental_stoichiometry.as_deref()
    }
    pub fn elemental_mass_composition(&self) -> Option<&ElementalMassComposition> {
        self.elemental_mass_composition.as_ref()
    }
    pub fn with_elemental_mass_composition(mut self, composition: ElementalMassComposition) -> Self {
        self.elemental_mass_composition = Some(composition);
        self
    }
}

/// Complete elemental composition on a mass basis. This is a separately
/// declared representation; it does not infer molecular weights or convert
/// molar stoichiometry into mass fractions.
#[derive(Debug, Clone, PartialEq)]
pub struct ElementalMassComposition {
    fractions: Vec<ElementalMassFraction>,
    source: String,
    context: String,
}

impl ElementalMassComposition {
    pub fn new(
        fractions: Vec<ElementalMassFraction>,
        source: impl Into<String>,
        context: impl Into<String>,
    ) -> Result<Self, MaterialDefinitionError> {
        if fractions.is_empty() { return Err(MaterialDefinitionError::EmptyElementalMassComposition); }
        let source = source.into();
        let context = context.into();
        if source.trim().is_empty() { return Err(MaterialDefinitionError::EmptyElementalMassCompositionSource); }
        if context.trim().is_empty() { return Err(MaterialDefinitionError::EmptyElementalMassCompositionContext); }
        let mut symbols = HashSet::with_capacity(fractions.len());
        let total: f64 = fractions.iter().map(|entry| entry.mass_fraction().value()).sum();
        for entry in &fractions {
            if !symbols.insert(entry.element_symbol().to_owned()) {
                return Err(MaterialDefinitionError::DuplicateElementalMassFraction);
            }
        }
        if !total.is_finite() || (total - 1.0).abs() > 1e-9 {
            return Err(MaterialDefinitionError::ElementalMassCompositionDoesNotSumToOne);
        }
        Ok(Self { fractions, source, context })
    }
    pub fn fractions(&self) -> &[ElementalMassFraction] { &self.fractions }
    pub fn source(&self) -> &str { &self.source }
    pub fn context(&self) -> &str { &self.context }
}

/// Element symbol and directly characterized fraction of material mass.
#[derive(Debug, Clone, PartialEq)]
pub struct ElementalMassFraction {
    element_symbol: String,
    mass_fraction: MaterialMassFraction,
}

impl ElementalMassFraction {
    pub fn new(element_symbol: impl Into<String>, mass_fraction: MaterialMassFraction) -> Result<Self, MaterialDefinitionError> {
        let element_symbol = element_symbol.into();
        if element_symbol.trim().is_empty() { return Err(MaterialDefinitionError::EmptyElementSymbol); }
        Ok(Self { element_symbol, mass_fraction })
    }
    pub fn element_symbol(&self) -> &str { &self.element_symbol }
    pub const fn mass_fraction(&self) -> MaterialMassFraction { self.mass_fraction }
}

/// Element symbol and stoichiometric amount. This is not a molecular
/// structure or reaction model.
#[derive(Debug, Clone, PartialEq)]
pub struct ElementalStoichiometricAmount {
    element_symbol: String,
    amount: f64,
}

impl ElementalStoichiometricAmount {
    pub fn new(
        element_symbol: impl Into<String>,
        amount: f64,
    ) -> Result<Self, MaterialDefinitionError> {
        let element_symbol = element_symbol.into();
        if element_symbol.trim().is_empty() {
            return Err(MaterialDefinitionError::EmptyElementSymbol);
        }
        if !amount.is_finite() || amount <= 0.0 {
            return Err(MaterialDefinitionError::InvalidStoichiometricAmount);
        }
        Ok(Self {
            element_symbol,
            amount,
        })
    }

    pub fn element_symbol(&self) -> &str {
        &self.element_symbol
    }
    pub const fn amount(&self) -> f64 {
        self.amount
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompositionCharacterization {
    Complete,
    Partial,
}

/// Typed dimensionless mass fraction used by heterogeneous compositions.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct MaterialMassFraction(f64);

impl MaterialMassFraction {
    pub fn new(value: f64) -> Result<Self, MaterialDefinitionError> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return Err(MaterialDefinitionError::InvalidConstituentMassFraction);
        }
        Ok(Self(value))
    }

    pub const fn value(self) -> f64 {
        self.0
    }
}

/// A constituent reference is pinned to a material definition version.
/// Fractions are by mass; biological usability is deliberately not encoded
/// here and must be represented by separate profile/organism rules.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialConstituentFraction {
    material_id: MaterialDefinitionId,
    material_version: u32,
    mass_fraction: MaterialMassFraction,
}

impl MaterialConstituentFraction {
    pub fn new(
        material_id: MaterialDefinitionId,
        material_version: u32,
        mass_fraction: MaterialMassFraction,
    ) -> Result<Self, MaterialDefinitionError> {
        if material_version == 0 {
            return Err(MaterialDefinitionError::ZeroVersion);
        }
        Ok(Self {
            material_id,
            material_version,
            mass_fraction,
        })
    }

    pub fn material_id(&self) -> &MaterialDefinitionId {
        &self.material_id
    }
    pub const fn material_version(&self) -> u32 {
        self.material_version
    }
    pub const fn mass_fraction(&self) -> MaterialMassFraction {
        self.mass_fraction
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HeterogeneousComposition {
    characterization: CompositionCharacterization,
    constituents: Vec<MaterialConstituentFraction>,
}

impl HeterogeneousComposition {
    pub fn new(
        characterization: CompositionCharacterization,
        constituents: Vec<MaterialConstituentFraction>,
    ) -> Result<Self, MaterialDefinitionError> {
        if constituents.is_empty() {
            return Err(MaterialDefinitionError::EmptyHeterogeneousComposition);
        }
        let total: f64 = constituents.iter().map(|c| c.mass_fraction().value()).sum();
        if !total.is_finite() || total > 1.0 + 1e-9 {
            return Err(MaterialDefinitionError::PartialCompositionExceedsOne);
        }
        match characterization {
            CompositionCharacterization::Complete if (total - 1.0).abs() > 1e-9 => {
                return Err(MaterialDefinitionError::CompleteCompositionDoesNotSumToOne);
            }
            CompositionCharacterization::Partial => {}
            CompositionCharacterization::Complete => {}
        }
        Ok(Self {
            characterization,
            constituents,
        })
    }

    pub const fn characterization(&self) -> CompositionCharacterization {
        self.characterization
    }
    pub fn constituents(&self) -> &[MaterialConstituentFraction] {
        &self.constituents
    }
}

/// Immutable catalog definition. A changed definition receives a new version;
/// historical runs retain their original ID/version reference.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialDefinition {
    id: MaterialDefinitionId,
    version: u32,
    display_name: String,
    composition: Option<MaterialComposition>,
}

impl MaterialDefinition {
    pub fn new(
        id: MaterialDefinitionId,
        version: u32,
        display_name: impl Into<String>,
    ) -> Result<Self, MaterialDefinitionError> {
        let display_name = display_name.into();
        if display_name.trim().is_empty() {
            return Err(MaterialDefinitionError::EmptyDisplayName);
        }
        if version == 0 {
            return Err(MaterialDefinitionError::ZeroVersion);
        }
        Ok(Self {
            id,
            version,
            display_name,
            composition: None,
        })
    }

    pub fn id(&self) -> &MaterialDefinitionId {
        &self.id
    }

    pub const fn version(&self) -> u32 {
        self.version
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    pub fn composition(&self) -> Option<&MaterialComposition> {
        self.composition.as_ref()
    }

    pub fn with_composition(mut self, composition: MaterialComposition) -> Self {
        self.composition = Some(composition);
        self
    }
}

/// The declared semantic basis of a density value. These bases are not
/// interchangeable: pure-substance reference density is not particulate bulk
/// density, packing fraction, or mixture/solution density.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialDensityBasis {
    PureSubstanceReference,
    ParticulateBulk,
    EffectiveAggregate,
    MixtureOrSolution,
}

/// Physical phase to which a material density value applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialPhase {
    Aqueous,
    Liquid,
    Gas,
    Solid,
    Mixed,
}

/// Explicit uncertainty metadata for a sourced density value.
#[derive(Debug, Clone, PartialEq)]
pub enum DensityUncertainty {
    Range {
        minimum: MassDensityKgPerCubicMetre,
        maximum: MassDensityKgPerCubicMetre,
    },
    NotReported {
        rationale: String,
    },
}

impl DensityUncertainty {
    pub fn range(
        minimum: MassDensityKgPerCubicMetre,
        maximum: MassDensityKgPerCubicMetre,
        stated_density: MassDensityKgPerCubicMetre,
    ) -> Result<Self, MaterialDefinitionError> {
        if minimum.value() > maximum.value()
            || stated_density.value() < minimum.value()
            || stated_density.value() > maximum.value()
        {
            return Err(MaterialDefinitionError::InvalidDensityRange);
        }
        Ok(Self::Range { minimum, maximum })
    }

    pub fn not_reported(rationale: impl Into<String>) -> Result<Self, MaterialDefinitionError> {
        let rationale = rationale.into();
        if rationale.trim().is_empty() {
            return Err(MaterialDefinitionError::EmptyUncertaintyRationale);
        }
        Ok(Self::NotReported { rationale })
    }
}

/// Version-pinned material density metadata. This record does not itself
/// authorize a mass-to-volume conversion: callers must select a compatible
/// density basis and apply the profile's approved volume convention.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialDensityProperty {
    material_id: MaterialDefinitionId,
    material_version: u32,
    density: MassDensityKgPerCubicMetre,
    basis: MaterialDensityBasis,
    phase: MaterialPhase,
    reference_temperature: TemperatureKelvin,
    reference_pressure: PressurePascal,
    source: String,
    uncertainty: DensityUncertainty,
}

impl MaterialDensityProperty {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        material_id: MaterialDefinitionId,
        material_version: u32,
        density: MassDensityKgPerCubicMetre,
        basis: MaterialDensityBasis,
        phase: MaterialPhase,
        reference_temperature: TemperatureKelvin,
        reference_pressure: PressurePascal,
        source: impl Into<String>,
        uncertainty: DensityUncertainty,
    ) -> Result<Self, MaterialDefinitionError> {
        let source = source.into();
        if material_version == 0 {
            return Err(MaterialDefinitionError::ZeroVersion);
        }
        if source.trim().is_empty() {
            return Err(MaterialDefinitionError::EmptyDensitySource);
        }
        if let DensityUncertainty::Range { minimum, maximum } = &uncertainty {
            if minimum.value() > density.value()
                || density.value() > maximum.value()
                || minimum.value() > maximum.value()
            {
                return Err(MaterialDefinitionError::InvalidDensityRange);
            }
        }
        Ok(Self {
            material_id,
            material_version,
            density,
            basis,
            phase,
            reference_temperature,
            reference_pressure,
            source,
            uncertainty,
        })
    }

    pub fn material_id(&self) -> &MaterialDefinitionId {
        &self.material_id
    }

    pub const fn material_version(&self) -> u32 {
        self.material_version
    }

    pub const fn density(&self) -> MassDensityKgPerCubicMetre {
        self.density
    }

    pub const fn basis(&self) -> MaterialDensityBasis {
        self.basis
    }

    pub const fn phase(&self) -> MaterialPhase {
        self.phase
    }

    pub const fn reference_temperature(&self) -> TemperatureKelvin {
        self.reference_temperature
    }

    pub const fn reference_pressure(&self) -> PressurePascal {
        self.reference_pressure
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn uncertainty(&self) -> &DensityUncertainty {
        &self.uncertainty
    }
}

/// Failure mode to which a strength threshold applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MechanicalFailureMode { Tensile, Compressive }

/// Provenance class for a failure-strength value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureStrengthEvidenceClass { Direct, Inferred, Estimated }

/// Explicit uncertainty for a failure-strength estimate.
#[derive(Debug, Clone, PartialEq)]
pub enum FailureStrengthUncertainty {
    Range { minimum: StressPascal, maximum: StressPascal },
    NotEstablished { rationale: String },
}

/// Version-pinned strength for one material/assembly and loading mode.
#[derive(Debug, Clone, PartialEq)]
pub struct MechanicalFailureStrengthProperty {
    material_id: MaterialDefinitionId,
    material_version: u32,
    failure_mode: MechanicalFailureMode,
    strength: StressPascal,
    evidence_class: FailureStrengthEvidenceClass,
    sources: Vec<String>,
    physical_context: String,
    derivation_method: String,
    assumptions: Vec<String>,
    uncertainty: FailureStrengthUncertainty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MechanicalFailureStrengthError {
    ZeroMaterialVersion, EmptySources, EmptySource, EmptyPhysicalContext,
    EmptyDerivationMethod, EmptyAssumptions, EmptyAssumption,
    InvalidUncertaintyRange, EmptyUncertaintyRationale,
}

impl MechanicalFailureStrengthProperty {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        material_id: MaterialDefinitionId, material_version: u32,
        failure_mode: MechanicalFailureMode, strength: StressPascal,
        evidence_class: FailureStrengthEvidenceClass, sources: Vec<String>,
        physical_context: impl Into<String>, derivation_method: impl Into<String>,
        assumptions: Vec<String>, uncertainty: FailureStrengthUncertainty,
    ) -> Result<Self, MechanicalFailureStrengthError> {
        if material_version == 0 { return Err(MechanicalFailureStrengthError::ZeroMaterialVersion); }
        if sources.is_empty() { return Err(MechanicalFailureStrengthError::EmptySources); }
        if sources.iter().any(|v| v.trim().is_empty()) { return Err(MechanicalFailureStrengthError::EmptySource); }
        let physical_context = physical_context.into();
        if physical_context.trim().is_empty() { return Err(MechanicalFailureStrengthError::EmptyPhysicalContext); }
        let derivation_method = derivation_method.into();
        if derivation_method.trim().is_empty() { return Err(MechanicalFailureStrengthError::EmptyDerivationMethod); }
        if assumptions.is_empty() { return Err(MechanicalFailureStrengthError::EmptyAssumptions); }
        if assumptions.iter().any(|v| v.trim().is_empty()) { return Err(MechanicalFailureStrengthError::EmptyAssumption); }
        match &uncertainty {
            FailureStrengthUncertainty::Range { minimum, maximum }
                if minimum.value() > strength.value() || strength.value() > maximum.value() || minimum.value() > maximum.value() =>
                    return Err(MechanicalFailureStrengthError::InvalidUncertaintyRange),
            FailureStrengthUncertainty::NotEstablished { rationale } if rationale.trim().is_empty() =>
                    return Err(MechanicalFailureStrengthError::EmptyUncertaintyRationale),
            _ => {}
        }
        Ok(Self { material_id, material_version, failure_mode, strength, evidence_class, sources, physical_context, derivation_method, assumptions, uncertainty })
    }
    pub fn material_id(&self) -> &MaterialDefinitionId { &self.material_id }
    pub const fn material_version(&self) -> u32 { self.material_version }
    pub const fn failure_mode(&self) -> MechanicalFailureMode { self.failure_mode }
    pub const fn strength(&self) -> StressPascal { self.strength }
    pub const fn evidence_class(&self) -> FailureStrengthEvidenceClass { self.evidence_class }
    pub fn sources(&self) -> &[String] { &self.sources }
    pub fn physical_context(&self) -> &str { &self.physical_context }
    pub fn derivation_method(&self) -> &str { &self.derivation_method }
    pub fn assumptions(&self) -> &[String] { &self.assumptions }
    pub fn uncertainty(&self) -> &FailureStrengthUncertainty { &self.uncertainty }
}

/// Quantity of one specific material definition at a particular owner/location.
/// This record does not itself mutate an inventory or transfer matter. Its
/// material ID/version pair is a catalog reference; resolving that reference
/// requires the catalog owner and is deliberately not guessed here.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialInventoryEntry {
    material_id: MaterialDefinitionId,
    material_version: u32,
    quantity: MaterialQuantity,
}

impl MaterialInventoryEntry {
    pub fn new(
        material_id: MaterialDefinitionId,
        material_version: u32,
        quantity: MaterialQuantity,
    ) -> Result<Self, MaterialDefinitionError> {
        if material_version == 0 {
            return Err(MaterialDefinitionError::ZeroVersion);
        }
        Ok(Self {
            material_id,
            material_version,
            quantity,
        })
    }

    pub fn material_id(&self) -> &MaterialDefinitionId {
        &self.material_id
    }

    pub const fn material_version(&self) -> u32 {
        self.material_version
    }

    pub const fn quantity(&self) -> MaterialQuantity {
        self.quantity
    }
}

/// Immutable, version-pinned material catalogue. Definitions and density
/// properties are resolved by exact material ID/version; no latest-version
/// fallback or implicit property selection is provided.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialCatalog {
    version_id: CatalogVersionId,
    definitions: Vec<MaterialDefinition>,
    density_properties: Vec<MaterialDensityProperty>,
    failure_strength_properties: Vec<MechanicalFailureStrengthProperty>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaterialCatalogError {
    DuplicateDefinition {
        material_id: MaterialDefinitionId,
        material_version: u32,
    },
    DensityPropertyReferencesUnknownDefinition {
        material_id: MaterialDefinitionId,
        material_version: u32,
    },
    InventoryReferencesUnknownDefinition {
        material_id: MaterialDefinitionId,
        material_version: u32,
    },
    CompositionReferencesUnknownDefinition {
        material_id: MaterialDefinitionId,
        material_version: u32,
    },
    CompositionCycle {
        material_id: MaterialDefinitionId,
        material_version: u32,
    },
    FailureStrengthReferencesUnknownDefinition { material_id: MaterialDefinitionId, material_version: u32 },
    DuplicateFailureStrengthProperty { material_id: MaterialDefinitionId, material_version: u32, failure_mode: MechanicalFailureMode },
}

impl fmt::Display for MaterialCatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateDefinition {
                material_id,
                material_version,
            } => write!(
                f,
                "material catalogue contains duplicate definition {material_id} version {material_version}"
            ),
            Self::DensityPropertyReferencesUnknownDefinition {
                material_id,
                material_version,
            } => write!(
                f,
                "density property references unknown material definition {material_id} version {material_version}"
            ),
            Self::InventoryReferencesUnknownDefinition {
                material_id,
                material_version,
            } => write!(
                f,
                "inventory references unknown material definition {material_id} version {material_version}"
            ),
            Self::CompositionReferencesUnknownDefinition { material_id, material_version } => write!(
                f,
                "composition references unknown material definition {material_id} version {material_version}"
            ),
            Self::CompositionCycle { material_id, material_version } => write!(
                f,
                "material composition contains a cycle through {material_id} version {material_version}"
            ),
            Self::FailureStrengthReferencesUnknownDefinition { material_id, material_version } => write!(f, "failure strength references unknown material definition {material_id} version {material_version}"),
            Self::DuplicateFailureStrengthProperty { material_id, material_version, failure_mode } => write!(f, "duplicate {failure_mode:?} failure strength for {material_id} version {material_version}"),
        }
    }
}

impl std::error::Error for MaterialCatalogError {}

/// Validates the composition-reference graph without flattening its hierarchy.
/// Exact (ID, version) pairs are graph nodes; an active-path revisit is a cycle.
fn validate_composition_acyclic(
    definition: &MaterialDefinition,
    definitions: &[MaterialDefinition],
    active_path: &mut HashSet<(MaterialDefinitionId, u32)>,
    fully_checked: &mut HashSet<(MaterialDefinitionId, u32)>,
) -> Result<(), MaterialCatalogError> {
    let key = (definition.id().clone(), definition.version());
    if fully_checked.contains(&key) {
        return Ok(());
    }
    if !active_path.insert(key.clone()) {
        return Err(MaterialCatalogError::CompositionCycle {
            material_id: key.0,
            material_version: key.1,
        });
    }

    if let Some(MaterialComposition::Heterogeneous(composition)) = definition.composition() {
        for constituent in composition.constituents() {
            let child_key = (
                constituent.material_id().clone(),
                constituent.material_version(),
            );
            if fully_checked.contains(&child_key) {
                continue;
            }
            let child = definitions
                .iter()
                .find(|candidate| {
                    candidate.id() == &child_key.0 && candidate.version() == child_key.1
                })
                .expect("composition references were validated before cycle checking");
            validate_composition_acyclic(child, definitions, active_path, fully_checked)?;
        }
    }

    active_path.remove(&key);
    fully_checked.insert(key);
    Ok(())
}

impl MaterialCatalog {
    pub fn new(
        version_id: CatalogVersionId,
        definitions: Vec<MaterialDefinition>,
        density_properties: Vec<MaterialDensityProperty>,
    ) -> Result<Self, MaterialCatalogError> {
        let mut seen_definitions = HashSet::with_capacity(definitions.len());
        for definition in &definitions {
            let key = (definition.id().clone(), definition.version());
            if !seen_definitions.insert(key) {
                return Err(MaterialCatalogError::DuplicateDefinition {
                    material_id: definition.id().clone(),
                    material_version: definition.version(),
                });
            }
        }

        for property in &density_properties {
            let definition_exists = definitions.iter().any(|definition| {
                definition.id() == property.material_id()
                    && definition.version() == property.material_version()
            });
            if !definition_exists {
                return Err(
                    MaterialCatalogError::DensityPropertyReferencesUnknownDefinition {
                        material_id: property.material_id().clone(),
                        material_version: property.material_version(),
                    },
                );
            }
        }

        for definition in &definitions {
            if let Some(MaterialComposition::Heterogeneous(composition)) = definition.composition()
            {
                for constituent in composition.constituents() {
                    let exists = definitions.iter().any(|candidate| {
                        candidate.id() == constituent.material_id()
                            && candidate.version() == constituent.material_version()
                    });
                    if !exists {
                        return Err(
                            MaterialCatalogError::CompositionReferencesUnknownDefinition {
                                material_id: constituent.material_id().clone(),
                                material_version: constituent.material_version(),
                            },
                        );
                    }
                }
            }
        }

        let mut fully_checked = HashSet::with_capacity(definitions.len());
        let mut active_path = HashSet::new();
        for definition in &definitions {
            validate_composition_acyclic(
                definition,
                &definitions,
                &mut active_path,
                &mut fully_checked,
            )?;
        }

        Ok(Self {
            version_id,
            definitions,
            density_properties,
            failure_strength_properties: Vec::new(),
        })
    }

    /// Attach evidence-backed strengths to this immutable catalog.
    pub fn with_failure_strength_properties(
        mut self, properties: Vec<MechanicalFailureStrengthProperty>,
    ) -> Result<Self, MaterialCatalogError> {
        let mut seen = HashSet::with_capacity(properties.len());
        for property in &properties {
            let key = (property.material_id().clone(), property.material_version(), property.failure_mode());
            if !seen.insert(key.clone()) {
                return Err(MaterialCatalogError::DuplicateFailureStrengthProperty {
                    material_id: key.0, material_version: key.1, failure_mode: key.2,
                });
            }
            if self.resolve_definition(property.material_id(), property.material_version()).is_none() {
                return Err(MaterialCatalogError::FailureStrengthReferencesUnknownDefinition {
                    material_id: property.material_id().clone(), material_version: property.material_version(),
                });
            }
        }
        self.failure_strength_properties = properties;
        Ok(self)
    }

    pub fn failure_strength_properties(&self) -> &[MechanicalFailureStrengthProperty] {
        &self.failure_strength_properties
    }

    pub fn resolve_failure_strength(
        &self, material_id: &MaterialDefinitionId, material_version: u32,
        failure_mode: MechanicalFailureMode,
    ) -> Option<&MechanicalFailureStrengthProperty> {
        self.failure_strength_properties.iter().find(|property|
            property.material_id() == material_id && property.material_version() == material_version
                && property.failure_mode() == failure_mode
        )
    }

    pub fn version_id(&self) -> &CatalogVersionId {
        &self.version_id
    }

    pub fn definitions(&self) -> &[MaterialDefinition] {
        &self.definitions
    }

    pub fn density_properties(&self) -> &[MaterialDensityProperty] {
        &self.density_properties
    }

    pub fn resolve_definition(
        &self,
        material_id: &MaterialDefinitionId,
        material_version: u32,
    ) -> Option<&MaterialDefinition> {
        self.definitions.iter().find(|definition| {
            definition.id() == material_id && definition.version() == material_version
        })
    }

    pub fn resolve_inventory_entry(
        &self,
        entry: &MaterialInventoryEntry,
    ) -> Result<&MaterialDefinition, MaterialCatalogError> {
        self.resolve_definition(entry.material_id(), entry.material_version())
            .ok_or_else(
                || MaterialCatalogError::InventoryReferencesUnknownDefinition {
                    material_id: entry.material_id().clone(),
                    material_version: entry.material_version(),
                },
            )
    }

    pub fn density_properties_for(
        &self,
        material_id: &MaterialDefinitionId,
        material_version: u32,
    ) -> Vec<&MaterialDensityProperty> {
        self.density_properties
            .iter()
            .filter(|property| {
                property.material_id() == material_id
                    && property.material_version() == material_version
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantity::{AmountOfSubstanceMol, MaterialQuantity};

    #[test]
    fn material_mass_fraction_rejects_non_finite_and_out_of_range_values() {
        assert_eq!(
            MaterialMassFraction::new(-0.01),
            Err(MaterialDefinitionError::InvalidConstituentMassFraction)
        );
        assert_eq!(
            MaterialMassFraction::new(1.01),
            Err(MaterialDefinitionError::InvalidConstituentMassFraction)
        );
        assert_eq!(
            MaterialMassFraction::new(f64::NAN),
            Err(MaterialDefinitionError::InvalidConstituentMassFraction)
        );
        assert_eq!(
            MaterialMassFraction::new(f64::INFINITY),
            Err(MaterialDefinitionError::InvalidConstituentMassFraction)
        );
    }

    #[test]
    fn chemical_composition_allows_identity_without_unnecessary_molecular_detail() {
        let composition = ChemicalComposition::new("glucose", None).unwrap();
        assert_eq!(composition.identity(), "glucose");
        assert!(composition.elemental_stoichiometry().is_none());
    }

    #[test]
    fn chemical_composition_can_retain_minimal_elemental_stoichiometry() {
        let composition = ChemicalComposition::new(
            "glucose",
            Some(vec![
                ElementalStoichiometricAmount::new("C", 6.0).unwrap(),
                ElementalStoichiometricAmount::new("H", 12.0).unwrap(),
                ElementalStoichiometricAmount::new("O", 6.0).unwrap(),
            ]),
        )
        .unwrap();
        assert_eq!(composition.elemental_stoichiometry().unwrap().len(), 3);
    }

    #[test]
    fn elemental_mass_composition_requires_unique_complete_element_fractions() {
        let fraction = |symbol: &str, value| ElementalMassFraction::new(
            symbol, MaterialMassFraction::new(value).unwrap(),
        ).unwrap();
        let valid = ElementalMassComposition::new(vec![fraction("C", 0.4), fraction("H", 0.1), fraction("O", 0.5)], "source:composition-study", "reported dry-mass elemental composition").unwrap();
        assert_eq!(valid.fractions().len(), 3);
        assert_eq!(valid.source(), "source:composition-study");
        assert_eq!(valid.context(), "reported dry-mass elemental composition");
        assert_eq!(
            ElementalMassComposition::new(vec![fraction("C", 0.4), fraction("C", 0.6)], "source", "context").unwrap_err(),
            MaterialDefinitionError::DuplicateElementalMassFraction,
        );
        assert_eq!(
            ElementalMassComposition::new(vec![fraction("C", 0.4)], "source", "context").unwrap_err(),
            MaterialDefinitionError::ElementalMassCompositionDoesNotSumToOne,
        );
        assert_eq!(
            ElementalMassComposition::new(vec![fraction("C", 0.4), fraction("H", 0.6)], "", "context").unwrap_err(),
            MaterialDefinitionError::EmptyElementalMassCompositionSource,
        );
        assert_eq!(
            ElementalMassComposition::new(vec![fraction("C", 0.4), fraction("H", 0.6)], "source", " ").unwrap_err(),
            MaterialDefinitionError::EmptyElementalMassCompositionContext,
        );
    }

    #[test]
    fn partial_heterogeneous_composition_does_not_force_known_fractions_to_one() {
        let composition = HeterogeneousComposition::new(
            CompositionCharacterization::Partial,
            vec![MaterialConstituentFraction::new(
                MaterialDefinitionId::new("material:quartz").unwrap(),
                1,
                MaterialMassFraction::new(0.35).unwrap(),
            )
            .unwrap()],
        )
        .unwrap();
        assert_eq!(
            composition.characterization(),
            CompositionCharacterization::Partial
        );
        assert!((composition.constituents()[0].mass_fraction().value() - 0.35).abs() < 1e-12);
    }

    #[test]
    fn complete_heterogeneous_composition_must_account_for_all_mass() {
        let incomplete = vec![MaterialConstituentFraction::new(
            MaterialDefinitionId::new("material:quartz").unwrap(),
            1,
            MaterialMassFraction::new(0.35).unwrap(),
        )
        .unwrap()];
        assert_eq!(
            HeterogeneousComposition::new(CompositionCharacterization::Complete, incomplete)
                .unwrap_err(),
            MaterialDefinitionError::CompleteCompositionDoesNotSumToOne
        );
    }

    #[test]
    fn heterogeneous_composition_rejects_known_fraction_total_above_one() {
        let constituents = vec![
            MaterialConstituentFraction::new(
                MaterialDefinitionId::new("material:a").unwrap(),
                1,
                MaterialMassFraction::new(0.7).unwrap(),
            )
            .unwrap(),
            MaterialConstituentFraction::new(
                MaterialDefinitionId::new("material:b").unwrap(),
                1,
                MaterialMassFraction::new(0.4).unwrap(),
            )
            .unwrap(),
        ];
        assert_eq!(
            HeterogeneousComposition::new(CompositionCharacterization::Partial, constituents)
                .unwrap_err(),
            MaterialDefinitionError::PartialCompositionExceedsOne
        );
    }

    #[test]
    fn material_catalog_allows_nested_compositions_without_flattening() {
        let quartz_id = MaterialDefinitionId::new("material:quartz").unwrap();
        let mineral_mix_id = MaterialDefinitionId::new("material:mineral-mix").unwrap();
        let clay_id = MaterialDefinitionId::new("material:clay").unwrap();

        let quartz = MaterialDefinition::new(quartz_id.clone(), 1, "Quartz")
            .unwrap()
            .with_composition(MaterialComposition::ChemicallyDefined(
                ChemicalComposition::new("quartz", None).unwrap(),
            ));
        let mineral_mix = MaterialDefinition::new(mineral_mix_id.clone(), 1, "Mineral mix")
            .unwrap()
            .with_composition(MaterialComposition::Heterogeneous(
                HeterogeneousComposition::new(
                    CompositionCharacterization::Complete,
                    vec![MaterialConstituentFraction::new(
                        quartz_id.clone(),
                        1,
                        MaterialMassFraction::new(1.0).unwrap(),
                    )
                    .unwrap()],
                )
                .unwrap(),
            ));
        let clay = MaterialDefinition::new(clay_id.clone(), 1, "Clay")
            .unwrap()
            .with_composition(MaterialComposition::Heterogeneous(
                HeterogeneousComposition::new(
                    CompositionCharacterization::Partial,
                    vec![MaterialConstituentFraction::new(
                        mineral_mix_id.clone(),
                        1,
                        MaterialMassFraction::new(0.6).unwrap(),
                    )
                    .unwrap()],
                )
                .unwrap(),
            ));

        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:nested").unwrap(),
            vec![clay, mineral_mix, quartz],
            Vec::new(),
        )
        .unwrap();

        let clay = catalog.resolve_definition(&clay_id, 1).unwrap();
        let MaterialComposition::Heterogeneous(clay_composition) = clay.composition().unwrap()
        else {
            panic!("clay should retain its heterogeneous composition");
        };
        let mineral_mix = catalog
            .resolve_definition(
                clay_composition.constituents()[0].material_id(),
                clay_composition.constituents()[0].material_version(),
            )
            .unwrap();
        let MaterialComposition::Heterogeneous(mineral_composition) =
            mineral_mix.composition().unwrap()
        else {
            panic!("nested mineral mix should retain its own composition");
        };
        assert_eq!(
            mineral_composition.constituents()[0].material_id(),
            &quartz_id
        );
    }

    #[test]
    fn material_catalog_rejects_self_referential_composition() {
        let id = MaterialDefinitionId::new("material:self").unwrap();
        let definition = MaterialDefinition::new(id.clone(), 1, "Self")
            .unwrap()
            .with_composition(MaterialComposition::Heterogeneous(
                HeterogeneousComposition::new(
                    CompositionCharacterization::Complete,
                    vec![MaterialConstituentFraction::new(
                        id.clone(),
                        1,
                        MaterialMassFraction::new(1.0).unwrap(),
                    )
                    .unwrap()],
                )
                .unwrap(),
            ));
        assert_eq!(
            MaterialCatalog::new(
                CatalogVersionId::new("catalog:self-cycle").unwrap(),
                vec![definition],
                Vec::new(),
            )
            .unwrap_err(),
            MaterialCatalogError::CompositionCycle {
                material_id: id,
                material_version: 1,
            }
        );
    }

    #[test]
    fn material_catalog_rejects_multi_definition_composition_cycle() {
        let a_id = MaterialDefinitionId::new("material:a").unwrap();
        let b_id = MaterialDefinitionId::new("material:b").unwrap();
        let make_composite = |id: MaterialDefinitionId, child: MaterialDefinitionId, name: &str| {
            MaterialDefinition::new(id, 1, name)
                .unwrap()
                .with_composition(MaterialComposition::Heterogeneous(
                    HeterogeneousComposition::new(
                        CompositionCharacterization::Complete,
                        vec![MaterialConstituentFraction::new(
                            child,
                            1,
                            MaterialMassFraction::new(1.0).unwrap(),
                        )
                        .unwrap()],
                    )
                    .unwrap(),
                ))
        };
        let a = make_composite(a_id.clone(), b_id.clone(), "A");
        let b = make_composite(b_id, a_id, "B");
        assert!(matches!(
            MaterialCatalog::new(
                CatalogVersionId::new("catalog:multi-cycle").unwrap(),
                vec![a, b],
                Vec::new(),
            ),
            Err(MaterialCatalogError::CompositionCycle { .. })
        ));
    }

    #[test]
    fn material_catalog_requires_heterogeneous_constituents_to_resolve_exactly() {
        let clay_id = MaterialDefinitionId::new("material:clay").unwrap();
        let quartz_id = MaterialDefinitionId::new("material:quartz").unwrap();
        let clay = MaterialDefinition::new(clay_id, 1, "Clay")
            .unwrap()
            .with_composition(MaterialComposition::Heterogeneous(
                HeterogeneousComposition::new(
                    CompositionCharacterization::Partial,
                    vec![MaterialConstituentFraction::new(
                        quartz_id.clone(),
                        2,
                        MaterialMassFraction::new(0.35).unwrap(),
                    )
                    .unwrap()],
                )
                .unwrap(),
            ));
        assert_eq!(
            MaterialCatalog::new(
                CatalogVersionId::new("catalog:v1").unwrap(),
                vec![clay],
                Vec::new()
            )
            .unwrap_err(),
            MaterialCatalogError::CompositionReferencesUnknownDefinition {
                material_id: quartz_id,
                material_version: 2
            }
        );
    }

    #[test]
    fn material_definition_keeps_composition_separate_from_inventory_and_density() {
        let id = MaterialDefinitionId::new("material:glucose").unwrap();
        let definition = MaterialDefinition::new(id, 1, "Glucose")
            .unwrap()
            .with_composition(MaterialComposition::ChemicallyDefined(
                ChemicalComposition::new("glucose", None).unwrap(),
            ));
        assert!(matches!(
            definition.composition(),
            Some(MaterialComposition::ChemicallyDefined(_))
        ));
    }

    #[test]
    fn material_definition_requires_identity_version_and_name() {
        let id = MaterialDefinitionId::new("material:glucose").unwrap();
        let definition = MaterialDefinition::new(id.clone(), 1, "Glucose").unwrap();
        assert_eq!(definition.id(), &id);
        assert_eq!(definition.version(), 1);
        assert_eq!(definition.display_name(), "Glucose");
    }

    #[test]
    fn definition_rejects_missing_name_or_zero_version() {
        let id = MaterialDefinitionId::new("material:x").unwrap();
        assert_eq!(
            MaterialDefinition::new(id.clone(), 1, "  ").unwrap_err(),
            MaterialDefinitionError::EmptyDisplayName
        );
        assert_eq!(
            MaterialDefinition::new(id, 0, "X").unwrap_err(),
            MaterialDefinitionError::ZeroVersion
        );
    }

    fn density_property(
        basis: MaterialDensityBasis,
        uncertainty: DensityUncertainty,
    ) -> MaterialDensityProperty {
        MaterialDensityProperty::new(
            MaterialDefinitionId::new("material:quartz").unwrap(),
            3,
            MassDensityKgPerCubicMetre::new(2_650.0).unwrap(),
            basis,
            MaterialPhase::Solid,
            TemperatureKelvin::new(293.15).unwrap(),
            PressurePascal::new(101_325.0).unwrap(),
            "approved mineral reference",
            uncertainty,
        )
        .unwrap()
    }

    #[test]
    fn density_property_retains_material_version_basis_phase_conditions_and_source() {
        let density = MassDensityKgPerCubicMetre::new(2_650.0).unwrap();
        let uncertainty = DensityUncertainty::range(
            MassDensityKgPerCubicMetre::new(2_640.0).unwrap(),
            MassDensityKgPerCubicMetre::new(2_660.0).unwrap(),
            density,
        )
        .unwrap();
        let property = density_property(MaterialDensityBasis::PureSubstanceReference, uncertainty);

        assert_eq!(property.material_id().as_str(), "material:quartz");
        assert_eq!(property.material_version(), 3);
        assert_eq!(property.density().value(), 2_650.0);
        assert_eq!(
            property.basis(),
            MaterialDensityBasis::PureSubstanceReference
        );
        assert_eq!(property.phase(), MaterialPhase::Solid);
        assert_eq!(property.reference_temperature().value(), 293.15);
        assert_eq!(property.reference_pressure().value(), 101_325.0);
        assert_eq!(property.source(), "approved mineral reference");
        assert!(matches!(
            property.uncertainty(),
            DensityUncertainty::Range { .. }
        ));
    }

    #[test]
    fn density_basis_categories_remain_distinct() {
        assert_ne!(
            MaterialDensityBasis::PureSubstanceReference,
            MaterialDensityBasis::ParticulateBulk
        );
        assert_ne!(
            MaterialDensityBasis::ParticulateBulk,
            MaterialDensityBasis::EffectiveAggregate
        );
        assert_ne!(
            MaterialDensityBasis::EffectiveAggregate,
            MaterialDensityBasis::MixtureOrSolution
        );
    }

    #[test]
    fn density_property_requires_nonzero_version_and_nonempty_source() {
        let density = MassDensityKgPerCubicMetre::new(1.0).unwrap();
        let uncertainty = DensityUncertainty::not_reported("source gives no uncertainty").unwrap();
        assert_eq!(
            MaterialDensityProperty::new(
                MaterialDefinitionId::new("material:test").unwrap(),
                0,
                density,
                MaterialDensityBasis::EffectiveAggregate,
                MaterialPhase::Mixed,
                TemperatureKelvin::new(293.15).unwrap(),
                PressurePascal::new(101_325.0).unwrap(),
                "source",
                uncertainty.clone(),
            ),
            Err(MaterialDefinitionError::ZeroVersion)
        );
        assert_eq!(
            MaterialDensityProperty::new(
                MaterialDefinitionId::new("material:test").unwrap(),
                1,
                density,
                MaterialDensityBasis::EffectiveAggregate,
                MaterialPhase::Mixed,
                TemperatureKelvin::new(293.15).unwrap(),
                PressurePascal::new(101_325.0).unwrap(),
                "  ",
                uncertainty,
            ),
            Err(MaterialDefinitionError::EmptyDensitySource)
        );
    }

    #[test]
    fn density_uncertainty_must_contain_the_stated_density_or_explain_absence() {
        let stated = MassDensityKgPerCubicMetre::new(10.0).unwrap();
        assert_eq!(
            DensityUncertainty::range(
                MassDensityKgPerCubicMetre::new(1.0).unwrap(),
                MassDensityKgPerCubicMetre::new(5.0).unwrap(),
                stated,
            ),
            Err(MaterialDefinitionError::InvalidDensityRange)
        );
        assert_eq!(
            DensityUncertainty::not_reported(" "),
            Err(MaterialDefinitionError::EmptyUncertaintyRationale)
        );
        assert!(matches!(
            DensityUncertainty::not_reported("uncertainty not supplied by source").unwrap(),
            DensityUncertainty::NotReported { .. }
        ));
    }

    #[test]
    fn material_catalog_resolves_exact_versioned_definitions_and_density_properties() {
        let id = MaterialDefinitionId::new("material:quartz").unwrap();
        let definition = MaterialDefinition::new(id.clone(), 3, "Quartz").unwrap();
        let property = density_property(
            MaterialDensityBasis::PureSubstanceReference,
            DensityUncertainty::not_reported("test fixture").unwrap(),
        );
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:v3").unwrap(),
            vec![definition],
            vec![property],
        )
        .unwrap();

        assert_eq!(catalog.version_id().as_str(), "catalog:v3");
        assert_eq!(
            catalog.resolve_definition(&id, 3).unwrap().display_name(),
            "Quartz"
        );
        assert!(catalog.resolve_definition(&id, 2).is_none());
        assert_eq!(catalog.density_properties_for(&id, 3).len(), 1);
        assert!(catalog.density_properties_for(&id, 2).is_empty());
    }

    #[test]
    fn material_catalog_rejects_duplicate_definition_versions() {
        let id = MaterialDefinitionId::new("material:quartz").unwrap();
        let first = MaterialDefinition::new(id.clone(), 3, "Quartz").unwrap();
        let duplicate = MaterialDefinition::new(id.clone(), 3, "Quartz renamed").unwrap();
        assert_eq!(
            MaterialCatalog::new(
                CatalogVersionId::new("catalog:v3").unwrap(),
                vec![first, duplicate],
                Vec::new(),
            )
            .unwrap_err(),
            MaterialCatalogError::DuplicateDefinition {
                material_id: id,
                material_version: 3,
            }
        );
    }

    #[test]
    fn material_catalog_rejects_density_properties_without_exact_definitions() {
        let property = density_property(
            MaterialDensityBasis::PureSubstanceReference,
            DensityUncertainty::not_reported("test fixture").unwrap(),
        );
        assert_eq!(
            MaterialCatalog::new(
                CatalogVersionId::new("catalog:v3").unwrap(),
                Vec::new(),
                vec![property],
            )
            .unwrap_err(),
            MaterialCatalogError::DensityPropertyReferencesUnknownDefinition {
                material_id: MaterialDefinitionId::new("material:quartz").unwrap(),
                material_version: 3,
            }
        );
    }

    #[test]
    fn material_catalog_inventory_resolution_requires_exact_version() {
        let id = MaterialDefinitionId::new("material:glucose").unwrap();
        let definition = MaterialDefinition::new(id.clone(), 2, "Glucose").unwrap();
        let catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:v1").unwrap(),
            vec![definition],
            Vec::new(),
        )
        .unwrap();
        let matching = MaterialInventoryEntry::new(
            id.clone(),
            2,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        )
        .unwrap();
        let stale = MaterialInventoryEntry::new(
            id.clone(),
            1,
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
        )
        .unwrap();

        assert_eq!(
            catalog
                .resolve_inventory_entry(&matching)
                .unwrap()
                .version(),
            2
        );
        assert_eq!(
            catalog.resolve_inventory_entry(&stale).unwrap_err(),
            MaterialCatalogError::InventoryReferencesUnknownDefinition {
                material_id: id,
                material_version: 1,
            }
        );
    }

    #[test]
    fn inventory_entry_retains_material_version_and_quantity_basis() {
        let id = MaterialDefinitionId::new("material:glucose").unwrap();
        let quantity = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.25).unwrap());
        let entry = MaterialInventoryEntry::new(id.clone(), 3, quantity).unwrap();
        assert_eq!(entry.material_id(), &id);
        assert_eq!(entry.material_version(), 3);
        assert_eq!(entry.quantity(), quantity);
    }

    #[test]
    fn inventory_entries_preserve_material_definition_versions_independently() {
        let id = MaterialDefinitionId::new("material:water").unwrap();
        let older = MaterialInventoryEntry::new(id.clone(), 1, MaterialQuantity::Count(4)).unwrap();
        let newer = MaterialInventoryEntry::new(id, 2, MaterialQuantity::Count(7)).unwrap();

        assert_eq!(older.material_id(), newer.material_id());
        assert_eq!(older.material_version(), 1);
        assert_eq!(newer.material_version(), 2);
        assert_eq!(older.quantity(), MaterialQuantity::Count(4));
        assert_eq!(newer.quantity(), MaterialQuantity::Count(7));
    }

    #[test]
    fn inventory_entry_rejects_zero_definition_version() {
        let id = MaterialDefinitionId::new("material:x").unwrap();
        let quantity = MaterialQuantity::Count(0);
        assert_eq!(
            MaterialInventoryEntry::new(id, 0, quantity).unwrap_err(),
            MaterialDefinitionError::ZeroVersion
        );
    }
    #[test]
    fn failure_strength_property_retains_evidence_and_uncertainty() {
        let id = MaterialDefinitionId::new("material:pg-assembly").unwrap();
        let strength = StressPascal::new(2.0e6).unwrap();
        let property = MechanicalFailureStrengthProperty::new(
            id.clone(), 1, MechanicalFailureMode::Tensile, strength,
            FailureStrengthEvidenceClass::Inferred,
            vec!["doi:10.example/source".to_owned()],
            "hydrated bacterial sacculus analogue at 298 K",
            "transfer from related-organism tensile test with hydration adjustment",
            vec!["organism transfer is approximate".to_owned(), "loading orientation is comparable".to_owned()],
            FailureStrengthUncertainty::Range {
                minimum: StressPascal::new(1.0e6).unwrap(),
                maximum: StressPascal::new(3.0e6).unwrap(),
            },
        ).unwrap();
        assert_eq!(property.material_id(), &id);
        assert_eq!(property.evidence_class(), FailureStrengthEvidenceClass::Inferred);
        assert_eq!(property.strength().value(), 2.0e6);
        assert_eq!(property.sources().len(), 1);
        assert_eq!(property.assumptions().len(), 2);
    }

    #[test]
    fn failure_strength_catalog_requires_exact_material_version_and_unique_mode() {
        let id = MaterialDefinitionId::new("material:pg-assembly").unwrap();
        let definition = MaterialDefinition::new(id.clone(), 1, "PG assembly").unwrap();
        let make = || MechanicalFailureStrengthProperty::new(
            id.clone(), 1, MechanicalFailureMode::Tensile, StressPascal::new(2.0e6).unwrap(),
            FailureStrengthEvidenceClass::Estimated, vec!["source:analogue".to_owned()],
            "hydrated assembly", "bounded analogue estimate", vec!["species transfer".to_owned()],
            FailureStrengthUncertainty::NotEstablished { rationale: "source data do not support a defensible interval".to_owned() },
        ).unwrap();
        let catalog = MaterialCatalog::new(CatalogVersionId::new("catalog:strength").unwrap(), vec![definition.clone()], Vec::new()).unwrap()
            .with_failure_strength_properties(vec![make()]).unwrap();
        assert_eq!(catalog.resolve_failure_strength(&id, 1, MechanicalFailureMode::Tensile).unwrap().evidence_class(), FailureStrengthEvidenceClass::Estimated);
        assert!(catalog.resolve_failure_strength(&id, 2, MechanicalFailureMode::Tensile).is_none());
        assert_eq!(
            MaterialCatalog::new(CatalogVersionId::new("catalog:duplicate").unwrap(), vec![definition.clone()], Vec::new()).unwrap()
                .with_failure_strength_properties(vec![make(), make()]).unwrap_err(),
            MaterialCatalogError::DuplicateFailureStrengthProperty { material_id: id.clone(), material_version: 1, failure_mode: MechanicalFailureMode::Tensile }
        );
        let unknown = MaterialDefinitionId::new("material:unknown").unwrap();
        let orphan = MechanicalFailureStrengthProperty::new(
            unknown.clone(), 1, MechanicalFailureMode::Tensile, StressPascal::new(1.0).unwrap(),
            FailureStrengthEvidenceClass::Direct, vec!["source:test".to_owned()],
            "test context", "direct measurement", vec!["test assumption".to_owned()],
            FailureStrengthUncertainty::NotEstablished { rationale: "test fixture".to_owned() },
        ).unwrap();
        assert!(matches!(
            MaterialCatalog::new(CatalogVersionId::new("catalog:orphan").unwrap(), vec![definition], Vec::new()).unwrap().with_failure_strength_properties(vec![orphan]),
            Err(MaterialCatalogError::FailureStrengthReferencesUnknownDefinition { .. })
        ));
    }

    #[test]
    fn failure_strength_uncertainty_must_contain_operational_estimate() {
        let result = MechanicalFailureStrengthProperty::new(
            MaterialDefinitionId::new("material:x").unwrap(), 1, MechanicalFailureMode::Compressive,
            StressPascal::new(10.0).unwrap(), FailureStrengthEvidenceClass::Direct,
            vec!["source:test".to_owned()], "test context", "direct measurement",
            vec!["test assumption".to_owned()],
            FailureStrengthUncertainty::Range { minimum: StressPascal::new(11.0).unwrap(), maximum: StressPascal::new(12.0).unwrap() },
        );
        assert_eq!(result.unwrap_err(), MechanicalFailureStrengthError::InvalidUncertaintyRange);
    }

}
