//! Minimal deterministic transverse-bending response calculation.
//!
//! Converts a structure-specific share of an applied bending moment into
//! local outer-fibre stress using profile-pinned section modulus. This is not
//! a general-purpose physics engine and does not mutate organism state.

use crate::{identity::EventId, material::{MechanicalFailureMode, MechanicalFailureStrengthProperty}, quantity::{BendingMomentNewtonMetre, BendingSectionModulusCubicMetre, StressPascal}};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BendingStressError {
    InvalidLoadShare,
    NonPositiveSectionModulus,
    NonFiniteResult,
}

/// Which side of the bent body region is under the selected axial stress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BendingStressSide { Tensile, Compressive }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransverseBendingEventError {
    EmptyRegionId,
}

/// One discrete, deterministic mechanical disturbance request.
/// Magnitude and affected region are explicit inputs; no ambient abrasion,
/// random collision or continuous environmental damage is implied.
#[derive(Debug, Clone, PartialEq)]
pub struct TransverseBendingEvent {
    id: EventId,
    tick: u64,
    region_id: String,
    applied_moment: BendingMomentNewtonMetre,
    stress_side: BendingStressSide,
}

impl TransverseBendingEvent {
    pub fn new(
        id: EventId,
        tick: u64,
        region_id: impl Into<String>,
        applied_moment: BendingMomentNewtonMetre,
        stress_side: BendingStressSide,
    ) -> Result<Self, TransverseBendingEventError> {
        let region_id = region_id.into();
        if region_id.trim().is_empty() { return Err(TransverseBendingEventError::EmptyRegionId); }
        Ok(Self { id, tick, region_id, applied_moment, stress_side })
    }
    pub fn id(&self) -> &EventId { &self.id }
    pub const fn tick(&self) -> u64 { self.tick }
    pub fn region_id(&self) -> &str { &self.region_id }
    pub const fn applied_moment(&self) -> BendingMomentNewtonMetre { self.applied_moment }
    pub const fn stress_side(&self) -> BendingStressSide { self.stress_side }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrientedStructureBendingResponse {
    response: StructureBendingResponse,
    stress_side: BendingStressSide,
}
impl OrientedStructureBendingResponse {
    pub const fn response(&self) -> StructureBendingResponse { self.response }
    pub const fn stress_side(&self) -> BendingStressSide { self.stress_side }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureAssessmentError { FailureModeMismatch }

/// Comparison of a derived local stress with the exact profile-selected
/// material failure strength. Excess stress is retained in stress units and
/// is not itself converted into a material quantity or damage debit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MechanicalFailureAssessment {
    failure_mode: MechanicalFailureMode,
    applied_stress: StressPascal,
    failure_strength: StressPascal,
    excess_stress: StressPascal,
    exceeded: bool,
}
impl MechanicalFailureAssessment {
    pub const fn failure_mode(&self) -> MechanicalFailureMode { self.failure_mode }
    pub const fn applied_stress(&self) -> StressPascal { self.applied_stress }
    pub const fn failure_strength(&self) -> StressPascal { self.failure_strength }
    pub const fn excess_stress(&self) -> StressPascal { self.excess_stress }
    pub const fn exceeded(&self) -> bool { self.exceeded }
}

/// Compare stress only with a strength property for the matching failure mode.
/// Tensile and compressive values are not interchangeable.
pub fn assess_mechanical_failure(
    response: OrientedStructureBendingResponse,
    property: &MechanicalFailureStrengthProperty,
) -> Result<MechanicalFailureAssessment, FailureAssessmentError> {
    let mode = match response.stress_side() {
        BendingStressSide::Tensile => MechanicalFailureMode::Tensile,
        BendingStressSide::Compressive => MechanicalFailureMode::Compressive,
    };
    if property.failure_mode() != mode {
        return Err(FailureAssessmentError::FailureModeMismatch);
    }
    let applied_stress = response.response().outer_fibre_stress();
    let strength = property.strength();
    let exceeded = applied_stress.value() > strength.value();
    let excess_stress = StressPascal::new(if exceeded { applied_stress.value() - strength.value() } else { 0.0 })
        .expect("nonnegative finite stress difference");
    Ok(MechanicalFailureAssessment {
        failure_mode: mode, applied_stress, failure_strength: strength, excess_stress, exceeded,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructureBendingResponse {
    applied_moment: BendingMomentNewtonMetre,
    load_share: f64,
    local_moment: BendingMomentNewtonMetre,
    section_modulus: BendingSectionModulusCubicMetre,
    outer_fibre_stress: StressPascal,
}

impl StructureBendingResponse {
    pub const fn applied_moment(&self) -> BendingMomentNewtonMetre { self.applied_moment }
    pub const fn load_share(&self) -> f64 { self.load_share }
    pub const fn local_moment(&self) -> BendingMomentNewtonMetre { self.local_moment }
    pub const fn section_modulus(&self) -> BendingSectionModulusCubicMetre { self.section_modulus }
    pub const fn outer_fibre_stress(&self) -> StressPascal { self.outer_fibre_stress }
}

/// Stress = |M_local| / Z. Load share is explicit input; equal sharing is
/// never presumed. Tension/compression orientation is assigned by the event
/// contract, not by this magnitude-only calculation.
pub fn derive_structure_bending_response(
    applied_moment: BendingMomentNewtonMetre,
    load_share: f64,
    section_modulus: BendingSectionModulusCubicMetre,
) -> Result<StructureBendingResponse, BendingStressError> {
    if !load_share.is_finite() || !(0.0..=1.0).contains(&load_share) {
        return Err(BendingStressError::InvalidLoadShare);
    }
    if section_modulus.value() <= 0.0 {
        return Err(BendingStressError::NonPositiveSectionModulus);
    }
    let local_moment_value = applied_moment.value() * load_share;
    let stress_value = local_moment_value / section_modulus.value();
    if !local_moment_value.is_finite() || !stress_value.is_finite() {
        return Err(BendingStressError::NonFiniteResult);
    }
    Ok(StructureBendingResponse {
        applied_moment,
        load_share,
        local_moment: BendingMomentNewtonMetre::new(local_moment_value)
            .map_err(|_| BendingStressError::NonFiniteResult)?,
        section_modulus,
        outer_fibre_stress: StressPascal::new(stress_value)
            .map_err(|_| BendingStressError::NonFiniteResult)?,
    })
}

/// Derive the response for one exact structure/region load-share under an
/// explicit discrete event. Event orientation is carried through unchanged.
pub fn derive_event_structure_response(
    event: &TransverseBendingEvent,
    load_share: f64,
    section_modulus: BendingSectionModulusCubicMetre,
) -> Result<OrientedStructureBendingResponse, BendingStressError> {
    let response = derive_structure_bending_response(event.applied_moment(), load_share, section_modulus)?;
    Ok(OrientedStructureBendingResponse { response, stress_side: event.stress_side() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failure_assessment_uses_matching_mode_and_reports_excess_stress_only() {
        let event = TransverseBendingEvent::new(
            crate::identity::EventId::new("event:bend:failure-test").unwrap(),
            4, "pg-region", BendingMomentNewtonMetre::new(4.0e-15).unwrap(),
            BendingStressSide::Tensile,
        ).unwrap();
        let response = derive_event_structure_response(
            &event, 1.0, BendingSectionModulusCubicMetre::new(2.0e-21).unwrap(),
        ).unwrap();
        let property = MechanicalFailureStrengthProperty::new(
            crate::identity::MaterialDefinitionId::new("material:pg").unwrap(), 1,
            MechanicalFailureMode::Tensile, StressPascal::new(1.0e6).unwrap(),
            crate::material::FailureStrengthEvidenceClass::Inferred,
            vec!["source:test".to_owned()], "test analogue", "test transfer",
            vec!["test assumption".to_owned()],
            crate::material::FailureStrengthUncertainty::NotEstablished { rationale: "fixture".to_owned() },
        ).unwrap();
        let assessment = assess_mechanical_failure(response, &property).unwrap();
        assert!(assessment.exceeded());
        assert!((assessment.excess_stress().value() - 1.0e6).abs() < 1.0e-6);

        let compressive = MechanicalFailureStrengthProperty::new(
            crate::identity::MaterialDefinitionId::new("material:pg").unwrap(), 1,
            MechanicalFailureMode::Compressive, StressPascal::new(1.0e6).unwrap(),
            crate::material::FailureStrengthEvidenceClass::Direct,
            vec!["source:test".to_owned()], "test analogue", "direct",
            vec!["test assumption".to_owned()],
            crate::material::FailureStrengthUncertainty::NotEstablished { rationale: "fixture".to_owned() },
        ).unwrap();
        assert_eq!(assess_mechanical_failure(response, &compressive), Err(FailureAssessmentError::FailureModeMismatch));
    }

    #[test]
    fn discrete_event_pins_tick_region_moment_and_stress_side() {
        let event = TransverseBendingEvent::new(
            crate::identity::EventId::new("event:bend:1").unwrap(),
            12, "wall-midpoint", BendingMomentNewtonMetre::new(2.0e-15).unwrap(),
            BendingStressSide::Tensile,
        ).unwrap();
        assert_eq!(event.tick(), 12);
        assert_eq!(event.region_id(), "wall-midpoint");
        assert_eq!(event.stress_side(), BendingStressSide::Tensile);
        let response = derive_event_structure_response(
            &event, 0.6, BendingSectionModulusCubicMetre::new(2.0e-21).unwrap(),
        ).unwrap();
        assert_eq!(response.stress_side(), BendingStressSide::Tensile);
        assert!((response.response().outer_fibre_stress().value() - 6.0e5).abs() < 1.0e-6);
        assert_eq!(
            TransverseBendingEvent::new(
                crate::identity::EventId::new("event:bad").unwrap(), 0, " ",
                BendingMomentNewtonMetre::new(1.0).unwrap(), BendingStressSide::Compressive,
            ).unwrap_err(),
            TransverseBendingEventError::EmptyRegionId,
        );
    }

    #[test]
    fn derives_distinct_structure_stress_from_explicit_load_share_and_geometry() {
        let moment = BendingMomentNewtonMetre::new(4.0e-15).unwrap();
        let pg = derive_structure_bending_response(moment, 0.7, BendingSectionModulusCubicMetre::new(2.0e-21).unwrap()).unwrap();
        let scaffold = derive_structure_bending_response(moment, 0.3, BendingSectionModulusCubicMetre::new(1.0e-21).unwrap()).unwrap();
        assert!((pg.local_moment().value() - 2.8e-15).abs() < 1.0e-28);
        assert!((pg.outer_fibre_stress().value() - 1.4e6).abs() < 1.0e-6);
        assert!((scaffold.outer_fibre_stress().value() - 1.2e6).abs() < 1.0e-6);
        assert_ne!(pg.outer_fibre_stress(), scaffold.outer_fibre_stress());
    }

    #[test]
    fn rejects_invalid_load_share_and_zero_section_modulus() {
        let moment = BendingMomentNewtonMetre::new(1.0).unwrap();
        let section = BendingSectionModulusCubicMetre::new(1.0).unwrap();
        assert_eq!(derive_structure_bending_response(moment, 1.1, section), Err(BendingStressError::InvalidLoadShare));
        assert_eq!(derive_structure_bending_response(moment, 1.0, BendingSectionModulusCubicMetre::new(0.0).unwrap()), Err(BendingStressError::NonPositiveSectionModulus));
    }
}
