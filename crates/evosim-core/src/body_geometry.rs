//! Profile-scoped physical organism geometry.
//!
//! Geometry is deliberately distinct from the environmental patch footprint.
//! The footprint remains an explicit occupancy projection; no patch count or
//! heading is used to infer physical dimensions. Candidate dimensions remain
//! labelled as candidates and cannot silently become production calibration.

use crate::identity::ProfileId;

/// Approval state for a profile geometry record. Candidate geometry is useful
/// for renderer/layout work but is not an approved biological parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeometryStatus {
    Candidate,
    Approved,
}

/// Supported analytic body geometry. Dimensions are SI metres. Capsule length
/// is the total end-to-end length, including both hemispherical end caps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BodyShape {
    Capsule {
        total_length_metres: f64,
        diameter_metres: f64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyGeometryError {
    ZeroProfileVersion,
    NonFiniteDimension,
    NonPositiveDimension,
    CapsuleLengthShorterThanDiameter,
    EmptyRegionId,
    DuplicateRegionId,
    InvalidSurfaceCoordinateRange,
    EmptySurfaceRegionSet,
}

/// One normalized, profile-authored surface region. Axial and circumferential
/// coordinates are fractions in [0, 1]; they describe a bounded surface patch,
/// not a molecular mesh or a biological default partition.
#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceCoordinateRegion {
    id: String,
    axial_start: f64,
    axial_end: f64,
    circumferential_start: f64,
    circumferential_end: f64,
}

impl SurfaceCoordinateRegion {
    pub fn new(
        id: impl Into<String>,
        axial_start: f64,
        axial_end: f64,
        circumferential_start: f64,
        circumferential_end: f64,
    ) -> Result<Self, BodyGeometryError> {
        let id = id.into();
        if id.trim().is_empty() { return Err(BodyGeometryError::EmptyRegionId); }
        let values = [axial_start, axial_end, circumferential_start, circumferential_end];
        if values.iter().any(|value| !value.is_finite())
            || axial_start < 0.0 || axial_end > 1.0 || axial_start >= axial_end
            || circumferential_start < 0.0 || circumferential_end > 1.0
            || circumferential_start >= circumferential_end
        {
            return Err(BodyGeometryError::InvalidSurfaceCoordinateRange);
        }
        Ok(Self { id, axial_start, axial_end, circumferential_start, circumferential_end })
    }

    pub fn id(&self) -> &str { &self.id }
    pub const fn axial_range(&self) -> (f64, f64) { (self.axial_start, self.axial_end) }
    pub const fn circumferential_range(&self) -> (f64, f64) {
        (self.circumferential_start, self.circumferential_end)
    }
}

/// Immutable, exact-version geometry declaration owned by an organism
/// aggregate. The current shape is analytic; future shapes can be added
/// without changing the distinction between body geometry and patch occupancy.
#[derive(Debug, Clone, PartialEq)]
pub struct OrganismBodyGeometry {
    profile_id: ProfileId,
    profile_version: u32,
    status: GeometryStatus,
    shape: BodyShape,
    surface_regions: Vec<SurfaceCoordinateRegion>,
}

impl OrganismBodyGeometry {
    pub fn new(
        profile_id: ProfileId,
        profile_version: u32,
        status: GeometryStatus,
        shape: BodyShape,
        surface_regions: Vec<SurfaceCoordinateRegion>,
    ) -> Result<Self, BodyGeometryError> {
        if profile_version == 0 { return Err(BodyGeometryError::ZeroProfileVersion); }
        match shape {
            BodyShape::Capsule { total_length_metres, diameter_metres } => {
                if !total_length_metres.is_finite() || !diameter_metres.is_finite() {
                    return Err(BodyGeometryError::NonFiniteDimension);
                }
                if total_length_metres <= 0.0 || diameter_metres <= 0.0 {
                    return Err(BodyGeometryError::NonPositiveDimension);
                }
                if total_length_metres < diameter_metres {
                    return Err(BodyGeometryError::CapsuleLengthShorterThanDiameter);
                }
            }
        }
        for (index, region) in surface_regions.iter().enumerate() {
            if surface_regions[..index].iter().any(|prior| prior.id() == region.id()) {
                return Err(BodyGeometryError::DuplicateRegionId);
            }
        }
        Ok(Self { profile_id, profile_version, status, shape, surface_regions })
    }

    pub fn profile_id(&self) -> &ProfileId { &self.profile_id }
    pub const fn profile_version(&self) -> u32 { self.profile_version }
    pub const fn status(&self) -> GeometryStatus { self.status }
    pub const fn shape(&self) -> BodyShape { self.shape }
    pub fn surface_regions(&self) -> &[SurfaceCoordinateRegion] { &self.surface_regions }

    /// Analytic capsule volume, including the cylindrical body and hemispherical
    /// end caps. The returned value is cubic metres.
    pub fn volume_cubic_metres(&self) -> f64 {
        match self.shape {
            BodyShape::Capsule { total_length_metres, diameter_metres } => {
                let radius = diameter_metres / 2.0;
                let cylinder_length = total_length_metres - diameter_metres;
                std::f64::consts::PI * radius * radius * cylinder_length
                    + (4.0 / 3.0) * std::f64::consts::PI * radius.powi(3)
            }
        }
    }

    /// Analytic external capsule surface area, including cylindrical side and
    /// spherical end caps. The returned value is square metres.
    pub fn surface_area_square_metres(&self) -> f64 {
        match self.shape {
            BodyShape::Capsule { total_length_metres, diameter_metres } => {
                let radius = diameter_metres / 2.0;
                let cylinder_length = total_length_metres - diameter_metres;
                2.0 * std::f64::consts::PI * radius * cylinder_length
                    + 4.0 * std::f64::consts::PI * radius * radius
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capsule_geometry_derives_volume_and_surface_area() {
        let geometry = OrganismBodyGeometry::new(
            ProfileId::new("profile:test").unwrap(),
            1,
            GeometryStatus::Candidate,
            BodyShape::Capsule {
                total_length_metres: 2.0e-6,
                diameter_metres: 0.8e-6,
            },
            Vec::new(),
        ).unwrap();
        assert!((geometry.volume_cubic_metres() - 0.871268e-18).abs() < 1.0e-21);
        assert!((geometry.surface_area_square_metres() - 5.02655e-12).abs() < 1.0e-14);
        assert_eq!(geometry.status(), GeometryStatus::Candidate);
    }

    #[test]
    fn capsule_rejects_nonphysical_dimensions() {
        let result = OrganismBodyGeometry::new(
            ProfileId::new("profile:test").unwrap(),
            1,
            GeometryStatus::Candidate,
            BodyShape::Capsule {
                total_length_metres: 0.5e-6,
                diameter_metres: 0.8e-6,
            },
            Vec::new(),
        );
        assert_eq!(result.unwrap_err(), BodyGeometryError::CapsuleLengthShorterThanDiameter);
    }

    #[test]
    fn surface_regions_require_unique_ids_and_bounded_nonempty_ranges() {
        let first = SurfaceCoordinateRegion::new("north", 0.0, 0.5, 0.0, 1.0).unwrap();
        let duplicate = SurfaceCoordinateRegion::new("north", 0.5, 1.0, 0.0, 1.0).unwrap();
        let result = OrganismBodyGeometry::new(
            ProfileId::new("profile:test").unwrap(),
            1,
            GeometryStatus::Candidate,
            BodyShape::Capsule { total_length_metres: 2.0e-6, diameter_metres: 0.8e-6 },
            vec![first, duplicate],
        );
        assert_eq!(result.unwrap_err(), BodyGeometryError::DuplicateRegionId);
        assert_eq!(
            SurfaceCoordinateRegion::new("bad", 0.0, 1.1, 0.0, 1.0).unwrap_err(),
            BodyGeometryError::InvalidSurfaceCoordinateRange,
        );
    }
}
