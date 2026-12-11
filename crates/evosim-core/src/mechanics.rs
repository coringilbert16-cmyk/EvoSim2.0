//! Minimal deterministic transverse-bending response calculation.
//!
//! Converts a structure-specific share of an applied bending moment into
//! local outer-fibre stress using profile-pinned section modulus. This is not
//! a general-purpose physics engine and does not mutate organism state.

use crate::quantity::{BendingMomentNewtonMetre, BendingSectionModulusCubicMetre, StressPascal};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BendingStressError {
    InvalidLoadShare,
    NonPositiveSectionModulus,
    NonFiniteResult,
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

#[cfg(test)]
mod tests {
    use super::*;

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
