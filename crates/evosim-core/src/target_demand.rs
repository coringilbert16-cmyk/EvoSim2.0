//! Versioned, profile-scoped symbolic target-demand declarations.
//!
//! This records the parameter slots needed to describe aggregate R3, PG and
//! membrane targets. It deliberately does not supply biological values,
//! composition vectors, source recipes, or route coefficients.

use crate::{
    configuration::{ParameterProvenance, ParameterStatus},
    identity::{ParameterId, ProfileId},
    material::MaterialCatalog,
    organism::MaterialDefinitionReference,
    quantity::{MaterialQuantity, MaterialQuantityBasis},
};
use std::collections::HashSet;

/// One of the three coupled initial-MVS target domains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TargetDemandDomain {
    R3FunctionalMachinery,
    PeptidoglycanSupport,
    Membrane,
}

/// Meaning of one independently sourced target-demand parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TargetDemandParameterKind {
    TargetAmount,
    CompositionFraction,
    TargetCoefficient,
    ConstituentMaterial,
    /// Independently evidenced required quantity for the matching constituent subject.
    ConstituentRequiredAmount,
    CompositionBasis,
    RenewalMode,
    MachineryClass,
    PeptidoglycanChemotype,
    /// Profile-owned source/supply route for the selected peptidoglycan chemotype.
    /// An unresolved parameter records that no route has been selected yet.
    PeptidoglycanSupplyRoute,
    /// Profile-owned cofactor realization for the selected DapB machinery.
    PeptidoglycanDapBCofactor,
    /// Profile-owned retained catalytic cofactor for the DapC aminotransferase.
    PeptidoglycanDapCCofactor,
    /// Profile-owned retained catalytic metal for the DapE desuccinylase.
    PeptidoglycanDapEMetalCofactor,
    /// Profile-owned retained catalytic cofactor for the LysC/aspartokinase step.
    PeptidoglycanLysCCofactor,
    /// Profile-owned NADPH regeneration route required by the selected mDAP pathway.
    PeptidoglycanNadphRegenerationRoute,
    /// Profile-owned glucose-6-phosphate entry route for the selected mDAP pathway.
    PeptidoglycanG6pEntryRoute,
    BridgeDescriptor,
    LipidClass,
}

/// Typed payload for a resolved target-demand parameter.
#[derive(Debug, Clone, PartialEq)]
pub enum TargetDemandValue {
    MaterialQuantity(MaterialQuantity),
    MaterialReference(MaterialDefinitionReference),
    Fraction(f64),
    Coefficient(f64),
    Descriptor(String),
    Included(bool),
}

/// One evidence-bearing parameter slot. `subject` identifies a component,
/// machinery class or lipid class when the parameter is vector-valued.
#[derive(Debug, Clone, PartialEq)]
pub struct TargetDemandParameter {
    id: ParameterId,
    domain: TargetDemandDomain,
    kind: TargetDemandParameterKind,
    subject: Option<String>,
    status: ParameterStatus,
    value: Option<TargetDemandValue>,
    provenance: ParameterProvenance,
}

impl TargetDemandParameter {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: ParameterId,
        domain: TargetDemandDomain,
        kind: TargetDemandParameterKind,
        subject: Option<String>,
        status: ParameterStatus,
        value: Option<TargetDemandValue>,
        provenance: ParameterProvenance,
        profile_id: &ProfileId,
    ) -> Result<Self, TargetDemandError> {
        if provenance.profile_scope() != profile_id {
            return Err(TargetDemandError::ProfileScopeMismatch);
        }
        if subject.as_ref().is_some_and(|value| value.trim().is_empty()) {
            return Err(TargetDemandError::EmptySubject);
        }
        match (status, value.is_some()) {
            (ParameterStatus::Unresolved, true) => {
                return Err(TargetDemandError::UnresolvedParameterHasValue);
            }
            (ParameterStatus::Unresolved, false) => {}
            (_, false) => return Err(TargetDemandError::ResolvedParameterMissingValue),
            (_, true) => {}
        }
        if !role_is_valid_for_domain(domain, kind) {
            return Err(TargetDemandError::InvalidParameterForDomain);
        }
        if !subject_is_valid_for_role(domain, kind, subject.is_some()) {
            return Err(TargetDemandError::SubjectScopeMismatch);
        }
        if let Some(payload) = &value {
            validate_payload(domain, kind, subject.is_some(), payload, provenance.unit_symbol())?;
        }
        Ok(Self { id, domain, kind, subject, status, value, provenance })
    }

    pub fn id(&self) -> &ParameterId { &self.id }
    pub const fn domain(&self) -> TargetDemandDomain { self.domain }
    pub const fn kind(&self) -> TargetDemandParameterKind { self.kind }
    pub fn subject(&self) -> Option<&str> { self.subject.as_deref() }
    pub const fn status(&self) -> ParameterStatus { self.status }
    pub fn value(&self) -> Option<&TargetDemandValue> { self.value.as_ref() }
    pub fn provenance(&self) -> &ParameterProvenance { &self.provenance }
    pub const fn is_execution_ready(&self) -> bool {
        matches!(self.status, ParameterStatus::Approved | ParameterStatus::Derived)
    }
}

fn role_is_valid_for_domain(
    domain: TargetDemandDomain,
    kind: TargetDemandParameterKind,
) -> bool {
    match domain {
        TargetDemandDomain::R3FunctionalMachinery => matches!(kind,
            TargetDemandParameterKind::TargetAmount
                | TargetDemandParameterKind::CompositionFraction
                | TargetDemandParameterKind::CompositionBasis
                | TargetDemandParameterKind::RenewalMode
                | TargetDemandParameterKind::MachineryClass
                | TargetDemandParameterKind::ConstituentMaterial
                | TargetDemandParameterKind::ConstituentRequiredAmount),
        TargetDemandDomain::PeptidoglycanSupport => matches!(kind,
            TargetDemandParameterKind::TargetAmount
                | TargetDemandParameterKind::CompositionFraction
                | TargetDemandParameterKind::TargetCoefficient
                | TargetDemandParameterKind::CompositionBasis
                | TargetDemandParameterKind::RenewalMode
                | TargetDemandParameterKind::PeptidoglycanChemotype
                | TargetDemandParameterKind::PeptidoglycanSupplyRoute
                | TargetDemandParameterKind::PeptidoglycanDapBCofactor
                | TargetDemandParameterKind::PeptidoglycanDapCCofactor
                | TargetDemandParameterKind::PeptidoglycanDapEMetalCofactor
                | TargetDemandParameterKind::PeptidoglycanLysCCofactor
                | TargetDemandParameterKind::PeptidoglycanNadphRegenerationRoute
                | TargetDemandParameterKind::PeptidoglycanG6pEntryRoute
                | TargetDemandParameterKind::BridgeDescriptor
                | TargetDemandParameterKind::ConstituentMaterial
                | TargetDemandParameterKind::ConstituentRequiredAmount),
        TargetDemandDomain::Membrane => matches!(kind,
            TargetDemandParameterKind::TargetAmount
                | TargetDemandParameterKind::CompositionFraction
                | TargetDemandParameterKind::CompositionBasis
                | TargetDemandParameterKind::RenewalMode
                | TargetDemandParameterKind::LipidClass
                | TargetDemandParameterKind::ConstituentMaterial
                | TargetDemandParameterKind::ConstituentRequiredAmount),
    }
}

fn subject_is_valid_for_role(
    domain: TargetDemandDomain,
    kind: TargetDemandParameterKind,
    has_subject: bool,
) -> bool {
    match kind {
        TargetDemandParameterKind::TargetAmount => {
            has_subject == (domain == TargetDemandDomain::R3FunctionalMachinery)
        }
        TargetDemandParameterKind::CompositionFraction
        | TargetDemandParameterKind::TargetCoefficient
        | TargetDemandParameterKind::MachineryClass
        | TargetDemandParameterKind::LipidClass
        | TargetDemandParameterKind::ConstituentMaterial
        | TargetDemandParameterKind::ConstituentRequiredAmount => has_subject,
        TargetDemandParameterKind::CompositionBasis
        | TargetDemandParameterKind::RenewalMode
        | TargetDemandParameterKind::PeptidoglycanChemotype
        | TargetDemandParameterKind::PeptidoglycanSupplyRoute
        | TargetDemandParameterKind::PeptidoglycanDapBCofactor
        | TargetDemandParameterKind::PeptidoglycanDapCCofactor
        | TargetDemandParameterKind::PeptidoglycanDapEMetalCofactor
        | TargetDemandParameterKind::PeptidoglycanLysCCofactor
        | TargetDemandParameterKind::PeptidoglycanNadphRegenerationRoute
        | TargetDemandParameterKind::PeptidoglycanG6pEntryRoute
        | TargetDemandParameterKind::BridgeDescriptor => !has_subject,
    }
}

fn validate_payload(
    domain: TargetDemandDomain,
    kind: TargetDemandParameterKind,
    has_subject: bool,
    value: &TargetDemandValue,
    unit: &str,
) -> Result<(), TargetDemandError> {
    let valid = match (kind, value) {
        (TargetDemandParameterKind::TargetAmount, TargetDemandValue::MaterialQuantity(quantity)) => {
            let expected = match quantity.basis() {
                MaterialQuantityBasis::AmountOfSubstance => "mol",
                MaterialQuantityBasis::Mass => "kg",
                MaterialQuantityBasis::Count => "count",
            };
            unit == expected && (has_subject == (domain == TargetDemandDomain::R3FunctionalMachinery))
        }
        (TargetDemandParameterKind::ConstituentRequiredAmount, TargetDemandValue::MaterialQuantity(quantity)) => {
            let expected = match quantity.basis() {
                MaterialQuantityBasis::AmountOfSubstance => "mol",
                MaterialQuantityBasis::Mass => "kg",
                MaterialQuantityBasis::Count => "count",
            };
            unit == expected && has_subject
        }
        (TargetDemandParameterKind::CompositionFraction, TargetDemandValue::Fraction(fraction)) => {
            unit == "1" && has_subject && fraction.is_finite() && (0.0..=1.0).contains(fraction)
        }
        (TargetDemandParameterKind::ConstituentMaterial, TargetDemandValue::MaterialReference(_)) => {
            unit == "1" && has_subject
        }
        (TargetDemandParameterKind::TargetCoefficient, TargetDemandValue::Coefficient(coefficient)) => {
            unit == "1" && has_subject && coefficient.is_finite() && *coefficient >= 0.0
        }
        (TargetDemandParameterKind::CompositionBasis, TargetDemandValue::Descriptor(value))
        | (TargetDemandParameterKind::RenewalMode, TargetDemandValue::Descriptor(value))
        | (TargetDemandParameterKind::PeptidoglycanChemotype, TargetDemandValue::Descriptor(value))
        | (TargetDemandParameterKind::PeptidoglycanSupplyRoute, TargetDemandValue::Descriptor(value))
        | (TargetDemandParameterKind::PeptidoglycanDapBCofactor, TargetDemandValue::Descriptor(value))
        | (TargetDemandParameterKind::PeptidoglycanDapCCofactor, TargetDemandValue::Descriptor(value))
        | (TargetDemandParameterKind::PeptidoglycanDapEMetalCofactor, TargetDemandValue::Descriptor(value))
        | (TargetDemandParameterKind::PeptidoglycanLysCCofactor, TargetDemandValue::Descriptor(value))
        | (TargetDemandParameterKind::PeptidoglycanNadphRegenerationRoute, TargetDemandValue::Descriptor(value))
        | (TargetDemandParameterKind::PeptidoglycanG6pEntryRoute, TargetDemandValue::Descriptor(value))
        | (TargetDemandParameterKind::BridgeDescriptor, TargetDemandValue::Descriptor(value)) => {
            unit == "1" && !has_subject && !value.trim().is_empty()
        }
        (TargetDemandParameterKind::MachineryClass, TargetDemandValue::Included(_))
        | (TargetDemandParameterKind::LipidClass, TargetDemandValue::Included(_)) => {
            unit == "1" && has_subject
        }
        _ => false,
    };
    if valid { Ok(()) } else { Err(TargetDemandError::PayloadKindOrUnitMismatch) }
}

/// One target-demand slot required by an independently declared profile contract.
/// Requirements come from the profile/acceptance contract, not the slots present.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TargetDemandSlot {
    domain: TargetDemandDomain,
    kind: TargetDemandParameterKind,
    subject: Option<String>,
}

impl TargetDemandSlot {
    pub fn new(domain: TargetDemandDomain, kind: TargetDemandParameterKind, subject: Option<String>) -> Result<Self, TargetDemandError> {
        if subject.as_ref().is_some_and(|value| value.trim().is_empty()) { return Err(TargetDemandError::EmptySubject); }
        if !role_is_valid_for_domain(domain, kind) { return Err(TargetDemandError::InvalidParameterForDomain); }
        if !subject_is_valid_for_role(domain, kind, subject.is_some()) { return Err(TargetDemandError::SubjectScopeMismatch); }
        Ok(Self { domain, kind, subject })
    }
    pub const fn domain(&self) -> TargetDemandDomain { self.domain }
    pub const fn kind(&self) -> TargetDemandParameterKind { self.kind }
    pub fn subject(&self) -> Option<&str> { self.subject.as_deref() }
}

/// A positive, typed source deficit derived after compatible T0 stock and
/// enabled internal-route output have been reconciled against aggregate demand.
/// The material reference keeps stereochemical/material identity and version
/// explicit; callers must aggregate all compatible consumers before calling.
#[derive(Debug, Clone, PartialEq)]
pub struct DerivedEnvironmentalSourceDeficit {
    material: MaterialDefinitionReference,
    quantity: MaterialQuantity,
}

impl DerivedEnvironmentalSourceDeficit {
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn quantity(&self) -> MaterialQuantity { self.quantity }
}

/// Derive whether an exact material identity needs environmental acquisition.
///
/// The required demand must already combine every compatible consumer (for
/// example R3 and PG L-alanine demand). T0 stock and internal-route output
/// must include only quantities that can actually become this exact material
/// ID/version. L/D forms and distinct chemical definitions cannot satisfy
/// one another implicitly.
///
/// Returns None when existing/derived supply covers demand; otherwise returns
/// the positive deficit. This is accounting only: it does not claim that an
/// environmental source exists, is accessible, or can be transported.
pub fn derive_environmental_source_deficit(
    material: MaterialDefinitionReference,
    required_demand: MaterialQuantity,
    compatible_t0_stock: MaterialQuantity,
    enabled_internal_supply: MaterialQuantity,
) -> Result<Option<DerivedEnvironmentalSourceDeficit>, TargetDemandError> {
    let deficit = match (required_demand, compatible_t0_stock, enabled_internal_supply) {
        (MaterialQuantity::Amount(demand), MaterialQuantity::Amount(seed), MaterialQuantity::Amount(internal)) => {
            if [demand.value(), seed.value(), internal.value()].iter().any(|v| !v.is_finite() || *v < 0.0) {
                return Err(TargetDemandError::InvalidSourceDeficitQuantity);
            }
            let available = seed.value() + internal.value();
            if !available.is_finite() { return Err(TargetDemandError::InvalidSourceDeficitQuantity); }
            let amount = (demand.value() - available).max(0.0);
            if amount > 0.0 { Some(MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(amount).map_err(|_| TargetDemandError::InvalidSourceDeficitQuantity)?)) } else { None }
        }
        (MaterialQuantity::Mass(demand), MaterialQuantity::Mass(seed), MaterialQuantity::Mass(internal)) => {
            if [demand.value(), seed.value(), internal.value()].iter().any(|v| !v.is_finite() || *v < 0.0) {
                return Err(TargetDemandError::InvalidSourceDeficitQuantity);
            }
            let available = seed.value() + internal.value();
            if !available.is_finite() { return Err(TargetDemandError::InvalidSourceDeficitQuantity); }
            let amount = (demand.value() - available).max(0.0);
            if amount > 0.0 { Some(MaterialQuantity::Mass(crate::quantity::MassKg::new(amount).map_err(|_| TargetDemandError::InvalidSourceDeficitQuantity)?)) } else { None }
        }
        (MaterialQuantity::Count(demand), MaterialQuantity::Count(seed), MaterialQuantity::Count(internal)) => {
            let available = seed.checked_add(internal).ok_or(TargetDemandError::InvalidSourceDeficitQuantity)?;
            let amount = demand.saturating_sub(available);
            (amount > 0).then_some(MaterialQuantity::Count(amount))
        }
        _ => return Err(TargetDemandError::SourceDeficitBasisMismatch),
    };
    Ok(deficit.map(|quantity| DerivedEnvironmentalSourceDeficit { material, quantity }))
}

fn add_material_quantities(
    left: MaterialQuantity,
    right: MaterialQuantity,
) -> Result<MaterialQuantity, TargetDemandError> {
    match (left, right) {
        (MaterialQuantity::Amount(a), MaterialQuantity::Amount(b)) => a.checked_add(b)
            .map(MaterialQuantity::Amount).map_err(|_| TargetDemandError::ConstituentDemandOverflow),
        (MaterialQuantity::Mass(a), MaterialQuantity::Mass(b)) => a.checked_add(b)
            .map(MaterialQuantity::Mass).map_err(|_| TargetDemandError::ConstituentDemandOverflow),
        (MaterialQuantity::Count(a), MaterialQuantity::Count(b)) => a.checked_add(b)
            .map(MaterialQuantity::Count).ok_or(TargetDemandError::ConstituentDemandOverflow),
        _ => Err(TargetDemandError::ConstituentDemandBasisMismatch),
    }
}

/// Missing and unresolved required slots are kept distinct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetDemandCompleteness {
    missing_slots: Vec<TargetDemandSlot>,
    unresolved_slots: Vec<TargetDemandSlot>,
}
impl TargetDemandCompleteness {
    pub fn missing_slots(&self) -> &[TargetDemandSlot] { &self.missing_slots }
    pub fn unresolved_slots(&self) -> &[TargetDemandSlot] { &self.unresolved_slots }
    pub fn is_complete_and_execution_ready(&self) -> bool { self.missing_slots.is_empty() && self.unresolved_slots.is_empty() }
}

/// Explicit, compatible supply available to satisfy one exact material
/// identity. A zero quantity is a declared zero; a missing record is unresolved
/// and is not silently interpreted as zero.
#[derive(Debug, Clone, PartialEq)]
pub struct CompatibleMaterialSupply {
    material: MaterialDefinitionReference,
    t0_stock: MaterialQuantity,
    internal_route_output: MaterialQuantity,
}
impl CompatibleMaterialSupply {
    pub fn new(
        material: MaterialDefinitionReference,
        t0_stock: MaterialQuantity,
        internal_route_output: MaterialQuantity,
    ) -> Result<Self, TargetDemandError> {
        if t0_stock.basis() != internal_route_output.basis() {
            return Err(TargetDemandError::ConstituentDemandBasisMismatch);
        }
        Ok(Self { material, t0_stock, internal_route_output })
    }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
}

/// Aggregate requirement for one exact material definition across all target
/// domains that consume it (for example R3 machinery plus PG precursors).
#[derive(Debug, Clone, PartialEq)]
pub struct AggregatedConstituentDemand {
    material: MaterialDefinitionReference,
    quantity: MaterialQuantity,
}
impl AggregatedConstituentDemand {
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn quantity(&self) -> MaterialQuantity { self.quantity }
}

/// Immutable declaration pinned to one exact profile ID and version.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileTargetDemandDeclaration {
    profile_id: ProfileId,
    profile_version: u32,
    parameters: Vec<TargetDemandParameter>,
}

impl ProfileTargetDemandDeclaration {
    pub fn new(
        profile_id: ProfileId,
        profile_version: u32,
        parameters: Vec<TargetDemandParameter>,
    ) -> Result<Self, TargetDemandError> {
        if profile_version == 0 {
            return Err(TargetDemandError::ZeroProfileVersion);
        }
        if parameters.is_empty() {
            return Err(TargetDemandError::EmptyDeclaration);
        }
        let mut ids = HashSet::with_capacity(parameters.len());
        for (index, parameter) in parameters.iter().enumerate() {
            if parameter.provenance().profile_scope() != &profile_id {
                return Err(TargetDemandError::ProfileScopeMismatch);
            }
            if !ids.insert(parameter.id().clone()) {
                return Err(TargetDemandError::DuplicateParameterId);
            }
            if parameters[..index].iter().any(|prior| {
                prior.domain() == parameter.domain()
                    && prior.kind() == parameter.kind()
                    && prior.subject() == parameter.subject()
            }) {
                return Err(TargetDemandError::DuplicateParameterSlot);
            }
        }
        Ok(Self { profile_id, profile_version, parameters })
    }

    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub const fn profile_version(&self) -> u32 { self.profile_version }
    pub fn parameters(&self) -> &[TargetDemandParameter] { &self.parameters }
    pub fn unresolved_parameters(&self) -> impl Iterator<Item = &TargetDemandParameter> {
        self.parameters.iter().filter(|parameter| parameter.status() == ParameterStatus::Unresolved)
    }
    /// True only when every parameter slot currently present in this declaration
    /// is approved or derived. This does not prove that the declaration contains
    /// every slot required for a complete biological target.
    pub fn all_declared_parameters_execution_ready(&self) -> bool {
        self.parameters.iter().all(TargetDemandParameter::is_execution_ready)
    }

    /// Assess against an independently supplied required-slot contract.
    /// This does not infer completeness from the declaration's own contents.
    pub fn assess_completeness_against(&self, required_slots: &[TargetDemandSlot]) -> TargetDemandCompleteness {
        let mut missing_slots = Vec::new();
        let mut unresolved_slots = Vec::new();
        for required in required_slots {
            match self.parameters.iter().find(|parameter| parameter.domain() == required.domain && parameter.kind() == required.kind && parameter.subject() == required.subject()) {
                None => missing_slots.push(required.clone()),
                Some(parameter) if !parameter.is_execution_ready() => unresolved_slots.push(required.clone()),
                Some(_) => {}
            }
        }
        TargetDemandCompleteness { missing_slots, unresolved_slots }
    }

    /// Pair each declared constituent material with its same-domain,
    /// same-subject required amount, then sum identical material ID/versions
    /// across R3, PG and membrane demand. Unresolved or unpaired slots fail
    /// closed; no missing composition is interpreted as zero.
    pub fn aggregate_constituent_demands(&self) -> Result<Vec<AggregatedConstituentDemand>, TargetDemandError> {
        let mut totals: Vec<AggregatedConstituentDemand> = Vec::new();
        for material_parameter in self.parameters.iter().filter(|p| p.kind() == TargetDemandParameterKind::ConstituentMaterial) {
            if !material_parameter.is_execution_ready() {
                return Err(TargetDemandError::UnresolvedConstituentDemand);
            }
            let material = match material_parameter.value() {
                Some(TargetDemandValue::MaterialReference(reference)) => reference.clone(),
                _ => return Err(TargetDemandError::MissingConstituentDemandPair),
            };
            let amount_parameter = self.parameters.iter().find(|p| {
                p.domain() == material_parameter.domain()
                    && p.kind() == TargetDemandParameterKind::ConstituentRequiredAmount
                    && p.subject() == material_parameter.subject()
            }).ok_or(TargetDemandError::MissingConstituentDemandPair)?;
            if !amount_parameter.is_execution_ready() {
                return Err(TargetDemandError::UnresolvedConstituentDemand);
            }
            let amount = match amount_parameter.value() {
                Some(TargetDemandValue::MaterialQuantity(quantity)) => *quantity,
                _ => return Err(TargetDemandError::MissingConstituentDemandPair),
            };
            if let Some(existing) = totals.iter_mut().find(|entry| entry.material == material) {
                existing.quantity = add_material_quantities(existing.quantity, amount)?;
            } else {
                totals.push(AggregatedConstituentDemand { material, quantity: amount });
            }
        }
        for amount_parameter in self.parameters.iter().filter(|p| p.kind() == TargetDemandParameterKind::ConstituentRequiredAmount) {
            let has_material = self.parameters.iter().any(|p| {
                p.domain() == amount_parameter.domain()
                    && p.kind() == TargetDemandParameterKind::ConstituentMaterial
                    && p.subject() == amount_parameter.subject()
            });
            if !has_material { return Err(TargetDemandError::MissingConstituentDemandPair); }
        }
        Ok(totals)
    }

    /// Derive the complete positive environmental source-deficit set from
    /// aggregate cross-domain demand and explicit compatible T0/internal
    /// supply. Every demanded exact material identity must have a supply record;
    /// missing stock evidence is not treated as zero.
    pub fn derive_environmental_source_deficits(
        &self,
        supplies: &[CompatibleMaterialSupply],
    ) -> Result<Vec<DerivedEnvironmentalSourceDeficit>, TargetDemandError> {
        for (index, supply) in supplies.iter().enumerate() {
            if supplies[..index].iter().any(|prior| prior.material == supply.material) {
                return Err(TargetDemandError::DuplicateCompatibleSupply);
            }
        }
        let mut deficits = Vec::new();
        for demand in self.aggregate_constituent_demands()? {
            let supply = supplies.iter().find(|entry| entry.material == demand.material)
                .ok_or(TargetDemandError::MissingCompatibleSupply)?;
            if let Some(deficit) = derive_environmental_source_deficit(
                demand.material, demand.quantity, supply.t0_stock, supply.internal_route_output,
            )? {
                deficits.push(deficit);
            }
        }
        Ok(deficits)
    }

    /// Resolve every declared constituent material against the exact catalog
    /// supplied by the run. The run configuration remains responsible for
    /// pinning which catalog version is authoritative.
    pub fn validate_against_material_catalog(
        &self,
        catalog: &MaterialCatalog,
    ) -> Result<(), TargetDemandError> {
        for parameter in &self.parameters {
            if let Some(TargetDemandValue::MaterialReference(reference)) = parameter.value() {
                if catalog.resolve_definition(reference.material_id(), reference.material_version()).is_none() {
                    return Err(TargetDemandError::MaterialReferenceNotFound);
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetDemandError {
    ZeroProfileVersion,
    EmptyDeclaration,
    EmptySubject,
    ProfileScopeMismatch,
    UnresolvedParameterHasValue,
    ResolvedParameterMissingValue,
    PayloadKindOrUnitMismatch,
    InvalidParameterForDomain,
    SubjectScopeMismatch,
    MaterialReferenceNotFound,
    DuplicateParameterId,
    DuplicateParameterSlot,
    SourceDeficitBasisMismatch,
    InvalidSourceDeficitQuantity,
    MissingConstituentDemandPair,
    UnresolvedConstituentDemand,
    ConstituentDemandBasisMismatch,
    ConstituentDemandOverflow,
    MissingCompatibleSupply,
    DuplicateCompatibleSupply,
}

impl std::fmt::Display for TargetDemandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroProfileVersion => f.write_str("target-demand profile version must be nonzero"),
            Self::EmptyDeclaration => f.write_str("target-demand declaration must contain at least one parameter slot"),
            Self::EmptySubject => f.write_str("target-demand component subject must not be empty"),
            Self::ProfileScopeMismatch => f.write_str("target-demand evidence must match the exact profile scope"),
            Self::UnresolvedParameterHasValue => f.write_str("unresolved target-demand parameter cannot carry a value"),
            Self::ResolvedParameterMissingValue => f.write_str("resolved target-demand parameter must carry a value"),
            Self::PayloadKindOrUnitMismatch => f.write_str("target-demand value kind, component scope or unit does not match its parameter role"),
            Self::InvalidParameterForDomain => f.write_str("target-demand parameter role is not valid for its target domain"),
            Self::SubjectScopeMismatch => f.write_str("target-demand parameter subject does not match its scalar or component-scoped role"),
            Self::MaterialReferenceNotFound => f.write_str("target-demand constituent material is absent from the exact supplied material catalog"),
            Self::DuplicateParameterId => f.write_str("target-demand parameter IDs must be unique within a declaration"),
            Self::DuplicateParameterSlot => f.write_str("target-demand domain/role/subject slots must be unique"),
            Self::SourceDeficitBasisMismatch => f.write_str("source deficit demand and supply quantities must use one identical basis"),
            Self::InvalidSourceDeficitQuantity => f.write_str("source deficit quantities must be finite, non-negative and arithmetically representable"),
            Self::MissingConstituentDemandPair => f.write_str("each constituent material must have a matching required-amount slot in the same target domain and subject"),
            Self::UnresolvedConstituentDemand => f.write_str("constituent material and required-amount evidence must be approved or derived before aggregation"),
            Self::ConstituentDemandBasisMismatch => f.write_str("identical material demand entries must use the same quantity basis"),
            Self::ConstituentDemandOverflow => f.write_str("aggregated constituent demand exceeds the supported quantity range"),
            Self::MissingCompatibleSupply => f.write_str("every demanded exact material identity requires explicit compatible T0 and internal-route supply quantities"),
            Self::DuplicateCompatibleSupply => f.write_str("compatible supply records must be unique by exact material ID/version"),
        }
    }
}

impl std::error::Error for TargetDemandError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantity::MassKg;

    fn provenance(profile: &ProfileId, unit: &str) -> ParameterProvenance {
        ParameterProvenance::new(
            unit,
            "profile target evidence",
            "unresolved until selected target evidence is approved",
            profile.clone(),
        ).unwrap()
    }

    #[test]
    fn amino_acid_source_deficit_is_derived_only_after_compatible_supply() {
        let material = MaterialDefinitionReference::new(
            crate::identity::MaterialDefinitionId::new("material:l-alanine").unwrap(), 1,
        ).unwrap();
        let deficit = derive_environmental_source_deficit(
            material.clone(),
            MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(10.0).unwrap()),
            MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(2.0).unwrap()),
            MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(3.0).unwrap()),
        ).unwrap().unwrap();
        assert_eq!(deficit.material(), &material);
        assert_eq!(deficit.quantity(), MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(5.0).unwrap()));

        let covered = derive_environmental_source_deficit(
            material,
            MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(5.0).unwrap()),
            MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(2.0).unwrap()),
            MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(3.0).unwrap()),
        ).unwrap();
        assert!(covered.is_none());
    }

    #[test]
    fn source_deficit_rejects_mixed_quantity_bases() {
        let material = MaterialDefinitionReference::new(
            crate::identity::MaterialDefinitionId::new("material:d-alanine").unwrap(), 1,
        ).unwrap();
        assert_eq!(
            derive_environmental_source_deficit(
                material.clone(),
                MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(1.0).unwrap()),
                MaterialQuantity::Mass(MassKg::new(0.1).unwrap()),
                MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(0.0).unwrap()),
            ).unwrap_err(),
            TargetDemandError::SourceDeficitBasisMismatch,
        );
    }

    #[test]
    fn count_basis_source_deficit_uses_checked_integer_accounting() {
        let material = MaterialDefinitionReference::new(
            crate::identity::MaterialDefinitionId::new("material:carrier-unit").unwrap(), 1,
        ).unwrap();
        let deficit = derive_environmental_source_deficit(
            material,
            MaterialQuantity::Count(9),
            MaterialQuantity::Count(2),
            MaterialQuantity::Count(3),
        ).unwrap().unwrap();
        assert_eq!(deficit.quantity(), MaterialQuantity::Count(4));
    }

    #[test]
    fn aggregates_shared_r3_and_pg_material_demand_without_merging_distinct_forms() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let l_ala = MaterialDefinitionReference::new(
            crate::identity::MaterialDefinitionId::new("material:l-alanine").unwrap(), 1,
        ).unwrap();
        let d_ala = MaterialDefinitionReference::new(
            crate::identity::MaterialDefinitionId::new("material:d-alanine").unwrap(), 1,
        ).unwrap();
        let parameter = |id: &str, domain, kind, subject: &str, value| {
            TargetDemandParameter::new(
                ParameterId::new(id).unwrap(), domain, kind, Some(subject.to_owned()),
                ParameterStatus::Approved, Some(value), provenance(&profile, match kind {
                    TargetDemandParameterKind::ConstituentMaterial => "1",
                    _ => "mol",
                }), &profile,
            ).unwrap()
        };
        let declaration = ProfileTargetDemandDeclaration::new(profile.clone(), 1, vec![
            parameter("r3:l-ala:material", TargetDemandDomain::R3FunctionalMachinery,
                TargetDemandParameterKind::ConstituentMaterial, "L-Ala",
                TargetDemandValue::MaterialReference(l_ala.clone())),
            parameter("r3:l-ala:amount", TargetDemandDomain::R3FunctionalMachinery,
                TargetDemandParameterKind::ConstituentRequiredAmount, "L-Ala",
                TargetDemandValue::MaterialQuantity(MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(2.0).unwrap()))),
            parameter("pg:l-ala:material", TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::ConstituentMaterial, "L-Ala",
                TargetDemandValue::MaterialReference(l_ala.clone())),
            parameter("pg:l-ala:amount", TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::ConstituentRequiredAmount, "L-Ala",
                TargetDemandValue::MaterialQuantity(MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(3.0).unwrap()))),
            parameter("pg:d-ala:material", TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::ConstituentMaterial, "D-Ala",
                TargetDemandValue::MaterialReference(d_ala.clone())),
            parameter("pg:d-ala:amount", TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::ConstituentRequiredAmount, "D-Ala",
                TargetDemandValue::MaterialQuantity(MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(4.0).unwrap()))),
        ]).unwrap();
        let totals = declaration.aggregate_constituent_demands().unwrap();
        assert_eq!(totals.len(), 2);
        let l_total = totals.iter().find(|entry| entry.material() == &l_ala).unwrap();
        assert_eq!(l_total.quantity(), MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(5.0).unwrap()));
        let d_total = totals.iter().find(|entry| entry.material() == &d_ala).unwrap();
        assert_eq!(d_total.quantity(), MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(4.0).unwrap()));
    }

    #[test]
    fn profile_source_deficits_connect_aggregated_r3_pg_demand_to_explicit_supply() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let l_ala = MaterialDefinitionReference::new(
            crate::identity::MaterialDefinitionId::new("material:l-alanine").unwrap(), 1,
        ).unwrap();
        let d_ala = MaterialDefinitionReference::new(
            crate::identity::MaterialDefinitionId::new("material:d-alanine").unwrap(), 1,
        ).unwrap();
        let make = |id: &str, domain, kind, subject: &str, value| {
            TargetDemandParameter::new(
                ParameterId::new(id).unwrap(), domain, kind, Some(subject.to_owned()),
                ParameterStatus::Approved, Some(value), provenance(&profile, match kind {
                    TargetDemandParameterKind::ConstituentMaterial => "1",
                    _ => "mol",
                }), &profile,
            ).unwrap()
        };
        let declaration = ProfileTargetDemandDeclaration::new(profile.clone(), 1, vec![
            make("r3:l-ala:mat", TargetDemandDomain::R3FunctionalMachinery, TargetDemandParameterKind::ConstituentMaterial, "L-Ala", TargetDemandValue::MaterialReference(l_ala.clone())),
            make("r3:l-ala:req", TargetDemandDomain::R3FunctionalMachinery, TargetDemandParameterKind::ConstituentRequiredAmount, "L-Ala", TargetDemandValue::MaterialQuantity(MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(2.0).unwrap()))),
            make("pg:l-ala:mat", TargetDemandDomain::PeptidoglycanSupport, TargetDemandParameterKind::ConstituentMaterial, "L-Ala", TargetDemandValue::MaterialReference(l_ala.clone())),
            make("pg:l-ala:req", TargetDemandDomain::PeptidoglycanSupport, TargetDemandParameterKind::ConstituentRequiredAmount, "L-Ala", TargetDemandValue::MaterialQuantity(MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(3.0).unwrap()))),
            make("pg:d-ala:mat", TargetDemandDomain::PeptidoglycanSupport, TargetDemandParameterKind::ConstituentMaterial, "D-Ala", TargetDemandValue::MaterialReference(d_ala.clone())),
            make("pg:d-ala:req", TargetDemandDomain::PeptidoglycanSupport, TargetDemandParameterKind::ConstituentRequiredAmount, "D-Ala", TargetDemandValue::MaterialQuantity(MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(4.0).unwrap()))),
        ]).unwrap();
        let zero = MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(0.0).unwrap());
        let supplies = vec![
            CompatibleMaterialSupply::new(l_ala.clone(),
                MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(1.0).unwrap()),
                MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(2.0).unwrap())).unwrap(),
            CompatibleMaterialSupply::new(d_ala.clone(), zero,
                MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(1.0).unwrap())).unwrap(),
        ];
        let deficits = declaration.derive_environmental_source_deficits(&supplies).unwrap();
        assert_eq!(deficits.len(), 2);
        assert_eq!(deficits.iter().find(|d| d.material() == &l_ala).unwrap().quantity(),
            MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(2.0).unwrap()));
        assert_eq!(deficits.iter().find(|d| d.material() == &d_ala).unwrap().quantity(),
            MaterialQuantity::Amount(crate::quantity::AmountOfSubstanceMol::new(3.0).unwrap()));
    }

    #[test]
    fn unresolved_target_slots_preserve_profile_scope_without_inventing_values() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let parameter = TargetDemandParameter::new(
            ParameterId::new("demand:r3:target-amount").unwrap(),
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::TargetAmount,
            Some("FM-02".to_owned()),
            ParameterStatus::Unresolved,
            None,
            provenance(&profile, "mol"),
            &profile,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(
            profile.clone(), 1, vec![parameter],
        ).unwrap();

        assert_eq!(declaration.profile_id(), &profile);
        assert_eq!(declaration.profile_version(), 1);
        assert_eq!(declaration.unresolved_parameters().count(), 1);
        assert!(!declaration.all_declared_parameters_execution_ready());
    }

    #[test]
    fn composition_fraction_requires_component_identity_and_dimensionless_unit() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let fraction = TargetDemandParameter::new(
            ParameterId::new("demand:r3:composition:ala").unwrap(),
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::CompositionFraction,
            Some("L-alanine".to_owned()),
            ParameterStatus::Provisional,
            Some(TargetDemandValue::Fraction(0.25)),
            provenance(&profile, "1"),
            &profile,
        ).unwrap();
        assert_eq!(fraction.subject(), Some("L-alanine"));
        assert!(!fraction.is_execution_ready());
    }

    #[test]
    fn rejects_mixed_units_duplicate_slots_and_wrong_profile_scope() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        assert_eq!(
            TargetDemandParameter::new(
                ParameterId::new("demand:r3:amount").unwrap(),
                TargetDemandDomain::R3FunctionalMachinery,
                TargetDemandParameterKind::TargetAmount,
                Some("FM-02".to_owned()),
                ParameterStatus::Approved,
                Some(TargetDemandValue::MaterialQuantity(MaterialQuantity::Mass(
                    crate::quantity::MassKg::new(1.0).unwrap(),
                ))),
                provenance(&profile, "mol"),
                &profile,
            ).unwrap_err(),
            TargetDemandError::PayloadKindOrUnitMismatch,
        );
        let parameter = TargetDemandParameter::new(
            ParameterId::new("demand:r3:amount").unwrap(),
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::TargetAmount,
            Some("FM-02".to_owned()),
            ParameterStatus::Unresolved,
            None,
            provenance(&profile, "mol"),
            &profile,
        ).unwrap();
        let duplicate = TargetDemandParameter::new(
            ParameterId::new("demand:r3:amount-copy").unwrap(),
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::TargetAmount,
            Some("FM-02".to_owned()),
            ParameterStatus::Unresolved,
            None,
            provenance(&profile, "mol"),
            &profile,
        ).unwrap();
        assert_eq!(
            ProfileTargetDemandDeclaration::new(profile.clone(), 1, vec![parameter.clone(), duplicate]).unwrap_err(),
            TargetDemandError::DuplicateParameterSlot,
        );
        let other = ProfileId::new("profile:other").unwrap();
        assert_eq!(
            TargetDemandParameter::new(
                ParameterId::new("demand:wrong-scope").unwrap(),
                TargetDemandDomain::Membrane,
                TargetDemandParameterKind::TargetAmount,
                None,
                ParameterStatus::Unresolved,
                None,
                provenance(&other, "mol"),
                &profile,
            ).unwrap_err(),
            TargetDemandError::ProfileScopeMismatch,
        );
    }

    #[test]
    fn profile_version_must_be_nonzero_and_declaration_nonempty() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        assert_eq!(
            ProfileTargetDemandDeclaration::new(profile.clone(), 0, vec![]).unwrap_err(),
            TargetDemandError::ZeroProfileVersion,
        );
        assert_eq!(
            ProfileTargetDemandDeclaration::new(profile, 1, vec![]).unwrap_err(),
            TargetDemandError::EmptyDeclaration,
        );
    }

    #[test]
    fn rejects_parameter_roles_outside_their_target_domain() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        assert_eq!(
            TargetDemandParameter::new(
                ParameterId::new("demand:membrane:pg-bridge").unwrap(),
                TargetDemandDomain::Membrane,
                TargetDemandParameterKind::BridgeDescriptor,
                None,
                ParameterStatus::Unresolved,
                None,
                provenance(&profile, "1"),
                &profile,
            ).unwrap_err(),
            TargetDemandError::InvalidParameterForDomain,
        );
    }

    #[test]
    fn peptidoglycan_coefficients_are_dimensionless_and_component_scoped() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let coefficient = TargetDemandParameter::new(
            ParameterId::new("demand:pg:coefficient:d-ala-d-ala").unwrap(),
            TargetDemandDomain::PeptidoglycanSupport,
            TargetDemandParameterKind::TargetCoefficient,
            Some("D-Ala-D-Ala".to_owned()),
            ParameterStatus::Unresolved,
            None,
            provenance(&profile, "1"),
            &profile,
        ).unwrap();
        assert_eq!(coefficient.subject(), Some("D-Ala-D-Ala"));
        assert!(!coefficient.is_execution_ready());
    }


    #[test]
    fn unresolved_component_parameters_still_require_their_component_key() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        assert_eq!(
            TargetDemandParameter::new(
                ParameterId::new("demand:r3:fraction:missing-subject").unwrap(),
                TargetDemandDomain::R3FunctionalMachinery,
                TargetDemandParameterKind::CompositionFraction,
                None,
                ParameterStatus::Unresolved,
                None,
                provenance(&profile, "1"),
                &profile,
            ).unwrap_err(),
            TargetDemandError::SubjectScopeMismatch,
        );
    }


    #[test]
    fn completeness_uses_external_requirements_and_finds_missing_slots() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let present = TargetDemandParameter::new(
            ParameterId::new("demand:membrane:target-amount").unwrap(),
            TargetDemandDomain::Membrane, TargetDemandParameterKind::TargetAmount, None,
            ParameterStatus::Approved,
            Some(TargetDemandValue::MaterialQuantity(MaterialQuantity::Mass(MassKg::new(0.5).unwrap()))),
            provenance(&profile, "kg"), &profile,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(profile, 1, vec![present]).unwrap();
        assert!(declaration.all_declared_parameters_execution_ready());
        let required = vec![
            TargetDemandSlot::new(TargetDemandDomain::Membrane, TargetDemandParameterKind::TargetAmount, None).unwrap(),
            TargetDemandSlot::new(TargetDemandDomain::Membrane, TargetDemandParameterKind::LipidClass, Some("phospholipid-class-A".to_owned())).unwrap(),
        ];
        let completeness = declaration.assess_completeness_against(&required);
        assert_eq!(completeness.missing_slots(), &[required[1].clone()]);
        assert!(completeness.unresolved_slots().is_empty());
        assert!(!completeness.is_complete_and_execution_ready());
    }

    #[test]
    fn completeness_distinguishes_unresolved_required_slots() {
        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let unresolved = TargetDemandParameter::new(
            ParameterId::new("demand:pg:chemotype").unwrap(),
            TargetDemandDomain::PeptidoglycanSupport, TargetDemandParameterKind::PeptidoglycanChemotype, None,
            ParameterStatus::Unresolved, None, provenance(&profile, "1"), &profile,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(profile, 1, vec![unresolved]).unwrap();
        let required = TargetDemandSlot::new(TargetDemandDomain::PeptidoglycanSupport, TargetDemandParameterKind::PeptidoglycanChemotype, None).unwrap();
        let completeness = declaration.assess_completeness_against(std::slice::from_ref(&required));
        assert!(completeness.missing_slots().is_empty());
        assert_eq!(completeness.unresolved_slots(), &[required]);
        assert!(!completeness.is_complete_and_execution_ready());
    }

    #[test]
    fn constituent_materials_resolve_against_exact_material_catalog_versions() {
        use crate::{
            identity::CatalogVersionId,
            material::{MaterialCatalog, MaterialDefinition},
            organism::MaterialDefinitionReference,
        };

        let profile = ProfileId::new("profile:m1-reference").unwrap();
        let material_id = crate::identity::MaterialDefinitionId::new("material:l-alanine").unwrap();
        let reference = MaterialDefinitionReference::new(material_id.clone(), 1).unwrap();
        let parameter = TargetDemandParameter::new(
            ParameterId::new("demand:r3:constituent:l-alanine").unwrap(),
            TargetDemandDomain::R3FunctionalMachinery,
            TargetDemandParameterKind::ConstituentMaterial,
            Some("FM-02|L-alanine".to_owned()),
            ParameterStatus::Approved,
            Some(TargetDemandValue::MaterialReference(reference)),
            provenance(&profile, "1"),
            &profile,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(profile, 1, vec![parameter]).unwrap();
        let exact_catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:m1:v1").unwrap(),
            vec![MaterialDefinition::new(material_id.clone(), 1, "L-alanine").unwrap()],
            Vec::new(),
        ).unwrap();
        assert_eq!(declaration.validate_against_material_catalog(&exact_catalog), Ok(()));

        let different_version_catalog = MaterialCatalog::new(
            CatalogVersionId::new("catalog:m1:v2").unwrap(),
            vec![MaterialDefinition::new(material_id, 2, "L-alanine v2").unwrap()],
            Vec::new(),
        ).unwrap();
        assert_eq!(
            declaration.validate_against_material_catalog(&different_version_catalog),
            Err(TargetDemandError::MaterialReferenceNotFound),
        );
    }

    #[test]
    fn peptidoglycan_profile_can_pin_mdap_while_leaving_its_supply_route_explicitly_unresolved() {
        use crate::profile::ProfileDefinition;

        let profile = ProfileId::new("profile:m1-mdap-route-gate").unwrap();
        let parameter = |id: &str, kind, subject: Option<&str>, status, value, unit: &str| {
            TargetDemandParameter::new(
                ParameterId::new(id).unwrap(),
                TargetDemandDomain::PeptidoglycanSupport,
                kind,
                subject.map(str::to_owned),
                status,
                value,
                provenance(&profile, unit),
                &profile,
            ).unwrap()
        };
        let chemotype = parameter(
            "pg:chemotype", TargetDemandParameterKind::PeptidoglycanChemotype, None,
            ParameterStatus::Approved,
            Some(TargetDemandValue::Descriptor("mDAP".to_owned())), "1",
        );
        let route = parameter(
            "pg:mdap:supply-route", TargetDemandParameterKind::PeptidoglycanSupplyRoute, None,
            ParameterStatus::Unresolved, None, "1",
        );
        let material = parameter(
            "pg:mdap:material", TargetDemandParameterKind::ConstituentMaterial,
            Some("stem-diamino-acid"), ParameterStatus::Unresolved, None, "1",
        );
        let declaration = ProfileTargetDemandDeclaration::new(
            profile.clone(), 1, vec![chemotype, route.clone(), material],
        ).unwrap();
        let required = vec![
            TargetDemandSlot::new(TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::PeptidoglycanChemotype, None).unwrap(),
            TargetDemandSlot::new(TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::PeptidoglycanSupplyRoute, None).unwrap(),
            TargetDemandSlot::new(TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::ConstituentMaterial,
                Some("stem-diamino-acid".to_owned())).unwrap(),
        ];
        let configured = ProfileDefinition::new(profile.clone(), 1, Vec::new()).unwrap()
            .with_required_target_demand_slots(required.clone()).unwrap()
            .with_target_demand_declaration(declaration.clone()).unwrap();

        assert_eq!(configured.target_demand_declaration(), Some(&declaration));
        assert_eq!(declaration.unresolved_parameters().count(), 2);
        assert!(!declaration.all_declared_parameters_execution_ready());
        let completeness = declaration.assess_completeness_against(&required);
        assert!(completeness.missing_slots().is_empty());
        assert_eq!(completeness.unresolved_slots().len(), 2);
        assert!(completeness.unresolved_slots().contains(&required[1]));
        assert!(completeness.unresolved_slots().contains(&required[2]));
        assert!(route.value().is_none());
    }

    #[test]
    fn peptidoglycan_profile_can_explicitly_select_the_succinylase_mdap_supply_route() {
        let profile = ProfileId::new("profile:m1-mdap-succinylase").unwrap();
        let route = TargetDemandParameter::new(
            ParameterId::new("pg:mdap:supply-route").unwrap(),
            TargetDemandDomain::PeptidoglycanSupport,
            TargetDemandParameterKind::PeptidoglycanSupplyRoute,
            None,
            ParameterStatus::Approved,
            Some(TargetDemandValue::Descriptor(
                "biosynthesis:mdap:succinylase:v1".to_owned(),
            )),
            provenance(&profile, "1"),
            &profile,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(
            profile.clone(), 1, vec![route.clone()],
        ).unwrap();
        let configured = crate::profile::ProfileDefinition::new(
            profile, 1, Vec::new(),
        ).unwrap()
            .with_required_target_demand_slots(vec![
                TargetDemandSlot::new(
                    TargetDemandDomain::PeptidoglycanSupport,
                    TargetDemandParameterKind::PeptidoglycanSupplyRoute,
                    None,
                ).unwrap(),
            ]).unwrap()
            .with_target_demand_declaration(declaration.clone()).unwrap();

        assert!(route.is_execution_ready());
        assert_eq!(route.value(), Some(&TargetDemandValue::Descriptor(
            "biosynthesis:mdap:succinylase:v1".to_owned(),
        )));
        assert_eq!(declaration.unresolved_parameters().count(), 0);
        assert!(declaration.all_declared_parameters_execution_ready());
        assert_eq!(configured.target_demand_declaration(), Some(&declaration));
    }

    #[test]
    fn first_profile_binds_exact_mdap_material_and_succinylase_route_but_leaves_amount_open() {
        let profile = ProfileId::new("profile:m1-mdap-succinylase").unwrap();
        let mdap = MaterialDefinitionReference::new(
            crate::identity::MaterialDefinitionId::new(
                "material:chebi-57791-meso-dap-dizwitterion",
            ).unwrap(),
            1,
        ).unwrap();
        let parameter = |id: &str, kind, subject: Option<&str>, status, value, unit: &str| {
            TargetDemandParameter::new(
                ParameterId::new(id).unwrap(),
                TargetDemandDomain::PeptidoglycanSupport,
                kind,
                subject.map(str::to_owned),
                status,
                value,
                provenance(&profile, unit),
                &profile,
            ).unwrap()
        };
        let declaration = ProfileTargetDemandDeclaration::new(
            profile.clone(),
            1,
            vec![
                parameter(
                    "pg:chemotype",
                    TargetDemandParameterKind::PeptidoglycanChemotype,
                    None,
                    ParameterStatus::Approved,
                    Some(TargetDemandValue::Descriptor("mDAP".to_owned())),
                    "1",
                ),
                parameter(
                    "pg:mdap:supply-route",
                    TargetDemandParameterKind::PeptidoglycanSupplyRoute,
                    None,
                    ParameterStatus::Approved,
                    Some(TargetDemandValue::Descriptor(
                        "biosynthesis:mdap:succinylase:v1".to_owned(),
                    )),
                    "1",
                ),
                parameter(
                    "pg:mdap:material",
                    TargetDemandParameterKind::ConstituentMaterial,
                    Some("stem-diamino-acid"),
                    ParameterStatus::Approved,
                    Some(TargetDemandValue::MaterialReference(mdap.clone())),
                    "1",
                ),
                parameter(
                    "pg:mdap:amount",
                    TargetDemandParameterKind::ConstituentRequiredAmount,
                    Some("stem-diamino-acid"),
                    ParameterStatus::Unresolved,
                    None,
                    "mol",
                ),
            ],
        ).unwrap();
        let required = vec![
            TargetDemandSlot::new(
                TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::PeptidoglycanChemotype,
                None,
            ).unwrap(),
            TargetDemandSlot::new(
                TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::PeptidoglycanSupplyRoute,
                None,
            ).unwrap(),
            TargetDemandSlot::new(
                TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::ConstituentMaterial,
                Some("stem-diamino-acid".to_owned()),
            ).unwrap(),
            TargetDemandSlot::new(
                TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::ConstituentRequiredAmount,
                Some("stem-diamino-acid".to_owned()),
            ).unwrap(),
        ];
        let configured = crate::profile::ProfileDefinition::new(
            profile.clone(), 1, Vec::new(),
        ).unwrap()
            .with_required_target_demand_slots(required.clone()).unwrap()
            .with_target_demand_declaration(declaration.clone()).unwrap();

        let base = crate::pg_chemistry::glm_material_catalog().unwrap();
        let catalog = crate::pg_chemistry::extend_material_catalog_with_meso_dap(
            &base,
            crate::identity::CatalogVersionId::new("catalog:m1-mdap-target-demand").unwrap(),
        ).unwrap();
        declaration.validate_against_material_catalog(&catalog).unwrap();
        assert_eq!(declaration.unresolved_parameters().count(), 1);
        assert!(!declaration.all_declared_parameters_execution_ready());
        let completeness = declaration.assess_completeness_against(&required);
        assert!(completeness.missing_slots().is_empty());
        assert_eq!(completeness.unresolved_slots(), &[required[3].clone()]);
        assert_eq!(
            configured.target_demand_declaration().unwrap()
                .parameters()
                .iter()
                .find(|parameter| {
                    parameter.domain() == TargetDemandDomain::PeptidoglycanSupport
                        && parameter.kind() == TargetDemandParameterKind::ConstituentMaterial
                        && parameter.subject() == Some("stem-diamino-acid")
                })
                .unwrap().value(),
            Some(&TargetDemandValue::MaterialReference(mdap)),
        );
    }

    #[test]
    fn peptidoglycan_profile_can_pin_nadph_dependent_dapb_cofactor_realization() {
        let profile = ProfileId::new("profile:m1-mdap-succinylase").unwrap();
        let cofactor = TargetDemandParameter::new(
            ParameterId::new("pg:mdap:dapb-cofactor").unwrap(),
            TargetDemandDomain::PeptidoglycanSupport,
            TargetDemandParameterKind::PeptidoglycanDapBCofactor,
            None,
            ParameterStatus::Approved,
            Some(TargetDemandValue::Descriptor("cofactor:nadph".to_owned())),
            provenance(&profile, "1"),
            &profile,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(
            profile.clone(), 1, vec![cofactor.clone()],
        ).unwrap();
        let configured = crate::profile::ProfileDefinition::new(
            profile, 1, Vec::new(),
        ).unwrap()
            .with_required_target_demand_slots(vec![
                TargetDemandSlot::new(
                    TargetDemandDomain::PeptidoglycanSupport,
                    TargetDemandParameterKind::PeptidoglycanDapBCofactor,
                    None,
                ).unwrap(),
            ]).unwrap()
            .with_target_demand_declaration(declaration.clone()).unwrap();

        assert!(cofactor.is_execution_ready());
        assert_eq!(cofactor.value(), Some(&TargetDemandValue::Descriptor(
            "cofactor:nadph".to_owned(),
        )));
        assert_eq!(declaration.unresolved_parameters().count(), 0);
        assert!(declaration.all_declared_parameters_execution_ready());
        assert_eq!(configured.target_demand_declaration(), Some(&declaration));
    }

    #[test]
    fn peptidoglycan_profile_pins_plp_as_retained_dapc_catalytic_cofactor() {
        let profile = ProfileId::new("profile:m1-mdap-succinylase").unwrap();
        let plp = MaterialDefinitionReference::new(
            crate::identity::MaterialDefinitionId::new(
                "material:chebi-597326-pyridoxal-5-phosphate-2-minus",
            ).unwrap(),
            1,
        ).unwrap();
        let cofactor = TargetDemandParameter::new(
            ParameterId::new("pg:mdap:dapc-cofactor").unwrap(),
            TargetDemandDomain::PeptidoglycanSupport,
            TargetDemandParameterKind::PeptidoglycanDapCCofactor,
            None,
            ParameterStatus::Approved,
            Some(TargetDemandValue::Descriptor("cofactor:plp(2-)".to_owned())),
            provenance(&profile, "1"),
            &profile,
        ).unwrap();
        let cofactor_material = TargetDemandParameter::new(
            ParameterId::new("pg:mdap:dapc-cofactor-material").unwrap(),
            TargetDemandDomain::PeptidoglycanSupport,
            TargetDemandParameterKind::ConstituentMaterial,
            Some("dapc-cofactor".to_owned()),
            ParameterStatus::Approved,
            Some(TargetDemandValue::MaterialReference(plp.clone())),
            provenance(&profile, "1"),
            &profile,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(
            profile.clone(), 1, vec![cofactor.clone(), cofactor_material],
        ).unwrap();
        let required = vec![
            TargetDemandSlot::new(
                TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::PeptidoglycanDapCCofactor,
                None,
            ).unwrap(),
            TargetDemandSlot::new(
                TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::ConstituentMaterial,
                Some("dapc-cofactor".to_owned()),
            ).unwrap(),
        ];
        let configured = crate::profile::ProfileDefinition::new(
            profile, 1, Vec::new(),
        ).unwrap()
            .with_required_target_demand_slots(required.clone()).unwrap()
            .with_target_demand_declaration(declaration.clone()).unwrap();
        let base = crate::pg_chemistry::glm_material_catalog().unwrap();
        let catalog = crate::pg_chemistry::extend_material_catalog_with_dap_c_plp_candidate(
            &base,
            crate::identity::CatalogVersionId::new("catalog:m1-dapc-plp-demand").unwrap(),
        ).unwrap();
        declaration.validate_against_material_catalog(&catalog).unwrap();

        assert!(cofactor.is_execution_ready());
        assert_eq!(cofactor.value(), Some(&TargetDemandValue::Descriptor(
            "cofactor:plp(2-)".to_owned(),
        )));
        assert_eq!(declaration.unresolved_parameters().count(), 0);
        assert!(declaration.all_declared_parameters_execution_ready());
        assert!(declaration.assess_completeness_against(&required)
            .is_complete_and_execution_ready());
        assert_eq!(
            declaration.parameters().iter()
                .find(|parameter| parameter.kind() == TargetDemandParameterKind::ConstituentMaterial
                    && parameter.subject() == Some("dapc-cofactor"))
                .unwrap().value(),
            Some(&TargetDemandValue::MaterialReference(plp)),
        );
        assert_eq!(configured.target_demand_declaration(), Some(&declaration));
    }

    #[test]
    fn peptidoglycan_profile_pins_zinc_as_retained_dape_catalytic_metal() {
        let profile = ProfileId::new("profile:m1-mdap-succinylase").unwrap();
        let zinc = MaterialDefinitionReference::new(
            crate::identity::MaterialDefinitionId::new(
                "material:chebi-29105-zinc-2-plus",
            ).unwrap(),
            1,
        ).unwrap();
        let cofactor = TargetDemandParameter::new(
            ParameterId::new("pg:mdap:dape-metal-cofactor").unwrap(),
            TargetDemandDomain::PeptidoglycanSupport,
            TargetDemandParameterKind::PeptidoglycanDapEMetalCofactor,
            None,
            ParameterStatus::Approved,
            Some(TargetDemandValue::Descriptor("cofactor:zn2+".to_owned())),
            provenance(&profile, "1"),
            &profile,
        ).unwrap();
        let cofactor_material = TargetDemandParameter::new(
            ParameterId::new("pg:mdap:dape-metal-material").unwrap(),
            TargetDemandDomain::PeptidoglycanSupport,
            TargetDemandParameterKind::ConstituentMaterial,
            Some("dape-cofactor".to_owned()),
            ParameterStatus::Approved,
            Some(TargetDemandValue::MaterialReference(zinc.clone())),
            provenance(&profile, "1"),
            &profile,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(
            profile.clone(), 1, vec![cofactor.clone(), cofactor_material],
        ).unwrap();
        let required = vec![
            TargetDemandSlot::new(
                TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::PeptidoglycanDapEMetalCofactor,
                None,
            ).unwrap(),
            TargetDemandSlot::new(
                TargetDemandDomain::PeptidoglycanSupport,
                TargetDemandParameterKind::ConstituentMaterial,
                Some("dape-cofactor".to_owned()),
            ).unwrap(),
        ];
        let configured = crate::profile::ProfileDefinition::new(
            profile, 1, Vec::new(),
        ).unwrap()
            .with_required_target_demand_slots(required.clone()).unwrap()
            .with_target_demand_declaration(declaration.clone()).unwrap();
        let base = crate::pg_chemistry::glm_material_catalog().unwrap();
        let catalog = crate::pg_chemistry::extend_material_catalog_with_dap_e_zinc_candidate(
            &base,
            crate::identity::CatalogVersionId::new("catalog:m1-dape-zinc-demand").unwrap(),
        ).unwrap();
        declaration.validate_against_material_catalog(&catalog).unwrap();

        assert!(cofactor.is_execution_ready());
        assert_eq!(cofactor.value(), Some(&TargetDemandValue::Descriptor(
            "cofactor:zn2+".to_owned(),
        )));
        assert_eq!(declaration.unresolved_parameters().count(), 0);
        assert!(declaration.all_declared_parameters_execution_ready());
        assert!(declaration.assess_completeness_against(&required)
            .is_complete_and_execution_ready());
        assert_eq!(
            declaration.parameters().iter()
                .find(|parameter| parameter.kind() == TargetDemandParameterKind::ConstituentMaterial
                    && parameter.subject() == Some("dape-cofactor"))
                .unwrap().value(),
            Some(&TargetDemandValue::MaterialReference(zinc)),
        );
        assert_eq!(configured.target_demand_declaration(), Some(&declaration));
    }

    #[test]
    fn peptidoglycan_profile_can_pin_magnesium_as_retained_lys_c_catalytic_cofactor() {
        let profile = ProfileId::new("profile:m1-mdap-succinylase").unwrap();
        let cofactor = TargetDemandParameter::new(
            ParameterId::new("pg:lys-c:cofactor").unwrap(),
            TargetDemandDomain::PeptidoglycanSupport,
            TargetDemandParameterKind::PeptidoglycanLysCCofactor,
            None,
            ParameterStatus::Approved,
            Some(TargetDemandValue::Descriptor("cofactor:mg2+".to_owned())),
            provenance(&profile, "1"),
            &profile,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(
            profile.clone(), 1, vec![cofactor.clone()],
        ).unwrap();
        let configured = crate::profile::ProfileDefinition::new(
            profile, 1, Vec::new(),
        ).unwrap()
            .with_required_target_demand_slots(vec![
                TargetDemandSlot::new(
                    TargetDemandDomain::PeptidoglycanSupport,
                    TargetDemandParameterKind::PeptidoglycanLysCCofactor,
                    None,
                ).unwrap(),
            ]).unwrap()
            .with_target_demand_declaration(declaration.clone()).unwrap();

        assert!(cofactor.is_execution_ready());
        assert_eq!(cofactor.value(), Some(&TargetDemandValue::Descriptor(
            "cofactor:mg2+".to_owned(),
        )));
        assert_eq!(declaration.unresolved_parameters().count(), 0);
        assert!(declaration.all_declared_parameters_execution_ready());
        assert_eq!(configured.target_demand_declaration(), Some(&declaration));
    }

    #[test]
    fn peptidoglycan_profile_can_pin_oxppp_as_nadph_regeneration_route() {
        let profile = ProfileId::new("profile:m1-mdap-succinylase").unwrap();
        let route = TargetDemandParameter::new(
            ParameterId::new("pg:mdap:nadph-regeneration-route").unwrap(),
            TargetDemandDomain::PeptidoglycanSupport,
            TargetDemandParameterKind::PeptidoglycanNadphRegenerationRoute,
            None,
            ParameterStatus::Approved,
            Some(TargetDemandValue::Descriptor("route:oxidative-pentose-phosphate".to_owned())),
            provenance(&profile, "1"),
            &profile,
        ).unwrap();
        let declaration = ProfileTargetDemandDeclaration::new(
            profile.clone(), 1, vec![route.clone()],
        ).unwrap();
        let configured = crate::profile::ProfileDefinition::new(
            profile, 1, Vec::new(),
        ).unwrap()
            .with_required_target_demand_slots(vec![
                TargetDemandSlot::new(
                    TargetDemandDomain::PeptidoglycanSupport,
                    TargetDemandParameterKind::PeptidoglycanNadphRegenerationRoute,
                    None,
                ).unwrap(),
            ]).unwrap()
            .with_target_demand_declaration(declaration.clone()).unwrap();

        assert!(route.is_execution_ready());
        assert_eq!(route.value(), Some(&TargetDemandValue::Descriptor(
            "route:oxidative-pentose-phosphate".to_owned(),
        )));
        assert_eq!(declaration.unresolved_parameters().count(), 0);
        assert!(declaration.all_declared_parameters_execution_ready());
        assert_eq!(configured.target_demand_declaration(), Some(&declaration));
    }

}
