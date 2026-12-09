//! Complete-feasible-set verification for aggregate-native material conversion.
//!
//! This module proves a narrow, explicit contract: every identified source
//! constituent is mapped to version-pinned output materials; each source's
//! mass and directly characterized elemental mass composition are conserved;
//! all output bounds are optimized over the shared composition simplex; and
//! an unidentified remainder is carried through unchanged.
//!
//! It does not authorize runtime execution, infer chemistry, convert quantity
//! bases, or infer elemental composition from molecular stoichiometry.

use std::{cmp::Ordering, collections::{BTreeMap, HashSet}};

use crate::{
    identity::{CatalogVersionId, MaterialDefinitionId},
    material::{CompositionCharacterization, MaterialCatalog, MaterialComposition},
    organism::MaterialDefinitionReference,
    quantity::{AmountOfSubstanceMol, MaterialQuantity, MaterialQuantityBasis, MaterialQuantityInterval, QuantityError},
    resolution::{BoundedAggregatePool, BoundedComposition, BoundedConstituentFraction, CompositionEvidence},
    transformation::TransformationAccountingLocation,
};

const CONSERVATION_TOLERANCE: f64 = 1.0e-9;
const FEASIBILITY_TOLERANCE: f64 = 1.0e-12;
const EXTREMA_ROUNDING_ULPS: f64 = 64.0;

/// One material output of a source constituent, expressed as kg output per
/// kg source. Every output remains a separately identified material and
/// disposition; waste and residuals are not silently discarded.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregateChemicalYield {
    material: MaterialDefinitionReference,
    mass_yield_per_unit_source: f64,
    disposition: super::aggregate_chemistry::AggregateOutputDisposition,
}

impl AggregateChemicalYield {
    pub fn new(
        material: MaterialDefinitionReference,
        mass_yield_per_unit_source: f64,
        disposition: super::aggregate_chemistry::AggregateOutputDisposition,
    ) -> Result<Self, AggregateFeasibleSetError> {
        if !mass_yield_per_unit_source.is_finite()
            || mass_yield_per_unit_source <= 0.0
            || mass_yield_per_unit_source > 1.0
        {
            return Err(AggregateFeasibleSetError::InvalidYield);
        }
        Ok(Self { material, mass_yield_per_unit_source, disposition })
    }

    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn mass_yield_per_unit_source(&self) -> f64 { self.mass_yield_per_unit_source }
    pub const fn disposition(&self) -> super::aggregate_chemistry::AggregateOutputDisposition {
        self.disposition
    }
}

/// Complete per-constituent mapping. A rule is valid only when all of the
/// source mass is assigned to explicit, identified outputs.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregateConstituentTransformation {
    source: MaterialDefinitionReference,
    outputs: Vec<AggregateChemicalYield>,
}

impl AggregateConstituentTransformation {
    pub fn new(
        source: MaterialDefinitionReference,
        outputs: Vec<AggregateChemicalYield>,
    ) -> Result<Self, AggregateFeasibleSetError> {
        if outputs.is_empty() {
            return Err(AggregateFeasibleSetError::MissingOutputDisposition);
        }
        for (index, output) in outputs.iter().enumerate() {
            if outputs[..index].iter().any(|prior| prior.material() == output.material()) {
                return Err(AggregateFeasibleSetError::DuplicateOutputMaterial);
            }
        }
        let total_yield: f64 = outputs.iter()
            .map(AggregateChemicalYield::mass_yield_per_unit_source)
            .sum();
        if !total_yield.is_finite()
            || (total_yield - 1.0).abs() > CONSERVATION_TOLERANCE
        {
            return Err(AggregateFeasibleSetError::MassNotConserved);
        }
        Ok(Self { source, outputs })
    }

    pub fn source(&self) -> &MaterialDefinitionReference { &self.source }
    pub fn outputs(&self) -> &[AggregateChemicalYield] { &self.outputs }
}

/// One projection of an output material over the entire joint feasible set.
/// It is not an independently spendable allocation; the proof retains the
/// source simplex and all per-constituent mappings.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregateChemicalOutputBound {
    material: MaterialDefinitionReference,
    disposition: super::aggregate_chemistry::AggregateOutputDisposition,
    quantity: MaterialQuantityInterval,
}

impl AggregateChemicalOutputBound {
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub const fn disposition(&self) -> super::aggregate_chemistry::AggregateOutputDisposition {
        self.disposition
    }
    pub const fn quantity(&self) -> MaterialQuantityInterval { self.quantity }
}

/// An explicitly evidenced molar identity-preserving transfer alongside the
/// mass-basis aggregate conversion. It carries no inferred mass conversion:
/// the exact molar quantity, material version, owners and snapshot are supplied
/// as independent source evidence and bound to concrete proposal ports.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregateMolarIdentityTransferEvidence {
    input_port_id: String,
    output_port_id: String,
    material: MaterialDefinitionReference,
    input_owner_ref: String,
    output_owner_ref: String,
    input_location: TransformationAccountingLocation,
    output_location: TransformationAccountingLocation,
    quantity: AmountOfSubstanceMol,
    source_snapshot_ref: String,
    evidence_reference: String,
}

impl AggregateMolarIdentityTransferEvidence {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        input_port_id: impl Into<String>,
        output_port_id: impl Into<String>,
        material: MaterialDefinitionReference,
        input_owner_ref: impl Into<String>,
        output_owner_ref: impl Into<String>,
        input_location: TransformationAccountingLocation,
        output_location: TransformationAccountingLocation,
        quantity: AmountOfSubstanceMol,
        source_snapshot_ref: impl Into<String>,
        evidence_reference: impl Into<String>,
    ) -> Result<Self, AggregateFeasibleSetError> {
        let input_port_id = input_port_id.into();
        let output_port_id = output_port_id.into();
        let input_owner_ref = input_owner_ref.into();
        let output_owner_ref = output_owner_ref.into();
        let source_snapshot_ref = source_snapshot_ref.into();
        let evidence_reference = evidence_reference.into();
        if input_port_id.trim().is_empty()
            || output_port_id.trim().is_empty()
            || input_port_id == output_port_id
            || input_owner_ref.trim().is_empty()
            || output_owner_ref.trim().is_empty()
            || input_owner_ref == output_owner_ref
            || !quantity.value().is_finite()
            || quantity.value() <= 0.0
            || source_snapshot_ref.trim().is_empty()
            || evidence_reference.trim().is_empty()
        {
            return Err(AggregateFeasibleSetError::InvalidMolarIdentityTransfer);
        }
        Ok(Self {
            input_port_id, output_port_id, material, input_owner_ref,
            output_owner_ref, input_location, output_location, quantity,
            source_snapshot_ref, evidence_reference,
        })
    }

    pub fn input_port_id(&self) -> &str { &self.input_port_id }
    pub fn output_port_id(&self) -> &str { &self.output_port_id }
    pub fn material(&self) -> &MaterialDefinitionReference { &self.material }
    pub fn input_owner_ref(&self) -> &str { &self.input_owner_ref }
    pub fn output_owner_ref(&self) -> &str { &self.output_owner_ref }
    pub const fn input_location(&self) -> TransformationAccountingLocation { self.input_location }
    pub const fn output_location(&self) -> TransformationAccountingLocation { self.output_location }
    pub const fn quantity(&self) -> AmountOfSubstanceMol { self.quantity }
    pub fn source_snapshot_ref(&self) -> &str { &self.source_snapshot_ref }
    pub fn evidence_reference(&self) -> &str { &self.evidence_reference }
}

/// A verifier-created proof record. Its fields are private and there is no
/// public constructor: callers cannot turn descriptive evidence into proof.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregateFeasibleSetProof {
    catalog_version: CatalogVersionId,
    source_total: MaterialQuantityInterval,
    source_composition: BoundedComposition,
    source_evidence: CompositionEvidence,
    input_bounds: Vec<(MaterialDefinitionReference, MaterialQuantityInterval)>,
    output_bounds: Vec<AggregateChemicalOutputBound>,
    molar_identity_transfers: Vec<AggregateMolarIdentityTransferEvidence>,
    unresolved_remainder: MaterialQuantityInterval,
    transformations: Vec<AggregateConstituentTransformation>,
    method: &'static str,
}

impl AggregateFeasibleSetProof {
    /// Derive an output composition only when the transformation is a
    /// one-to-one, unit-mass-yield relabeling of every identified constituent.
    /// This is an exact simplex isomorphism: all source fraction bounds and
    /// their shared correlations are preserved, and partial unknown remainder
    /// remains unchanged. General mappings must use a richer derived-set type.
    pub fn derive_exact_output_composition(
        &self,
    ) -> Result<ExactDerivedAggregateComposition, AggregateFeasibleSetError> {
        let mut output_constituents = Vec::with_capacity(self.source_composition.constituents().len());
        let mut output_keys = HashSet::with_capacity(self.source_composition.constituents().len());

        for source in self.source_composition.constituents() {
            let source_reference = MaterialDefinitionReference::new(
                source.material_id().clone(), source.material_version(),
            ).map_err(|_| AggregateFeasibleSetError::NotExactlyRepresentable)?;
            let rule = self.transformations.iter()
                .find(|candidate| candidate.source() == &source_reference)
                .ok_or(AggregateFeasibleSetError::NotExactlyRepresentable)?;
            if rule.outputs().len() != 1
                || rule.outputs()[0].mass_yield_per_unit_source() != 1.0
            {
                return Err(AggregateFeasibleSetError::NotExactlyRepresentable);
            }

            let output = &rule.outputs()[0];
            let key = (
                output.material().material_id().clone(),
                output.material().material_version(),
            );
            if !output_keys.insert(key) {
                return Err(AggregateFeasibleSetError::NotExactlyRepresentable);
            }

            output_constituents.push(
                BoundedConstituentFraction::new(
                    output.material().material_id().clone(),
                    output.material().material_version(),
                    source.fraction(),
                ).map_err(|_| AggregateFeasibleSetError::NotExactlyRepresentable)?,
            );
        }

        let composition = BoundedComposition::new(
            self.source_composition.characterization(),
            output_constituents,
        ).map_err(|_| AggregateFeasibleSetError::NotExactlyRepresentable)?;

        Ok(ExactDerivedAggregateComposition {
            proof: self.clone(),
            composition,
        })
    }

    pub fn catalog_version(&self) -> &CatalogVersionId { &self.catalog_version }
    pub const fn source_total(&self) -> MaterialQuantityInterval { self.source_total }
    pub fn source_composition(&self) -> &BoundedComposition { &self.source_composition }
    pub fn source_evidence(&self) -> &CompositionEvidence { &self.source_evidence }
    pub fn input_bounds(&self) -> &[(MaterialDefinitionReference, MaterialQuantityInterval)] {
        &self.input_bounds
    }
    pub fn output_bounds(&self) -> &[AggregateChemicalOutputBound] { &self.output_bounds }
    pub fn molar_identity_transfers(&self) -> &[AggregateMolarIdentityTransferEvidence] {
        &self.molar_identity_transfers
    }
    pub const fn unresolved_remainder(&self) -> MaterialQuantityInterval {
        self.unresolved_remainder
    }
    pub fn transformations(&self) -> &[AggregateConstituentTransformation] {
        &self.transformations
    }
    pub const fn method(&self) -> &'static str { self.method }
}

/// An exact output-composition projection retaining the verifier proof that
/// links it to its source. This representation is available only for bijective
/// one-to-one, unit-yield mappings; it never replaces general joint-set lineage.
#[derive(Debug, Clone, PartialEq)]
pub struct ExactDerivedAggregateComposition {
    proof: AggregateFeasibleSetProof,
    composition: BoundedComposition,
}

impl ExactDerivedAggregateComposition {
    pub fn proof(&self) -> &AggregateFeasibleSetProof { &self.proof }
    pub fn composition(&self) -> &BoundedComposition { &self.composition }
    pub const fn source_total(&self) -> MaterialQuantityInterval { self.proof.source_total }
    pub fn source_evidence(&self) -> &CompositionEvidence { &self.proof.source_evidence }
}


/// A single immutable aggregate result whose sibling output projections all
/// retain the same source feasible set and transformation mapping.
///
/// This is deliberately not a collection of independently materializable
/// bounded pools. Consumers that need to reason about several outputs must
/// retain this set as the common lineage object; the marginal bounds exposed
/// by each projection are not independent allocation permissions.
#[derive(Debug, Clone, PartialEq)]
pub struct CorrelatedAggregateOutputSet {
    proof: AggregateFeasibleSetProof,
}

/// Persistent accounting state for a realized output vector selected from one
/// shared proof. Once a concrete realization is verified, individual outputs
/// may be consumed independently up to that realization's remaining balance.
#[derive(Debug, Clone, PartialEq)]
pub struct CorrelatedAggregateOutputLedger {
    outputs: CorrelatedAggregateOutputSet,
    realized_mass_kg: Vec<f64>,
    withdrawn_mass_kg: Vec<f64>,
}

/// A borrowed view of one output projection. Its lifetime is tied to the
/// shared output set, so the projection is never created as a standalone
/// proof or pool by this API.
pub struct CorrelatedAggregateOutputProjection<'a> {
    proof: &'a AggregateFeasibleSetProof,
    output: &'a AggregateChemicalOutputBound,
}

impl CorrelatedAggregateOutputSet {
    pub fn from_verified_proof(
        proof: AggregateFeasibleSetProof,
    ) -> Result<Self, AggregateFeasibleSetError> {
        if proof.output_bounds.is_empty() {
            return Err(AggregateFeasibleSetError::MissingOutputDisposition);
        }
        Ok(Self { proof })
    }

    /// The common source proof and complete constituent-to-output mapping.
    pub fn source_proof(&self) -> &AggregateFeasibleSetProof {
        &self.proof
    }

    /// Every sibling output is exposed as a view over the same retained proof.
    /// No API here converts a projection into an independently spendable pool.
    pub fn outputs(&self) -> impl Iterator<Item = CorrelatedAggregateOutputProjection<'_>> {
        self.proof.output_bounds.iter().map(|output| {
            CorrelatedAggregateOutputProjection { proof: &self.proof, output }
        })
    }

    pub fn output_count(&self) -> usize {
        self.proof.output_bounds.len()
    }
}

impl<'a> CorrelatedAggregateOutputProjection<'a> {
    pub fn shared_source_proof(&self) -> &'a AggregateFeasibleSetProof {
        self.proof
    }

    pub fn material(&self) -> &'a MaterialDefinitionReference {
        self.output.material()
    }

    pub const fn disposition(&self) -> super::aggregate_chemistry::AggregateOutputDisposition {
        self.output.disposition()
    }

    pub const fn quantity_bounds(&self) -> MaterialQuantityInterval {
        self.output.quantity()
    }
}


/// Result of checking one exact vector of sibling output masses against the
/// shared source feasible set. Underdetermined mappings fail closed: this
/// API never guesses a source allocation when outputs do not identify one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JointOutputAllocationStatus {
    Feasible { source_total_kg: f64 },
    Infeasible,
    Underdetermined,
}

#[derive(Debug, Clone, PartialEq)]
enum LinearFeasibilitySolution {
    Unique(Vec<f64>),
    Inconsistent,
    Underdetermined,
}

impl CorrelatedAggregateOutputSet {
    /// Classify an exact output-mass vector in the same order as
    /// `outputs()`. A feasible result is returned only when the output
    /// mapping identifies one source-constituent allocation and a common
    /// source total satisfying every fraction/remainder bound.
    ///
    /// This is intentionally conservative: rank-deficient mappings return
    /// `Underdetermined` even if some feasible allocations may exist.
    pub fn classify_joint_output_allocation(
        &self,
        output_masses_kg: &[f64],
    ) -> Result<JointOutputAllocationStatus, AggregateFeasibleSetError> {
        let source_constituents = self.proof.source_composition.constituents();
        let source_count = source_constituents.len();
        let output_count = self.proof.output_bounds.len();
        if output_masses_kg.len() != output_count
            || output_masses_kg.iter().any(|value| !value.is_finite() || *value < 0.0)
            || output_count == 0
            || source_count == 0
        {
            return Err(AggregateFeasibleSetError::InvalidJointOutputVector);
        }

        // Enforce each verifier-declared marginal interval as well as the
        // joint source constraints checked below.
        for (output, mass) in self.proof.output_bounds.iter().zip(output_masses_kg) {
            let minimum = mass_quantity_kg(output.quantity().minimum())?;
            let maximum = mass_quantity_kg(output.quantity().maximum())?;
            if *mass < minimum - FEASIBILITY_TOLERANCE
                || *mass > maximum + FEASIBILITY_TOLERANCE
            {
                return Ok(JointOutputAllocationStatus::Infeasible);
            }
        }

        // Each row is one output projection; each column is one identified
        // source constituent. All rows share the same absolute source masses.
        let mut equations = Vec::with_capacity(output_count);
        for (output_index, output) in self.proof.output_bounds.iter().enumerate() {
            let mut row = Vec::with_capacity(source_count + 1);
            for constituent in source_constituents {
                let source = MaterialDefinitionReference::new(
                    constituent.material_id().clone(),
                    constituent.material_version(),
                ).map_err(|_| AggregateFeasibleSetError::NotExactlyRepresentable)?;
                let rule = self.proof.transformations.iter()
                    .find(|candidate| candidate.source() == &source)
                    .ok_or(AggregateFeasibleSetError::MissingConstituentRule)?;
                let yield_value = rule.outputs().iter()
                    .find(|candidate| {
                        candidate.material() == &output.material
                            && candidate.disposition() == output.disposition
                    })
                    .map_or(0.0, AggregateChemicalYield::mass_yield_per_unit_source);
                row.push(yield_value);
            }
            row.push(output_masses_kg[output_index]);
            equations.push(row);
        }

        let source_masses = match solve_unique_linear_system(equations, source_count) {
            LinearFeasibilitySolution::Unique(values) => values,
            LinearFeasibilitySolution::Inconsistent => {
                return Ok(JointOutputAllocationStatus::Infeasible);
            }
            LinearFeasibilitySolution::Underdetermined => {
                return Ok(JointOutputAllocationStatus::Underdetermined);
            }
        };

        let source_minimum = mass_quantity_kg(self.proof.source_total.minimum())?;
        let source_maximum = mass_quantity_kg(self.proof.source_total.maximum())?;
        let mut feasible_total_minimum = source_minimum;
        let mut feasible_total_maximum = source_maximum;
        let mut known_source_mass = 0.0;

        for (constituent, mass) in source_constituents.iter().zip(source_masses.iter()) {
            if *mass < -FEASIBILITY_TOLERANCE {
                return Ok(JointOutputAllocationStatus::Infeasible);
            }
            let mass = mass.max(0.0);
            known_source_mass += mass;
            let lower_fraction = constituent.fraction().minimum();
            let upper_fraction = constituent.fraction().maximum();

            if upper_fraction <= FEASIBILITY_TOLERANCE {
                if mass > FEASIBILITY_TOLERANCE {
                    return Ok(JointOutputAllocationStatus::Infeasible);
                }
            } else {
                feasible_total_minimum = feasible_total_minimum.max(mass / upper_fraction);
            }

            if lower_fraction > FEASIBILITY_TOLERANCE {
                feasible_total_maximum = feasible_total_maximum.min(mass / lower_fraction);
            }
        }

        let unresolved = self.proof.source_composition.unresolved_remainder_fraction()
            .map_err(|_| AggregateFeasibleSetError::InfeasibleJointComposition)?;
        let unresolved_minimum = unresolved.minimum();
        let unresolved_maximum = unresolved.maximum();

        if known_source_mass <= FEASIBILITY_TOLERANCE {
            if unresolved_minimum > 1.0 + FEASIBILITY_TOLERANCE
                || unresolved_maximum < 1.0 - FEASIBILITY_TOLERANCE
            {
                return Ok(JointOutputAllocationStatus::Infeasible);
            }
        } else {
            if unresolved_minimum >= 1.0 - FEASIBILITY_TOLERANCE {
                return Ok(JointOutputAllocationStatus::Infeasible);
            }
            feasible_total_minimum = feasible_total_minimum.max(
                known_source_mass / (1.0 - unresolved_minimum),
            );
            if unresolved_maximum < 1.0 - FEASIBILITY_TOLERANCE {
                feasible_total_maximum = feasible_total_maximum.min(
                    known_source_mass / (1.0 - unresolved_maximum),
                );
            }
        }

        if feasible_total_minimum.is_finite()
            && feasible_total_maximum.is_finite()
            && feasible_total_minimum <= feasible_total_maximum + FEASIBILITY_TOLERANCE
        {
            Ok(JointOutputAllocationStatus::Feasible {
                source_total_kg: feasible_total_minimum,
            })
        } else {
            Ok(JointOutputAllocationStatus::Infeasible)
        }
    }
}

impl CorrelatedAggregateOutputLedger {
    /// Select and verify one concrete realization from the shared bounded
    /// output set. This is the boundary between uncertain proof-space outputs
    /// and exact runtime inventory quantities.
    pub fn from_realized_outputs(
        outputs: CorrelatedAggregateOutputSet,
        realized_mass_kg: Vec<f64>,
    ) -> Result<Self, AggregateFeasibleSetError> {
        match outputs.classify_joint_output_allocation(&realized_mass_kg)? {
            JointOutputAllocationStatus::Feasible { .. } => {
                let withdrawn_mass_kg = vec![0.0; outputs.output_count()];
                Ok(Self { outputs, realized_mass_kg, withdrawn_mass_kg })
            }
            JointOutputAllocationStatus::Infeasible
            | JointOutputAllocationStatus::Underdetermined =>
                Err(AggregateFeasibleSetError::InfeasibleJointComposition),
        }
    }

    pub fn outputs(&self) -> &CorrelatedAggregateOutputSet { &self.outputs }
    pub fn realized_mass_kg(&self) -> &[f64] { &self.realized_mass_kg }
    pub fn withdrawn_mass_kg(&self) -> &[f64] { &self.withdrawn_mass_kg }
    pub fn remaining_mass_kg(&self) -> Vec<f64> {
        self.realized_mass_kg.iter().zip(&self.withdrawn_mass_kg)
            .map(|(realized, withdrawn)| (realized - withdrawn).max(0.0))
            .collect()
    }

    /// Stage a partial or complete withdrawal from a verified realization.
    /// All deltas are checked together before a replacement ledger is returned;
    /// the source proof and selected realization remain attached throughout.
    pub fn stage_joint_withdrawal(
        &self,
        withdrawal_mass_kg: &[f64],
    ) -> Result<Self, AggregateFeasibleSetError> {
        if withdrawal_mass_kg.len() != self.withdrawn_mass_kg.len()
            || withdrawal_mass_kg.iter().any(|value| !value.is_finite() || *value < 0.0)
        {
            return Err(AggregateFeasibleSetError::InvalidJointOutputVector);
        }
        let cumulative = self.withdrawn_mass_kg.iter()
            .zip(withdrawal_mass_kg)
            .map(|(prior, delta)| prior + delta)
            .collect::<Vec<_>>();
        if cumulative.iter().zip(&self.realized_mass_kg)
            .any(|(withdrawn, realized)| !withdrawn.is_finite()
                || *withdrawn > *realized + FEASIBILITY_TOLERANCE)
        {
            return Err(AggregateFeasibleSetError::InfeasibleJointComposition);
        }
        Ok(Self {
            outputs: self.outputs.clone(),
            realized_mass_kg: self.realized_mass_kg.clone(),
            withdrawn_mass_kg: cumulative,
        })
    }
}

fn mass_quantity_kg(quantity: MaterialQuantity) -> Result<f64, AggregateFeasibleSetError> {
    match quantity {
        MaterialQuantity::Mass(value) => Ok(value.value()),
        _ => Err(AggregateFeasibleSetError::UnsupportedQuantityBasis),
    }
}

/// Reduced-row-echelon elimination for a small exact-output system. A unique
/// source allocation is required; rank deficiency is not treated as proof.
fn solve_unique_linear_system(
    mut rows: Vec<Vec<f64>>,
    variable_count: usize,
) -> LinearFeasibilitySolution {
    let mut pivot_row = 0usize;
    let mut pivot_columns = Vec::new();

    for column in 0..variable_count {
        let selected = (pivot_row..rows.len())
            .max_by(|left, right| {
                rows[*left][column].abs().partial_cmp(&rows[*right][column].abs())
                    .unwrap_or(Ordering::Equal)
            });
        let Some(selected) = selected else { break };
        if rows[selected][column].abs() <= FEASIBILITY_TOLERANCE {
            continue;
        }
        rows.swap(pivot_row, selected);

        let pivot = rows[pivot_row][column];
        for value in rows[pivot_row].iter_mut().skip(column) {
            *value /= pivot;
        }

        for row_index in 0..rows.len() {
            if row_index == pivot_row { continue; }
            let factor = rows[row_index][column];
            if factor.abs() <= FEASIBILITY_TOLERANCE { continue; }
            for entry in column..=variable_count {
                rows[row_index][entry] -= factor * rows[pivot_row][entry];
            }
        }

        pivot_columns.push(column);
        pivot_row += 1;
        if pivot_row == rows.len() { break; }
    }

    for row in &rows {
        let coefficients_zero = row[..variable_count].iter()
            .all(|value| value.abs() <= FEASIBILITY_TOLERANCE);
        if coefficients_zero && row[variable_count].abs() > FEASIBILITY_TOLERANCE {
            return LinearFeasibilitySolution::Inconsistent;
        }
    }

    if pivot_columns.len() != variable_count {
        return LinearFeasibilitySolution::Underdetermined;
    }

    let mut solution = vec![0.0; variable_count];
    for (row_index, column) in pivot_columns.into_iter().enumerate() {
        solution[column] = rows[row_index][variable_count];
    }
    if solution.iter().any(|value| !value.is_finite()) {
        return LinearFeasibilitySolution::Inconsistent;
    }
    LinearFeasibilitySolution::Unique(solution)
}

/// Fail-closed reasons for rejecting an aggregate mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregateFeasibleSetError {
    UnsupportedQuantityBasis,
    InconsistentPoolComposition,
    InfeasibleJointComposition,
    MissingConstituentRule,
    ExtraneousConstituentRule,
    DuplicateConstituentRule,
    MissingOutputDisposition,
    DuplicateOutputMaterial,
    InvalidYield,
    MassNotConserved,
    UnknownMaterialDefinition,
    MissingElementalMassComposition,
    UnsupportedMaterialComposition,
    ElementalMassNotConserved,
    NotExactlyRepresentable,
    InvalidJointOutputVector,
    InvalidMolarIdentityTransfer,
    MolarIdentityTransferSnapshotMismatch,
    MolarIdentityTransferMaterialNotInCatalog,
    MolarIdentityTransferOverlapsMassProof,
    DuplicateMolarIdentityTransferPort,
    Quantity(QuantityError),
}

impl From<QuantityError> for AggregateFeasibleSetError {
    fn from(error: QuantityError) -> Self { Self::Quantity(error) }
}

/// Verify an aggregate conversion across every composition represented by
/// the pool's joint bounded simplex.
///
/// The operation is applied only to identified constituents. The unidentified
/// remainder is preserved exactly and is never assigned an identity or used
/// as a reaction input. All material quantities in this verifier are mass
/// basis; no mass/mole/count conversion is inferred.
pub fn verify_aggregate_feasible_set(
    pool: &BoundedAggregatePool,
    catalog: &MaterialCatalog,
    transformations: &[AggregateConstituentTransformation],
) -> Result<AggregateFeasibleSetProof, AggregateFeasibleSetError> {
    if pool.total().minimum().basis() != MaterialQuantityBasis::Mass
        || pool.total().maximum().basis() != MaterialQuantityBasis::Mass
        || pool.unresolved_remainder().minimum().basis() != MaterialQuantityBasis::Mass
        || pool.unresolved_remainder().maximum().basis() != MaterialQuantityBasis::Mass
    {
        return Err(AggregateFeasibleSetError::UnsupportedQuantityBasis);
    }

    let composition = pool.joint_composition();
    if composition.characterization() != pool.characterization()
        || composition.constituents().len() != pool.identified_constituent_count()
    {
        return Err(AggregateFeasibleSetError::InconsistentPoolComposition);
    }

    let remainder_fraction = composition.unresolved_remainder_fraction()
        .map_err(|_| AggregateFeasibleSetError::InfeasibleJointComposition)?;
    let expected_remainder = pool.total().checked_scale_fraction_interval(
        remainder_fraction.minimum(), remainder_fraction.maximum(),
    )?;
    if expected_remainder != pool.unresolved_remainder() {
        return Err(AggregateFeasibleSetError::InconsistentPoolComposition);
    }

    if transformations.len() != composition.constituents().len() {
        return Err(AggregateFeasibleSetError::MissingConstituentRule);
    }

    for (index, rule) in transformations.iter().enumerate() {
        if transformations[..index].iter().any(|prior| prior.source() == rule.source()) {
            return Err(AggregateFeasibleSetError::DuplicateConstituentRule);
        }
        let matching = composition.constituents().iter().any(|constituent| {
            constituent.material_id() == rule.source().material_id()
                && constituent.material_version() == rule.source().material_version()
        });
        if !matching {
            return Err(AggregateFeasibleSetError::ExtraneousConstituentRule);
        }
    }

    let mut input_bounds = Vec::with_capacity(composition.constituents().len());
    for constituent in composition.constituents() {
        let source = MaterialDefinitionReference::new(
            constituent.material_id().clone(), constituent.material_version(),
        ).map_err(|_| AggregateFeasibleSetError::UnknownMaterialDefinition)?;
        let rule = transformations.iter().find(|rule| rule.source() == &source)
            .ok_or(AggregateFeasibleSetError::MissingConstituentRule)?;

        let source_elements = elemental_mass_fractions(catalog, &source)?;
        verify_elemental_conservation(catalog, rule, &source_elements)?;

        let coefficients: Vec<f64> = composition.constituents().iter().map(|candidate| {
            if candidate.material_id() == source.material_id()
                && candidate.material_version() == source.material_version() { 1.0 } else { 0.0 }
        }).collect();
        let (minimum, maximum) = optimize_joint_fraction(composition, &coefficients, 0.0)?;
        let quantity = pool.total().checked_scale_fraction_interval(minimum, maximum)?;
        if quantity.maximum().is_positive() {
            input_bounds.push((source, quantity));
        }
    }

    let mut output_keys: Vec<(MaterialDefinitionReference, super::aggregate_chemistry::AggregateOutputDisposition)> = Vec::new();
    for rule in transformations {
        for output in rule.outputs() {
            let key = (output.material().clone(), output.disposition());
            if !output_keys.iter().any(|existing| existing == &key) {
                output_keys.push(key);
            }
        }
    }

    let mut output_bounds = Vec::with_capacity(output_keys.len());
    for (material, disposition) in output_keys {
        let coefficients: Vec<f64> = composition.constituents().iter().map(|constituent| {
            let source = MaterialDefinitionReference::new(
                constituent.material_id().clone(), constituent.material_version(),
            ).ok();
            source.and_then(|source| transformations.iter().find(|rule| rule.source() == &source))
                .and_then(|rule| rule.outputs().iter().find(|output| {
                    output.material() == &material && output.disposition() == disposition
                }))
                .map_or(0.0, AggregateChemicalYield::mass_yield_per_unit_source)
        }).collect();
        let (minimum, maximum) = optimize_joint_fraction(composition, &coefficients, 0.0)?;
        let quantity = pool.total().checked_scale_fraction_interval(minimum, maximum)?;
        if quantity.maximum().is_positive() {
            output_bounds.push(AggregateChemicalOutputBound { material, disposition, quantity });
        }
    }

    Ok(AggregateFeasibleSetProof {
        catalog_version: catalog.version_id().clone(),
        source_total: pool.total(),
        source_composition: composition.clone(),
        source_evidence: pool.evidence().clone(),
        input_bounds,
        output_bounds,
        molar_identity_transfers: Vec::new(),
        unresolved_remainder: pool.unresolved_remainder(),
        transformations: transformations.to_vec(),
        method: "bounded-simplex-linear-extrema-with-elemental-mass-balance-v1",
    })
}

/// Verify the mass-basis aggregate conversion and bind separately evidenced,
/// exact molar identity-preserving transfers to the same source snapshot.
/// These transfers are not converted to mass or included in the aggregate
/// simplex; their input/output material ports are validated independently.
pub fn verify_aggregate_feasible_set_with_molar_identity_transfers(
    pool: &BoundedAggregatePool,
    catalog: &MaterialCatalog,
    transformations: &[AggregateConstituentTransformation],
    transfers: Vec<AggregateMolarIdentityTransferEvidence>,
) -> Result<AggregateFeasibleSetProof, AggregateFeasibleSetError> {
    let mut proof = verify_aggregate_feasible_set(pool, catalog, transformations)?;
    let expected_snapshot = pool.evidence().source_reference();
    let mut port_ids = HashSet::new();
    for transfer in &transfers {
        if transfer.source_snapshot_ref() != expected_snapshot {
            return Err(AggregateFeasibleSetError::MolarIdentityTransferSnapshotMismatch);
        }
        if catalog.resolve_definition(
            transfer.material().material_id(),
            transfer.material().material_version(),
        ).is_none() {
            return Err(AggregateFeasibleSetError::MolarIdentityTransferMaterialNotInCatalog);
        }
        if proof.input_bounds().iter().any(|(material, _)| material == transfer.material())
            || proof.output_bounds().iter().any(|bound| bound.material() == transfer.material())
        {
            return Err(AggregateFeasibleSetError::MolarIdentityTransferOverlapsMassProof);
        }
        if !port_ids.insert(transfer.input_port_id().to_owned())
            || !port_ids.insert(transfer.output_port_id().to_owned())
        {
            return Err(AggregateFeasibleSetError::DuplicateMolarIdentityTransferPort);
        }
    }
    proof.molar_identity_transfers = transfers;
    if !proof.molar_identity_transfers.is_empty() {
        proof.method = "bounded-simplex-linear-extrema-with-elemental-mass-balance-and-exact-molar-identity-transfers-v1";
    }
    Ok(proof)
}

/// Resolve only directly characterized elemental mass composition. Missing
/// metadata or heterogeneous/unsupported forms reject the conversion; no
/// molecular weights or elemental fractions are inferred.
fn elemental_mass_fractions(
    catalog: &MaterialCatalog,
    material: &MaterialDefinitionReference,
) -> Result<BTreeMap<String, f64>, AggregateFeasibleSetError> {
    expand_elemental_mass_fractions(catalog, material, &mut HashSet::new())
}

fn expand_elemental_mass_fractions(
    catalog: &MaterialCatalog,
    material: &MaterialDefinitionReference,
    active: &mut HashSet<(MaterialDefinitionId, u32)>,
) -> Result<BTreeMap<String, f64>, AggregateFeasibleSetError> {
    let key = (material.material_id().clone(), material.material_version());
    if !active.insert(key.clone()) {
        return Err(AggregateFeasibleSetError::UnsupportedMaterialComposition);
    }
    let result = (|| {
        let definition = catalog.resolve_definition(material.material_id(), material.material_version())
            .ok_or(AggregateFeasibleSetError::UnknownMaterialDefinition)?;
        match definition.composition() {
            Some(MaterialComposition::ChemicallyDefined(chemical)) => {
                let composition = chemical.elemental_mass_composition()
                    .ok_or(AggregateFeasibleSetError::MissingElementalMassComposition)?;
                Ok(composition.fractions().iter().map(|entry| {
                    (entry.element_symbol().to_owned(), entry.mass_fraction().value())
                }).collect())
            }
            Some(MaterialComposition::Heterogeneous(composition))
                if composition.characterization() == CompositionCharacterization::Complete => {
                    let mut totals = BTreeMap::new();
                    for constituent in composition.constituents() {
                        let child = MaterialDefinitionReference::new(
                            constituent.material_id().clone(), constituent.material_version(),
                        ).map_err(|_| AggregateFeasibleSetError::UnknownMaterialDefinition)?;
                        let child_elements = expand_elemental_mass_fractions(catalog, &child, active)?;
                        let mass_fraction = constituent.mass_fraction().value();
                        for (symbol, fraction) in child_elements {
                            *totals.entry(symbol).or_insert(0.0) += mass_fraction * fraction;
                        }
                    }
                    Ok(totals)
                }
            Some(MaterialComposition::Heterogeneous(_)) =>
                Err(AggregateFeasibleSetError::UnsupportedMaterialComposition),
            None => Err(AggregateFeasibleSetError::MissingElementalMassComposition),
        }
    })();
    active.remove(&key);
    result
}

fn verify_elemental_conservation(
    catalog: &MaterialCatalog,
    rule: &AggregateConstituentTransformation,
    source_elements: &BTreeMap<String, f64>,
) -> Result<(), AggregateFeasibleSetError> {
    let mut output_elements = Vec::with_capacity(rule.outputs().len());
    for output in rule.outputs() {
        output_elements.push((
            output.mass_yield_per_unit_source(),
            elemental_mass_fractions(catalog, output.material())?,
        ));
    }

    let mut symbols: std::collections::BTreeSet<String> =
        source_elements.keys().cloned().collect();
    for (_, composition) in &output_elements {
        symbols.extend(composition.keys().cloned());
    }

    for symbol in symbols {
        let source_fraction = source_elements.get(&symbol).copied().unwrap_or(0.0);
        let output_fraction: f64 = output_elements.iter().map(|(yield_fraction, composition)| {
            yield_fraction * composition.get(&symbol).copied().unwrap_or(0.0)
        }).sum();
        if !output_fraction.is_finite()
            || (output_fraction - source_fraction).abs() > CONSERVATION_TOLERANCE
        {
            return Err(AggregateFeasibleSetError::ElementalMassNotConserved);
        }
    }
    Ok(())
}

/// Optimize a nonnegative linear function over the bounded composition
/// simplex. This uses a greedy LP solution: begin at all lower bounds, then
/// allocate the remaining simplex mass in coefficient order. The unresolved
/// fraction is an explicit slack variable for partial compositions.
fn optimize_joint_fraction(
    composition: &BoundedComposition,
    coefficients: &[f64],
    unresolved_coefficient: f64,
) -> Result<(f64, f64), AggregateFeasibleSetError> {
    if coefficients.len() != composition.constituents().len()
        || coefficients.iter().any(|value| !value.is_finite() || *value < 0.0)
        || !unresolved_coefficient.is_finite()
        || unresolved_coefficient < 0.0
    {
        return Err(AggregateFeasibleSetError::InfeasibleJointComposition);
    }

    let unresolved = composition.unresolved_remainder_fraction()
        .map_err(|_| AggregateFeasibleSetError::InfeasibleJointComposition)?;
    let mut variables: Vec<(f64, f64, f64)> = composition.constituents().iter()
        .zip(coefficients.iter())
        .map(|(constituent, coefficient)| {
            (constituent.fraction().minimum(), constituent.fraction().maximum(), *coefficient)
        })
        .collect();
    variables.push((unresolved.minimum(), unresolved.maximum(), unresolved_coefficient));

    let lower_sum: f64 = variables.iter().map(|variable| variable.0).sum();
    let upper_sum: f64 = variables.iter().map(|variable| variable.1).sum();
    if !lower_sum.is_finite() || !upper_sum.is_finite()
        || lower_sum > 1.0
        || upper_sum < 1.0
    {
        return Err(AggregateFeasibleSetError::InfeasibleJointComposition);
    }

    let minimize = optimize_simplex(&variables, true)?;
    let maximize = optimize_simplex(&variables, false)?;
    let rounding = FEASIBILITY_TOLERANCE * (variables.len() as f64 + 1.0)
        + EXTREMA_ROUNDING_ULPS * f64::EPSILON * (variables.len() as f64 + 1.0);
    Ok(((minimize - rounding).max(0.0), (maximize + rounding).min(1.0)))
}

fn optimize_simplex(
    variables: &[(f64, f64, f64)],
    minimize: bool,
) -> Result<f64, AggregateFeasibleSetError> {
    let mut allocation: Vec<f64> = variables.iter().map(|variable| variable.0).collect();
    let lower_sum: f64 = allocation.iter().sum();
    let mut remaining = 1.0 - lower_sum;
    if remaining < -FEASIBILITY_TOLERANCE {
        return Err(AggregateFeasibleSetError::InfeasibleJointComposition);
    }
    remaining = remaining.max(0.0);

    let mut order: Vec<usize> = (0..variables.len()).collect();
    order.sort_by(|left, right| {
        let ordering = variables[*left].2.partial_cmp(&variables[*right].2).unwrap_or(Ordering::Equal);
        if minimize { ordering } else { ordering.reverse() }
    });

    for index in order {
        if remaining <= 0.0 { break; }
        let capacity = (variables[index].1 - variables[index].0).max(0.0);
        let addition = capacity.min(remaining);
        allocation[index] += addition;
        remaining -= addition;
    }
    if remaining > FEASIBILITY_TOLERANCE {
        return Err(AggregateFeasibleSetError::InfeasibleJointComposition);
    }

    let result: f64 = allocation.iter().zip(variables.iter())
        .map(|(fraction, variable)| fraction * variable.2).sum();
    if !result.is_finite() {
        return Err(AggregateFeasibleSetError::InfeasibleJointComposition);
    }
    Ok(result.clamp(0.0, 1.0))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{
        aggregate_chemistry::{AggregateAtpEffect, AggregateChemicalEffectDefinition, AggregateChemicalEffectProposal, AggregateChemicalInput, AggregateChemicalOutput, AggregateCofactorDirection, AggregateCofactorEffect, AggregateEnergyEffect, AggregateInputDisposition, AggregateOutputDisposition, AggregateFeasibleSetEvidence},
        identity::{CatalogVersionId, MaterialDefinitionId, ProfileId, TransformationDefinitionId},
        material::{ChemicalComposition, CompositionCharacterization, ElementalMassComposition, ElementalMassFraction, MaterialCatalog, MaterialDefinition, MaterialInventoryEntry, MaterialMassFraction},
        quantity::{AmountOfSubstanceMol, EnergyJoule, MassKg, MaterialQuantity, MaterialQuantityInterval, VolumeCubicMetre},
        transformation::{TransformationAccountingLocation, TransformationPhaseVolumeCategory, TransformationPhaseVolumeDirection, TransformationPhaseVolumeEffect},
        environment::{BoundaryCondition, EnvironmentalConditions, Patch, PatchCoordinate, PatchPhaseVolumes, World, WorldGeometry, WorldOrigin},
        identity::{PatchId, WorldId},
        quantity::{LengthMetre, PhValue, PressurePascal, TemperatureKelvin},
        runtime::{AggregateChemicalEffectResolutionError, SimulationRuntimeState, TransformationOwnerResolutionError},
        profile::{ProfileCatalog, ProfileDefinition},
        organism::InternalResourceType,
        resolution::{
            AdaptiveMaterialPool, AdaptiveResolutionPolicy, BoundedConstituentFraction,
            BoundedMassFraction, BoundedMixedResolutionPool, BoundedComposition,
            ResolutionLevel,
        },
    };

    fn mass_value(quantity: MaterialQuantity) -> f64 {
        match quantity {
            MaterialQuantity::Mass(value) => value.value(),
            _ => panic!("expected mass basis"),
        }
    }

    pub(crate) fn reference(id: &str) -> MaterialDefinitionReference {
        MaterialDefinitionReference::new(MaterialDefinitionId::new(id).unwrap(), 1).unwrap()
    }

    pub(crate) fn material_definition(id: &str, element: &str) -> MaterialDefinition {
        let elemental = ElementalMassComposition::new(
            vec![ElementalMassFraction::new(
                element, MaterialMassFraction::new(1.0).unwrap(),
            ).unwrap()],
            "test evidence",
            "synthetic conservation fixture only",
        ).unwrap();
        let chemical = ChemicalComposition::new(format!("test:{id}"), None).unwrap()
            .with_elemental_mass_composition(elemental);
        MaterialDefinition::new(MaterialDefinitionId::new(id).unwrap(), 1, id).unwrap()
            .with_composition(MaterialComposition::ChemicallyDefined(chemical))
    }

    pub(crate) fn catalog(definitions: Vec<MaterialDefinition>) -> MaterialCatalog {
        MaterialCatalog::new(CatalogVersionId::new("catalog:v1").unwrap(), definitions, Vec::new()).unwrap()
    }

    pub(crate) fn aggregate_pool(
        composition: BoundedComposition,
        catalog: &MaterialCatalog,
        total_kg: f64,
    ) -> BoundedAggregatePool {
        aggregate_pool_with_source(composition, catalog, total_kg, "test:composition")
    }

    pub(crate) fn aggregate_pool_with_source(
        composition: BoundedComposition,
        catalog: &MaterialCatalog,
        total_kg: f64,
        source_reference: &str,
    ) -> BoundedAggregatePool {
        let pool = AdaptiveMaterialPool::new(
            ResolutionLevel::AggregatePool,
            MaterialQuantity::Mass(MassKg::new(total_kg).unwrap()),
            None,
        ).unwrap();
        let policy = AdaptiveResolutionPolicy::new(
            1, ResolutionLevel::AggregatePool, ResolutionLevel::AggregatePool,
            ResolutionLevel::IdentifiedMaterial, true, true,
        ).unwrap();
        let evidence = CompositionEvidence::new(source_reference, "synthetic fixture").unwrap();
        let proposal = pool.propose_bounded_mass_refinement(
            policy, &composition, evidence, catalog,
        ).unwrap();
        BoundedMixedResolutionPool::from_refinement_proposal(proposal).unwrap()
            .coarsen_to_aggregate()
    }

    pub(crate) fn proposal_from_proof(
        proof: &AggregateFeasibleSetProof,
        corrupt_output_quantity: bool,
        declare_locations: bool,
        input_owner_ref: &str,
        input_location: TransformationAccountingLocation,
        output_owner_ref: &str,
        output_location: TransformationAccountingLocation,
    ) -> AggregateChemicalEffectProposal {
        let mut inputs: Vec<AggregateChemicalInput> = proof.input_bounds().iter().enumerate().map(|(index, (material, quantity))| {
            let input = AggregateChemicalInput::new(
                format!("input-{index}"), input_owner_ref,
                material.clone(), *quantity, AggregateInputDisposition::Consumed,
            ).unwrap();
            if declare_locations { input.with_accounting_location(input_location) } else { input }
        }).collect();
        let mut outputs: Vec<AggregateChemicalOutput> = proof.output_bounds().iter().enumerate().map(|(index, bound)| {
            let quantity = if corrupt_output_quantity && index == 0 {
                MaterialQuantityInterval::new(
                    MaterialQuantity::Mass(MassKg::new(9.0).unwrap()),
                    MaterialQuantity::Mass(MassKg::new(11.0).unwrap()),
                ).unwrap()
            } else {
                bound.quantity()
            };
            let output = AggregateChemicalOutput::new(
                format!("output-{index}"), output_owner_ref,
                bound.material().clone(), quantity, bound.disposition(),
            ).unwrap();
            if declare_locations { output.with_accounting_location(output_location) } else { output }
        }).collect();
        for transfer in proof.molar_identity_transfers() {
            let quantity = MaterialQuantity::Amount(transfer.quantity());
            let interval = MaterialQuantityInterval::new(quantity, quantity).unwrap();
            inputs.push(AggregateChemicalInput::new(
                transfer.input_port_id(),
                transfer.input_owner_ref(),
                transfer.material().clone(),
                interval,
                AggregateInputDisposition::Consumed,
            ).unwrap().with_accounting_location(transfer.input_location()));
            outputs.push(AggregateChemicalOutput::new(
                transfer.output_port_id(),
                transfer.output_owner_ref(),
                transfer.material().clone(),
                interval,
                AggregateOutputDisposition::Coproduct,
            ).unwrap().with_accounting_location(transfer.output_location()));
        }
        let definition = AggregateChemicalEffectDefinition::new(
            TransformationDefinitionId::new("test.aggregate-conversion").unwrap(),
            1, ProfileId::new("profile:test").unwrap(),
            super::super::aggregate_chemistry::AggregateChemicalOperationKind::ChemicalConversion,
        ).unwrap();
        let energy = AggregateEnergyEffect::new(
            EnergyJoule::new(0.0).unwrap(), EnergyJoule::new(0.0).unwrap(),
            "evidence:neutral-energy",
        ).unwrap();
        let evidence = AggregateFeasibleSetEvidence::new(
            proof.source_evidence().source_reference(),
            "proof:test",
            proof.method(),
        ).unwrap();
        AggregateChemicalEffectProposal::new(
            definition, inputs, outputs, energy, Vec::new(), Vec::new(), evidence,
        ).unwrap()
    }

    fn complete_two_material_composition() -> BoundedComposition {
        BoundedComposition::new(
            CompositionCharacterization::Complete,
            vec![
                BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("source-a").unwrap(),
                    1, BoundedMassFraction::new(0.2, 0.6).unwrap(),
                ).unwrap(),
                BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("source-b").unwrap(),
                    1, BoundedMassFraction::new(0.4, 0.8).unwrap(),
                ).unwrap(),
            ],
        ).unwrap()
    }

    #[test]
    fn joint_simplex_proves_combined_output_is_exactly_the_source_total() {
        let catalog = catalog(vec![
            material_definition("source-a", "element-e"),
            material_definition("source-b", "element-e"),
            material_definition("product", "element-e"),
        ]);
        let composition = complete_two_material_composition();
        let pool = aggregate_pool(composition, &catalog, 10.0);
        let rule_a = AggregateConstituentTransformation::new(
            reference("source-a"),
            vec![AggregateChemicalYield::new(
                reference("product"), 1.0,
                super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
            ).unwrap()],
        ).unwrap();
        let rule_b = AggregateConstituentTransformation::new(
            reference("source-b"),
            vec![AggregateChemicalYield::new(
                reference("product"), 1.0,
                super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
            ).unwrap()],
        ).unwrap();

        let proof = verify_aggregate_feasible_set(&pool, &catalog, &[rule_a, rule_b]).unwrap();
        assert_eq!(
            proof.derive_exact_output_composition(),
            Err(AggregateFeasibleSetError::NotExactlyRepresentable),
        );
        assert!((mass_value(proof.output_bounds()[0].quantity().minimum()) - 10.0).abs() < 1.0e-9);
        assert!((mass_value(proof.output_bounds()[0].quantity().maximum()) - 10.0).abs() < 1.0e-9);

        let mismatched = proposal_from_proof(&proof, true, true, "owner:aggregate-source", TransformationAccountingLocation::OrganismAcquiredMaterial, "owner:aggregate-product", TransformationAccountingLocation::OrganismProductInventory);
        assert_eq!(
            mismatched.bind_feasible_set_proof(proof.clone()),
            Err(crate::aggregate_chemistry::AggregateChemicalEffectError::FeasibleSetProofOutputMismatch),
        );

        let proposal = proposal_from_proof(&proof, false, true, "owner:aggregate-source", TransformationAccountingLocation::OrganismAcquiredMaterial, "owner:aggregate-product", TransformationAccountingLocation::OrganismProductInventory);
        let bound = proposal.bind_feasible_set_proof(proof).unwrap();
        assert!(!bound.is_runtime_executable());
    }

    #[test]
    fn bijective_unit_yield_mapping_preserves_the_exact_joint_composition() {
        let catalog = catalog(vec![
            material_definition("source-a", "element-e"),
            material_definition("source-b", "element-e"),
            material_definition("product-a", "element-e"),
            material_definition("product-b", "element-e"),
        ]);
        let pool = aggregate_pool(complete_two_material_composition(), &catalog, 10.0);
        let rules = vec![
            AggregateConstituentTransformation::new(
                reference("source-a"),
                vec![AggregateChemicalYield::new(
                    reference("product-a"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap()],
            ).unwrap(),
            AggregateConstituentTransformation::new(
                reference("source-b"),
                vec![AggregateChemicalYield::new(
                    reference("product-b"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap()],
            ).unwrap(),
        ];
        let proof = verify_aggregate_feasible_set(&pool, &catalog, &rules).unwrap();
        let derived = proof.derive_exact_output_composition().unwrap();
        let materialized = crate::resolution::BoundedMixedResolutionPool::from_exact_derived_composition(&derived).unwrap();

        assert_eq!(materialized.source_total(), proof.source_total());
        assert_eq!(materialized.characterization(), proof.source_composition().characterization());
        assert_eq!(materialized.joint_composition(), derived.composition());
        assert_eq!(materialized.allocations().len(), 2);
        assert_eq!(
            materialized.unresolved_remainder(),
            proof.unresolved_remainder(),
        );
        assert_eq!(derived.proof(), &proof);
        assert_eq!(
            derived.composition().characterization(),
            proof.source_composition().characterization(),
        );
        assert_eq!(derived.composition().constituents().len(), 2);
        assert_eq!(
            derived.composition().constituents()[0].material_id(),
            &MaterialDefinitionId::new("product-a").unwrap(),
        );
        assert_eq!(
            derived.composition().constituents()[1].material_id(),
            &MaterialDefinitionId::new("product-b").unwrap(),
        );
        for (source, output) in proof.source_composition().constituents()
            .iter().zip(derived.composition().constituents())
        {
            assert_eq!(source.fraction(), output.fraction());
        }
        assert_eq!(
            derived.composition().unresolved_remainder_fraction().unwrap(),
            proof.source_composition().unresolved_remainder_fraction().unwrap(),
        );
    }

    #[test]
    fn proof_binding_rejects_ports_without_typed_accounting_locations() {
        let catalog = catalog(vec![
            material_definition("source-a", "element-e"),
            material_definition("source-b", "element-e"),
            material_definition("product", "element-e"),
        ]);
        let pool = aggregate_pool(complete_two_material_composition(), &catalog, 10.0);
        let rules = vec![
            AggregateConstituentTransformation::new(
                reference("source-a"),
                vec![AggregateChemicalYield::new(
                    reference("product"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap()],
            ).unwrap(),
            AggregateConstituentTransformation::new(
                reference("source-b"),
                vec![AggregateChemicalYield::new(
                    reference("product"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap()],
            ).unwrap(),
        ];
        let proof = verify_aggregate_feasible_set(&pool, &catalog, &rules).unwrap();
        let proposal = proposal_from_proof(&proof, false, false, "owner:aggregate-source", TransformationAccountingLocation::OrganismAcquiredMaterial, "owner:aggregate-product", TransformationAccountingLocation::OrganismProductInventory);

        assert_eq!(
            proposal.bind_feasible_set_proof(proof),
            Err(crate::aggregate_chemistry::AggregateChemicalEffectError::MissingAccountingLocation),
        );
    }

    #[test]
    fn exact_partial_output_pool_materialization_preserves_unknown_remainder() {
        let catalog = catalog(vec![
            material_definition("source", "element-e"),
            material_definition("product", "element-e"),
        ]);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Partial,
            vec![BoundedConstituentFraction::new(
                MaterialDefinitionId::new("source").unwrap(),
                1, BoundedMassFraction::new(0.2, 0.6).unwrap(),
            ).unwrap()],
        ).unwrap();
        let pool = aggregate_pool(composition, &catalog, 10.0);
        let rule = AggregateConstituentTransformation::new(
            reference("source"),
            vec![AggregateChemicalYield::new(
                reference("product"), 1.0,
                super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
            ).unwrap()],
        ).unwrap();
        let proof = verify_aggregate_feasible_set(&pool, &catalog, &[rule]).unwrap();
        let derived = proof.derive_exact_output_composition().unwrap();
        let materialized = crate::resolution::BoundedMixedResolutionPool::from_exact_derived_composition(&derived).unwrap();

        assert_eq!(materialized.allocations().len(), 1);
        assert!((mass_value(materialized.allocations()[0].quantity().minimum()) - 2.0).abs() < 1.0e-9);
        assert!((mass_value(materialized.allocations()[0].quantity().maximum()) - 6.0).abs() < 1.0e-9);
        assert!((mass_value(materialized.unresolved_remainder().minimum()) - 4.0).abs() < 1.0e-9);
        assert!((mass_value(materialized.unresolved_remainder().maximum()) - 8.0).abs() < 1.0e-9);
        assert_eq!(materialized.joint_composition(), derived.composition());
    }

    #[test]
    fn proof_bound_ports_resolve_to_authoritative_runtime_owner_classes() {
        let catalog = catalog(vec![
            material_definition("source-a", "element-e"),
            material_definition("source-b", "element-e"),
            material_definition("product", "element-e"),
        ]);
        let pool = aggregate_pool(complete_two_material_composition(), &catalog, 10.0);
        let rules = vec![
            AggregateConstituentTransformation::new(
                reference("source-a"),
                vec![AggregateChemicalYield::new(
                    reference("product"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap()],
            ).unwrap(),
            AggregateConstituentTransformation::new(
                reference("source-b"),
                vec![AggregateChemicalYield::new(
                    reference("product"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap()],
            ).unwrap(),
        ];
        let proof = verify_aggregate_feasible_set(&pool, &catalog, &rules).unwrap();
        let proposal = proposal_from_proof(
            &proof, false, true, "patch:0",
            TransformationAccountingLocation::EnvironmentalMaterial,
            "patch:0", TransformationAccountingLocation::EnvironmentalMaterial,
        );
        let verified = proposal.bind_feasible_set_proof(proof).unwrap();

        let geometry = WorldGeometry::new(
            LengthMetre::new(1.0).unwrap(),
            LengthMetre::new(2.0).unwrap(),
            WorldOrigin::new(0.0, 0.0).unwrap(),
        ).unwrap();
        let patch = Patch::new(
            PatchId::new("patch:0").unwrap(),
            PatchCoordinate::new(0, 0),
            Vec::new(),
            EnvironmentalConditions::new(
                TemperatureKelvin::new(293.15).unwrap(),
                PhValue::new(7.0).unwrap(),
                Some(PressurePascal::new(101_325.0).unwrap()),
            ),
        ).unwrap();
        let world = World::new(
            WorldId::new("world:aggregate-owner-test").unwrap(),
            geometry, BoundaryCondition::Closed, vec![patch],
        ).unwrap();
        let runtime = SimulationRuntimeState::new(world);

        let owners = runtime.resolve_aggregate_chemical_effect_owners(&verified).unwrap();
        assert_eq!(owners.inputs.len(), 2);
        assert_eq!(owners.outputs.len(), 1);
        assert!(owners.inputs.iter().all(|(_, owner)| matches!(owner, crate::runtime::ResolvedTransformationOwner::EnvironmentalPatch(_))));
        assert!(owners.outputs.iter().all(|(_, owner)| matches!(owner, crate::runtime::ResolvedTransformationOwner::EnvironmentalPatch(_))));

        let wrong_location = proposal_from_proof(
            &verified.proof().clone(), false, true, "patch:0",
            TransformationAccountingLocation::OrganismAcquiredMaterial,
            "patch:0", TransformationAccountingLocation::EnvironmentalMaterial,
        ).bind_feasible_set_proof(verified.proof().clone()).unwrap();
        assert!(matches!(
            runtime.resolve_aggregate_chemical_effect_owners(&wrong_location),
            Err(AggregateChemicalEffectResolutionError::Owner(
                TransformationOwnerResolutionError::OwnerLocationMismatch,
            )),
        ));
    }

    #[test]
    fn exact_profile_authorized_aggregate_effect_stages_outputs_without_publishing_source() {
        let catalog = catalog(vec![
            material_definition("source", "element-e"),
            material_definition("product", "element-e"),
            material_definition("coproduct", "element-e"),
            material_definition("cofactor", "element-e"),
        ]);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Complete,
            vec![BoundedConstituentFraction::new(
                MaterialDefinitionId::new("source").unwrap(),
                1, BoundedMassFraction::new(1.0, 1.0).unwrap(),
            ).unwrap()],
        ).unwrap();
        let pool = aggregate_pool(composition, &catalog, 1.0);
        let rule = AggregateConstituentTransformation::new(
            reference("source"),
            vec![
                AggregateChemicalYield::new(
                    reference("product"), 0.4,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap(),
                AggregateChemicalYield::new(
                    reference("coproduct"), 0.6,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Coproduct,
                ).unwrap(),
            ],
        ).unwrap();
        let proof = verify_aggregate_feasible_set(&pool, &catalog, &[rule]).unwrap();
        let proposal = proposal_from_proof(
            &proof, false, true, "patch:0",
            TransformationAccountingLocation::EnvironmentalMaterial,
            "organism:1/R6",
            TransformationAccountingLocation::OrganismResourcePool(InternalResourceType::UsableCarbohydrates),
        ).with_atp_effect(AggregateAtpEffect::new(
            "organism:1/atp",
            AmountOfSubstanceMol::new(0.0).unwrap(),
            AmountOfSubstanceMol::new(0.2).unwrap(),
            "state-change:aggregate-atp",
            "evidence:aggregate-atp",
        ).unwrap()).with_cofactor_effect(
            AggregateCofactorEffect::new(
                "organism:1/acquired",
                reference("cofactor"),
                crate::quantity::MaterialQuantityInterval::new(
                    MaterialQuantity::Mass(MassKg::new(0.1).unwrap()),
                    MaterialQuantity::Mass(MassKg::new(0.1).unwrap()),
                ).unwrap(),
                AggregateCofactorDirection::Produced,
                "evidence:aggregate-cofactor",
            ).unwrap().with_accounting_location(
                TransformationAccountingLocation::OrganismAcquiredMaterial,
            ).with_state_change_reference("state-change:aggregate-cofactor"),
        ).with_phase_volume_effects(vec![
            TransformationPhaseVolumeEffect::supported(
                "patch:0",
                TransformationPhaseVolumeCategory::Aqueous,
                TransformationPhaseVolumeDirection::Increase,
                VolumeCubicMetre::new(0.01).unwrap(),
                "state-change:aggregate-phase-volume",
                "synthetic test volume basis",
                "synthetic test evidence",
            ).unwrap(),
        ]);
        let verified = proposal.bind_feasible_set_proof(proof).unwrap();
        let transaction_record = crate::transaction::AggregateChemicalEffectRecord::from_verified_effect(
            &verified, 1,
        ).unwrap();
        assert_eq!(transaction_record.definition_id(), "test.aggregate-conversion");
        assert_eq!(transaction_record.profile_id(), "profile:test");
        assert_eq!(transaction_record.profile_version(), 1);
        assert_eq!(transaction_record.inputs().len(), 1);
        assert_eq!(transaction_record.outputs().len(), 2);
        assert_eq!(transaction_record.source_composition().len(), 1);
        assert_eq!(transaction_record.source_to_output_mapping().len(), 2);
        assert_eq!(transaction_record.source_to_output_mapping()[0].output_material_id(), "product");
        assert_eq!(transaction_record.source_to_output_mapping()[1].output_material_id(), "coproduct");
        assert_eq!(transaction_record.cofactor_effects().len(), 1);
        assert_eq!(transaction_record.cofactor_effects()[0].material_id(), "cofactor");
        assert_eq!(
            transaction_record.cofactor_effects()[0].state_change_reference(),
            "state-change:aggregate-cofactor",
        );
        assert_eq!(transaction_record.atp_owner_reference(), Some("organism:1/atp"));
        assert_eq!(transaction_record.atp_produced_mol(), Some(0.2));
        assert_eq!(transaction_record.phase_volume_effects().len(), 1);

        let profile_id = ProfileId::new("profile:test").unwrap();
        let profile_definition = AggregateChemicalEffectDefinition::new(
            TransformationDefinitionId::new("test.aggregate-conversion").unwrap(),
            1, profile_id.clone(),
            super::super::aggregate_chemistry::AggregateChemicalOperationKind::ChemicalConversion,
        ).unwrap();
        let profile_catalog = ProfileCatalog::new(
            CatalogVersionId::new("test-profile-catalog").unwrap(),
            vec![ProfileDefinition::new(profile_id, 1, Vec::new()).unwrap()
                .with_aggregate_chemical_effect_definitions(vec![profile_definition]).unwrap()],
        ).unwrap();

        let patch = Patch::new(
            PatchId::new("patch:0").unwrap(),
            PatchCoordinate::new(0, 0),
            vec![MaterialInventoryEntry::new(
                MaterialDefinitionId::new("source").unwrap(),
                1, MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
            ).unwrap()],
            EnvironmentalConditions::new(
                TemperatureKelvin::new(293.15).unwrap(),
                PhValue::new(7.0).unwrap(),
                Some(PressurePascal::new(101_325.0).unwrap()),
            ),
        ).unwrap().with_phase_volumes(PatchPhaseVolumes::new(
            VolumeCubicMetre::new(0.2).unwrap(),
            VolumeCubicMetre::new(0.1).unwrap(),
            VolumeCubicMetre::new(0.05).unwrap(),
            VolumeCubicMetre::new(0.1).unwrap(),
            Some(VolumeCubicMetre::new(0.2).unwrap()),
        ).unwrap());
        let world = World::new(
            WorldId::new("world:aggregate-stage-test").unwrap(),
            WorldGeometry::new(
                LengthMetre::new(1.0).unwrap(),
                LengthMetre::new(2.0).unwrap(),
                WorldOrigin::new(0.0, 0.0).unwrap(),
            ).unwrap(),
            BoundaryCondition::Closed,
            vec![patch],
        ).unwrap();
        let mut runtime = SimulationRuntimeState::new(world);
        runtime.register_organism(crate::runtime::tests::organism(
            crate::organism::ResourcePoolContents::ExplicitlyAbsent,
        )).unwrap();
        let original_source_stock = runtime.world().patches()[0].material_inventories()[0].quantity();

        let mut candidate = runtime.clone();
        candidate.stage_verified_aggregate_chemical_effect(
            &verified, &profile_catalog, 1, &catalog,
        ).unwrap();

        assert_eq!(runtime.world().patches()[0].material_inventories()[0].quantity(), original_source_stock);
        assert!(candidate.world().patches()[0].material_inventories().is_empty());
        let output_pool = candidate.organisms()[0].materials().resources()
            .pool(InternalResourceType::UsableCarbohydrates).contents();
        let crate::organism::ResourcePoolContents::Present(output_entries) = output_pool else {
            panic!("point-valued aggregate outputs must materialize as identified inventory");
        };
        assert_eq!(output_entries.len(), 2);
        assert_eq!(output_entries[0].material_id().as_str(), "product");
        assert_eq!(mass_value(output_entries[0].quantity()), 0.4);
        assert_eq!(output_entries[1].material_id().as_str(), "coproduct");
        assert_eq!(mass_value(output_entries[1].quantity()), 0.6);

        let organism_after = &candidate.organisms()[0];
        assert_eq!(organism_after.materials().resources().atp_reserve().amount().value(), 0.2);
        let acquired = organism_after.materials().acquired_material().contents();
        let crate::organism::AcquiredMaterialContents::Present(acquired_entries) = acquired else {
            panic!("cofactor production must update the acquired-material owner");
        };
        assert!(acquired_entries.iter().any(|entry| {
            entry.material_id().as_str() == "cofactor"
                && mass_value(entry.quantity()) == 0.1
        }));
        assert!((candidate.world().patches()[0].phase_volumes().unwrap().aqueous().value() - 0.21).abs() < 1.0e-9);
    }

    #[test]
    fn partial_unknown_remainder_is_preserved_and_never_assigned_to_a_reaction() {
        let catalog = catalog(vec![
            material_definition("known-source", "element-e"),
            material_definition("known-product", "element-e"),
        ]);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Partial,
            vec![BoundedConstituentFraction::new(
                MaterialDefinitionId::new("known-source").unwrap(),
                1, BoundedMassFraction::new(0.2, 0.6).unwrap(),
            ).unwrap()],
        ).unwrap();
        let pool = aggregate_pool(composition, &catalog, 10.0);
        let rule = AggregateConstituentTransformation::new(
            reference("known-source"),
            vec![AggregateChemicalYield::new(
                reference("known-product"), 1.0,
                super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
            ).unwrap()],
        ).unwrap();

        let proof = verify_aggregate_feasible_set(&pool, &catalog, &[rule]).unwrap();
        assert!((mass_value(proof.output_bounds()[0].quantity().minimum()) - 2.0).abs() < 1.0e-9);
        assert!((mass_value(proof.output_bounds()[0].quantity().maximum()) - 6.0).abs() < 1.0e-9);
        assert!((mass_value(proof.unresolved_remainder().minimum()) - 4.0).abs() < 1.0e-9);
        assert!((mass_value(proof.unresolved_remainder().maximum()) - 8.0).abs() < 1.0e-9);
    }

    #[test]
    fn rejects_elemental_imbalance_even_when_total_mass_is_balanced() {
        let catalog = catalog(vec![
            material_definition("source", "element-e"),
            material_definition("product", "element-f"),
        ]);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Complete,
            vec![BoundedConstituentFraction::new(
                MaterialDefinitionId::new("source").unwrap(),
                1, BoundedMassFraction::new(1.0, 1.0).unwrap(),
            ).unwrap()],
        ).unwrap();
        let pool = aggregate_pool(composition, &catalog, 1.0);
        let rule = AggregateConstituentTransformation::new(
            reference("source"),
            vec![AggregateChemicalYield::new(
                reference("product"), 1.0,
                super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
            ).unwrap()],
        ).unwrap();

        assert_eq!(
            verify_aggregate_feasible_set(&pool, &catalog, &[rule]),
            Err(AggregateFeasibleSetError::ElementalMassNotConserved),
        );
    }

    #[test]
    fn rejects_materials_without_direct_elemental_mass_evidence() {
        let source = MaterialDefinition::new(
            MaterialDefinitionId::new("source").unwrap(), 1, "source",
        ).unwrap();
        let product = material_definition("product", "element-e");
        let catalog = catalog(vec![source, product]);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Complete,
            vec![BoundedConstituentFraction::new(
                MaterialDefinitionId::new("source").unwrap(),
                1, BoundedMassFraction::new(1.0, 1.0).unwrap(),
            ).unwrap()],
        ).unwrap();
        let pool = aggregate_pool(composition, &catalog, 1.0);
        let rule = AggregateConstituentTransformation::new(
            reference("source"),
            vec![AggregateChemicalYield::new(
                reference("product"), 1.0,
                super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
            ).unwrap()],
        ).unwrap();

        assert_eq!(
            verify_aggregate_feasible_set(&pool, &catalog, &[rule]),
            Err(AggregateFeasibleSetError::MissingElementalMassComposition),
        );
    }
    #[test]
    fn multi_output_projections_retain_one_shared_source_feasible_set() {
        let catalog = catalog(vec![
            material_definition("source-a", "element-e"),
            material_definition("source-b", "element-e"),
            material_definition("output-a", "element-e"),
            material_definition("output-b", "element-e"),
        ]);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Complete,
            vec![
                BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("source-a").unwrap(),
                    1, BoundedMassFraction::new(0.0, 1.0).unwrap(),
                ).unwrap(),
                BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("source-b").unwrap(),
                    1, BoundedMassFraction::new(0.0, 1.0).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        let pool = aggregate_pool(composition, &catalog, 10.0);
        let transformations = vec![
            AggregateConstituentTransformation::new(
                reference("source-a"),
                vec![AggregateChemicalYield::new(
                    reference("output-a"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap()],
            ).unwrap(),
            AggregateConstituentTransformation::new(
                reference("source-b"),
                vec![AggregateChemicalYield::new(
                    reference("output-b"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Coproduct,
                ).unwrap()],
            ).unwrap(),
        ];

        let proof = verify_aggregate_feasible_set(&pool, &catalog, &transformations).unwrap();
        let shared = CorrelatedAggregateOutputSet::from_verified_proof(proof).unwrap();
        let outputs: Vec<_> = shared.outputs().collect();

        assert_eq!(shared.output_count(), 2);
        assert_eq!(outputs.len(), 2);
        assert_eq!(outputs[0].material().material_id().as_str(), "output-a");
        assert_eq!(outputs[1].material().material_id().as_str(), "output-b");
        assert!((mass_value(outputs[0].quantity_bounds().maximum()) - 10.0).abs() < 1.0e-9);
        assert!((mass_value(outputs[1].quantity_bounds().maximum()) - 10.0).abs() < 1.0e-9);

        // Both marginal maxima cannot be allocated together: their sum is
        // greater than the single 10 kg source total. The API retains one
        // shared proof/mapping rather than materializing two independent pools.
        let marginal_maxima_sum = mass_value(outputs[0].quantity_bounds().maximum())
            + mass_value(outputs[1].quantity_bounds().maximum());
        assert!(marginal_maxima_sum > mass_value(shared.source_proof().source_total().maximum()));
        assert_eq!(outputs[0].shared_source_proof(), outputs[1].shared_source_proof());
        assert_eq!(shared.source_proof().transformations().len(), 2);
        assert_eq!(shared.source_proof().source_composition().constituents().len(), 2);
    }

    #[test]
    fn joint_output_vector_rejects_independently_maximized_sibling_outputs() {
        let catalog = catalog(vec![
            material_definition("source-a", "element-e"),
            material_definition("source-b", "element-e"),
            material_definition("output-a", "element-e"),
            material_definition("output-b", "element-e"),
        ]);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Complete,
            vec![
                BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("source-a").unwrap(),
                    1, BoundedMassFraction::new(0.0, 1.0).unwrap(),
                ).unwrap(),
                BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("source-b").unwrap(),
                    1, BoundedMassFraction::new(0.0, 1.0).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        let pool = aggregate_pool(composition, &catalog, 10.0);
        let transformations = vec![
            AggregateConstituentTransformation::new(
                reference("source-a"),
                vec![AggregateChemicalYield::new(
                    reference("output-a"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap()],
            ).unwrap(),
            AggregateConstituentTransformation::new(
                reference("source-b"),
                vec![AggregateChemicalYield::new(
                    reference("output-b"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Coproduct,
                ).unwrap()],
            ).unwrap(),
        ];
        let proof = verify_aggregate_feasible_set(&pool, &catalog, &transformations).unwrap();
        let shared = CorrelatedAggregateOutputSet::from_verified_proof(proof).unwrap();

        assert!(matches!(
            shared.classify_joint_output_allocation(&[10.0, 10.0]).unwrap(),
            JointOutputAllocationStatus::Infeasible,
        ));
        assert!(matches!(
            shared.classify_joint_output_allocation(&[6.0, 4.0]).unwrap(),
            JointOutputAllocationStatus::Feasible { source_total_kg }
                if (source_total_kg - 10.0).abs() < 1.0e-9,
        ));
    }

    #[test]
    fn joint_output_vector_respects_partial_composition_and_unknown_remainder() {
        let catalog = catalog(vec![
            material_definition("source-a", "element-e"),
            material_definition("source-b", "element-e"),
            material_definition("output-a", "element-e"),
            material_definition("output-b", "element-e"),
        ]);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Partial,
            vec![
                BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("source-a").unwrap(),
                    1, BoundedMassFraction::new(0.2, 0.5).unwrap(),
                ).unwrap(),
                BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("source-b").unwrap(),
                    1, BoundedMassFraction::new(0.1, 0.4).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        let pool = aggregate_pool(composition, &catalog, 10.0);
        let transformations = vec![
            AggregateConstituentTransformation::new(
                reference("source-a"),
                vec![AggregateChemicalYield::new(
                    reference("output-a"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap()],
            ).unwrap(),
            AggregateConstituentTransformation::new(
                reference("source-b"),
                vec![AggregateChemicalYield::new(
                    reference("output-b"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Coproduct,
                ).unwrap()],
            ).unwrap(),
        ];
        let proof = verify_aggregate_feasible_set(&pool, &catalog, &transformations).unwrap();
        let shared = CorrelatedAggregateOutputSet::from_verified_proof(proof).unwrap();

        assert!(matches!(
            shared.classify_joint_output_allocation(&[4.0, 3.0]).unwrap(),
            JointOutputAllocationStatus::Feasible { source_total_kg }
                if (source_total_kg - 10.0).abs() < 1.0e-9,
        ));
        assert_eq!(
            shared.classify_joint_output_allocation(&[6.0, 3.0]).unwrap(),
            JointOutputAllocationStatus::Infeasible,
        );
    }

    #[test]
    fn joint_output_vector_fails_closed_when_mapping_is_underdetermined() {
        let catalog = catalog(vec![
            material_definition("source-a", "element-e"),
            material_definition("source-b", "element-e"),
            material_definition("shared-output", "element-e"),
        ]);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Complete,
            vec![
                BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("source-a").unwrap(),
                    1, BoundedMassFraction::new(0.0, 1.0).unwrap(),
                ).unwrap(),
                BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("source-b").unwrap(),
                    1, BoundedMassFraction::new(0.0, 1.0).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        let pool = aggregate_pool(composition, &catalog, 10.0);
        let transformations = vec![
            AggregateConstituentTransformation::new(
                reference("source-a"),
                vec![AggregateChemicalYield::new(
                    reference("shared-output"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap()],
            ).unwrap(),
            AggregateConstituentTransformation::new(
                reference("source-b"),
                vec![AggregateChemicalYield::new(
                    reference("shared-output"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap()],
            ).unwrap(),
        ];
        let proof = verify_aggregate_feasible_set(&pool, &catalog, &transformations).unwrap();
        let shared = CorrelatedAggregateOutputSet::from_verified_proof(proof).unwrap();

        assert_eq!(
            shared.classify_joint_output_allocation(&[10.0]).unwrap(),
            JointOutputAllocationStatus::Underdetermined,
        );
    }

    #[test]
    fn correlated_output_ledger_stages_only_complete_joint_consumption() {
        let catalog = catalog(vec![
            material_definition("source-a", "element-e"),
            material_definition("source-b", "element-e"),
            material_definition("output-a", "element-e"),
            material_definition("output-b", "element-e"),
        ]);
        let composition = BoundedComposition::new(
            CompositionCharacterization::Complete,
            vec![
                BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("source-a").unwrap(),
                    1, BoundedMassFraction::new(0.2, 0.8).unwrap(),
                ).unwrap(),
                BoundedConstituentFraction::new(
                    MaterialDefinitionId::new("source-b").unwrap(),
                    1, BoundedMassFraction::new(0.2, 0.8).unwrap(),
                ).unwrap(),
            ],
        ).unwrap();
        let pool = aggregate_pool(composition, &catalog, 10.0);
        let transformations = vec![
            AggregateConstituentTransformation::new(
                reference("source-a"),
                vec![AggregateChemicalYield::new(
                    reference("output-a"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap()],
            ).unwrap(),
            AggregateConstituentTransformation::new(
                reference("source-b"),
                vec![AggregateChemicalYield::new(
                    reference("output-b"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Coproduct,
                ).unwrap()],
            ).unwrap(),
        ];
        let proof = verify_aggregate_feasible_set(&pool, &catalog, &transformations).unwrap();
        let shared = CorrelatedAggregateOutputSet::from_verified_proof(proof).unwrap();
        let ledger = CorrelatedAggregateOutputLedger::from_realized_outputs(
            shared, vec![4.0, 6.0],
        ).unwrap();

        // The exact realization was jointly checked against the source proof.
        // After realization, partial withdrawals are valid but cannot exceed
        // either sibling's selected quantity.
        let first = ledger.stage_joint_withdrawal(&[1.0, 0.0]).unwrap();
        assert_eq!(first.withdrawn_mass_kg(), &[1.0, 0.0]);
        assert_eq!(first.remaining_mass_kg(), vec![3.0, 6.0]);
        let second = first.stage_joint_withdrawal(&[2.0, 4.0]).unwrap();
        assert_eq!(second.remaining_mass_kg(), vec![1.0, 2.0]);
        assert_eq!(
            second.stage_joint_withdrawal(&[2.0, 0.0]).unwrap_err(),
            AggregateFeasibleSetError::InfeasibleJointComposition,
        );
        assert_eq!(first.withdrawn_mass_kg(), &[1.0, 0.0]);
    }


    #[test]
    fn molar_identity_transfer_is_snapshot_pinned_and_bound_to_exact_proposal_ports() {
        let catalog = catalog(vec![
            material_definition("source-a", "element-e"),
            material_definition("source-b", "element-e"),
            material_definition("product-a", "element-e"),
            material_definition("product-b", "element-e"),
            material_definition("proton", "hydrogen"),
        ]);
        let pool = aggregate_pool(complete_two_material_composition(), &catalog, 10.0);
        let rules = vec![
            AggregateConstituentTransformation::new(
                reference("source-a"),
                vec![AggregateChemicalYield::new(
                    reference("product-a"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap()],
            ).unwrap(),
            AggregateConstituentTransformation::new(
                reference("source-b"),
                vec![AggregateChemicalYield::new(
                    reference("product-b"), 1.0,
                    super::super::aggregate_chemistry::AggregateOutputDisposition::Product,
                ).unwrap()],
            ).unwrap(),
        ];
        let transfer = AggregateMolarIdentityTransferEvidence::new(
            "proton-in",
            "proton-out",
            reference("proton"),
            "organism:1/cytosol",
            "patch:0",
            TransformationAccountingLocation::OrganismCytosolicSolutes,
            TransformationAccountingLocation::EnvironmentalMaterial,
            AmountOfSubstanceMol::new(0.5).unwrap(),
            pool.evidence().source_reference(),
            "evidence:exact-proton-transfer",
        ).unwrap();
        let proof = verify_aggregate_feasible_set_with_molar_identity_transfers(
            &pool, &catalog, &rules, vec![transfer.clone()],
        ).unwrap();
        assert_eq!(proof.molar_identity_transfers(), &[transfer]);
        assert!(proof.method().contains("exact-molar-identity-transfers"));

        let proposal = proposal_from_proof(
            &proof,
            false,
            true,
            "owner:aggregate-source",
            TransformationAccountingLocation::OrganismAcquiredMaterial,
            "owner:aggregate-product",
            TransformationAccountingLocation::OrganismProductInventory,
        );
        let bound = proposal.bind_feasible_set_proof(proof.clone()).unwrap();
        assert_eq!(bound.proposal().inputs().len(), proof.input_bounds().len() + 1);
        assert_eq!(bound.proposal().outputs().len(), proof.output_bounds().len() + 1);

        let wrong_snapshot = AggregateMolarIdentityTransferEvidence::new(
            "proton-in",
            "proton-out",
            reference("proton"),
            "organism:1/cytosol",
            "patch:0",
            TransformationAccountingLocation::OrganismCytosolicSolutes,
            TransformationAccountingLocation::EnvironmentalMaterial,
            AmountOfSubstanceMol::new(0.5).unwrap(),
            "snapshot:wrong",
            "evidence:wrong-snapshot",
        ).unwrap();
        assert_eq!(
            verify_aggregate_feasible_set_with_molar_identity_transfers(
                &pool, &catalog, &rules, vec![wrong_snapshot],
            ),
            Err(AggregateFeasibleSetError::MolarIdentityTransferSnapshotMismatch),
        );
    }

}
