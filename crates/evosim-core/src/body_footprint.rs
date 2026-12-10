//! Geometry-to-environment projection for profile-scoped analytic bodies.
//!
//! This module defines the narrow spatial contract between an analytic capsule
//! and the finite pointy-top hex patch lattice. It does not mutate an organism,
//! infer biological occupancy from patch count, or commit movement. Callers
//! derive the expected footprint for each proposed pose and validate/commit it
//! through the existing spatial occupancy transaction.

use crate::{
    body_geometry::{BodyShape, OrganismBodyGeometry},
    environment::{
        OrganismHeading, PatchCoordinate, SpatialFootprint, WorldGeometry, WorldPosition,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyFootprintError {
    UnsupportedBodyShape,
    InvalidProjectionGeometry,
    EmptyCandidatePatchSet,
    EmptyMovementPosePath,
    NoIntersectedPatch,
}

impl std::fmt::Display for BodyFootprintError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedBodyShape => f.write_str("body shape has no environment projection implementation"),
            Self::InvalidProjectionGeometry => f.write_str("body or patch projection geometry is invalid"),
            Self::EmptyCandidatePatchSet => f.write_str("projection requires at least one candidate world patch"),
            Self::EmptyMovementPosePath => f.write_str("movement projection requires at least one body pose"),
            Self::NoIntersectedPatch => f.write_str("body projection does not intersect any supplied world patch"),
        }
    }
}

impl std::error::Error for BodyFootprintError {}

/// Derive the environmental patch footprint intersected by one capsule pose.
///
/// Coordinates are axial (q,r) on a pointy-top regular-hex lattice. Heading
/// zero is +x in the world frame and each heading step is 30 degrees. The
/// capsule is a 2-D projection of its analytic 3-D body: a line segment of
/// length (total_length - diameter), dilated by radius (diameter / 2).
///
/// A patch is included iff its closed hex polygon intersects that projected
/// capsule. Boundary contact therefore includes both neighboring patches.
/// The supplied coordinate slice is the finite set of patches in the world;
/// no off-world patch is fabricated.
pub fn project_capsule_footprint(
    body: &OrganismBodyGeometry,
    position: WorldPosition,
    heading: OrganismHeading,
    world: WorldGeometry,
    candidate_patches: &[PatchCoordinate],
) -> Result<SpatialFootprint, BodyFootprintError> {
    let BodyShape::Capsule { total_length_metres, diameter_metres } = body.shape();
    let pitch = world.center_distance().value();
    let radius = diameter_metres / 2.0;
    let segment_half = (total_length_metres - diameter_metres) / 2.0;
    if !pitch.is_finite() || pitch <= 0.0
        || !radius.is_finite() || radius <= 0.0
        || !segment_half.is_finite() || segment_half < 0.0
        || candidate_patches.is_empty()
    {
        return Err(if candidate_patches.is_empty() {
            BodyFootprintError::EmptyCandidatePatchSet
        } else {
            BodyFootprintError::InvalidProjectionGeometry
        });
    }

    let angle = heading.radians();
    let dx = segment_half * angle.cos();
    let dy = segment_half * angle.sin();
    let start = (position.x_metres() - dx, position.y_metres() - dy);
    let end = (position.x_metres() + dx, position.y_metres() + dy);
    let origin = world.origin();
    let mut intersected = Vec::new();

    for coordinate in candidate_patches {
        let (cx, cy) = axial_center(*coordinate, pitch, origin.x(), origin.y());
        if capsule_intersects_hex(start, end, radius, cx, cy, pitch) {
            intersected.push(*coordinate);
        }
    }

    if intersected.is_empty() {
        return Err(BodyFootprintError::NoIntersectedPatch);
    }
    SpatialFootprint::new(intersected)
        .map_err(|_| BodyFootprintError::InvalidProjectionGeometry)
}

/// Project every sampled pose in a proposed movement trace, preserving sample
/// order. The resulting footprints can be supplied to the existing
/// `MovementProposal`; its current-footprint-first and occupancy checks remain
/// authoritative. A caller must include the initial pose as the first sample.
pub fn project_capsule_movement_path(
    body: &OrganismBodyGeometry,
    poses: &[(WorldPosition, OrganismHeading)],
    world: WorldGeometry,
    candidate_patches: &[PatchCoordinate],
) -> Result<Vec<SpatialFootprint>, BodyFootprintError> {
    if poses.is_empty() {
        return Err(BodyFootprintError::EmptyMovementPosePath);
    }
    poses.iter()
        .map(|(position, heading)| {
            project_capsule_footprint(body, *position, *heading, world, candidate_patches)
        })
        .collect()
}

/// Require an explicitly stored footprint to agree with the projection for
/// this exact body pose. This is validation only; it never rewrites occupancy.
pub fn validate_capsule_footprint(
    body: &OrganismBodyGeometry,
    position: WorldPosition,
    heading: OrganismHeading,
    world: WorldGeometry,
    candidate_patches: &[PatchCoordinate],
    explicit: &SpatialFootprint,
) -> Result<(), BodyFootprintError> {
    let expected = project_capsule_footprint(
        body, position, heading, world, candidate_patches,
    )?;
    if &expected == explicit {
        Ok(())
    } else {
        Err(BodyFootprintError::InvalidProjectionGeometry)
    }
}

fn axial_center(coordinate: PatchCoordinate, pitch: f64, origin_x: f64, origin_y: f64) -> (f64, f64) {
    let q = f64::from(coordinate.q());
    let r = f64::from(coordinate.r());
    (
        origin_x + pitch * (q + 0.5 * r),
        origin_y + pitch * (3.0_f64.sqrt() * 0.5 * r),
    )
}

fn capsule_intersects_hex(
    start: (f64, f64),
    end: (f64, f64),
    radius: f64,
    center_x: f64,
    center_y: f64,
    pitch: f64,
) -> bool {
    // For a pointy-top hex, the circumradius is pitch / sqrt(3).
    let circumradius = pitch / 3.0_f64.sqrt();
    let vertices: Vec<(f64, f64)> = (0..6)
        .map(|index| {
            let angle = std::f64::consts::FRAC_PI_6
                + f64::from(index) * std::f64::consts::PI / 3.0;
            (
                center_x + circumradius * angle.cos(),
                center_y + circumradius * angle.sin(),
            )
        })
        .collect();

    if point_in_convex_polygon(start, &vertices) || point_in_convex_polygon(end, &vertices) {
        return true;
    }

    (0..6).any(|index| {
        let a = vertices[index];
        let b = vertices[(index + 1) % 6];
        segment_distance_squared(start, end, a, b) <= radius * radius
    })
}

fn point_in_convex_polygon(point: (f64, f64), vertices: &[(f64, f64)]) -> bool {
    let mut positive = false;
    let mut negative = false;
    for index in 0..vertices.len() {
        let a = vertices[index];
        let b = vertices[(index + 1) % vertices.len()];
        let cross = (b.0 - a.0) * (point.1 - a.1)
            - (b.1 - a.1) * (point.0 - a.0);
        positive |= cross > 1.0e-15;
        negative |= cross < -1.0e-15;
        if positive && negative {
            return false;
        }
    }
    true
}

fn segment_distance_squared(
    a0: (f64, f64),
    a1: (f64, f64),
    b0: (f64, f64),
    b1: (f64, f64),
) -> f64 {
    if segments_intersect(a0, a1, b0, b1) {
        return 0.0;
    }
    point_segment_distance_squared(a0, b0, b1)
        .min(point_segment_distance_squared(a1, b0, b1))
        .min(point_segment_distance_squared(b0, a0, a1))
        .min(point_segment_distance_squared(b1, a0, a1))
}

fn point_segment_distance_squared(point: (f64, f64), start: (f64, f64), end: (f64, f64)) -> f64 {
    let dx = end.0 - start.0;
    let dy = end.1 - start.1;
    let length_squared = dx * dx + dy * dy;
    if length_squared == 0.0 {
        return (point.0 - start.0).powi(2) + (point.1 - start.1).powi(2);
    }
    let t = (((point.0 - start.0) * dx + (point.1 - start.1) * dy) / length_squared)
        .clamp(0.0, 1.0);
    let nearest = (start.0 + t * dx, start.1 + t * dy);
    (point.0 - nearest.0).powi(2) + (point.1 - nearest.1).powi(2)
}

fn segments_intersect(
    a0: (f64, f64),
    a1: (f64, f64),
    b0: (f64, f64),
    b1: (f64, f64),
) -> bool {
    fn orientation(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
        (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
    }
    let o1 = orientation(a0, a1, b0);
    let o2 = orientation(a0, a1, b1);
    let o3 = orientation(b0, b1, a0);
    let o4 = orientation(b0, b1, a1);
    (o1 == 0.0 || o2 == 0.0 || (o1.is_sign_positive() != o2.is_sign_positive()))
        && (o3 == 0.0 || o4 == 0.0 || (o3.is_sign_positive() != o4.is_sign_positive()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        body_geometry::{GeometryStatus, SurfaceCoordinateRegion},
        environment::{WorldOrigin},
        identity::ProfileId,
    };

    fn body() -> OrganismBodyGeometry {
        OrganismBodyGeometry::new(
            ProfileId::new("profile:m1-founder").unwrap(),
            1,
            GeometryStatus::Approved,
            BodyShape::Capsule {
                total_length_metres: 2.0e-6,
                diameter_metres: 0.8e-6,
            },
            vec![SurfaceCoordinateRegion::new("outer", 0.0, 1.0, 0.0, 1.0).unwrap()],
        ).unwrap()
    }

    fn world() -> WorldGeometry {
        WorldGeometry::m1_reference(WorldOrigin::new(0.0, 0.0).unwrap()).unwrap()
    }

    #[test]
    fn centered_founder_projects_to_its_single_patch() {
        let patches = [PatchCoordinate::new(0, 0), PatchCoordinate::new(1, 0)];
        let footprint = project_capsule_footprint(
            &body(),
            WorldPosition::new(0.0, 0.0).unwrap(),
            OrganismHeading::H0,
            world(),
            &patches,
        ).unwrap();
        assert_eq!(footprint.patches(), &[PatchCoordinate::new(0, 0)]);
    }

    #[test]
    fn body_intersecting_a_shared_hex_edge_occupies_both_patches() {
        let pitch = world().center_distance().value();
        let patches = [PatchCoordinate::new(0, 0), PatchCoordinate::new(1, 0)];
        let footprint = project_capsule_footprint(
            &body(),
            WorldPosition::new(pitch / 2.0, 0.0).unwrap(),
            OrganismHeading::H0,
            world(),
            &patches,
        ).unwrap();
        assert_eq!(
            footprint.patches(),
            &[PatchCoordinate::new(0, 0), PatchCoordinate::new(1, 0)],
        );
    }

    #[test]
    fn heading_and_translation_are_recomputed_for_each_movement_pose() {
        let patches = [
            PatchCoordinate::new(0, 0),
            PatchCoordinate::new(1, 0),
            PatchCoordinate::new(0, 1),
        ];
        let initial = project_capsule_footprint(
            &body(),
            WorldPosition::new(0.0, 0.0).unwrap(),
            OrganismHeading::H0,
            world(),
            &patches,
        ).unwrap();
        let moved = project_capsule_footprint(
            &body(),
            WorldPosition::new(world().center_distance().value() / 2.0, world().center_distance().value() * 3.0_f64.sqrt() / 2.0).unwrap(),
            OrganismHeading::H90,
            world(),
            &patches,
        ).unwrap();
        assert_eq!(initial.patches(), &[PatchCoordinate::new(0, 0)]);
        assert_eq!(moved.patches(), &[PatchCoordinate::new(0, 1)]);
    }

    #[test]
    fn movement_trace_projects_each_pose_in_order_for_existing_occupancy_contract() {
        let pitch = world().center_distance().value();
        let candidates = [
            PatchCoordinate::new(0, 0),
            PatchCoordinate::new(1, 0),
            PatchCoordinate::new(0, 1),
        ];
        let poses = [
            (WorldPosition::new(0.0, 0.0).unwrap(), OrganismHeading::H0),
            (
                WorldPosition::new(pitch / 2.0, pitch * 3.0_f64.sqrt() / 2.0).unwrap(),
                OrganismHeading::H90,
            ),
        ];
        let path = project_capsule_movement_path(&body(), &poses, world(), &candidates).unwrap();
        assert_eq!(path.len(), 2);
        assert_eq!(path[0].patches(), &[PatchCoordinate::new(0, 0)]);
        assert_eq!(path[1].patches(), &[PatchCoordinate::new(0, 1)]);
    }

    #[test]
    fn explicit_footprint_must_match_body_projection() {
        let patches = [PatchCoordinate::new(0, 0), PatchCoordinate::new(1, 0)];
        let pose = WorldPosition::new(0.0, 0.0).unwrap();
        let expected = project_capsule_footprint(
            &body(), pose, OrganismHeading::H0, world(), &patches,
        ).unwrap();
        assert!(validate_capsule_footprint(
            &body(), pose, OrganismHeading::H0, world(), &patches, &expected,
        ).is_ok());
        let wrong = SpatialFootprint::new(vec![PatchCoordinate::new(1, 0)]).unwrap();
        assert!(validate_capsule_footprint(
            &body(), pose, OrganismHeading::H0, world(), &patches, &wrong,
        ).is_err());
    }

    #[test]
    fn projection_rejects_no_world_patch_intersection() {
        let error = project_capsule_footprint(
            &body(),
            WorldPosition::new(0.0, 0.0).unwrap(),
            OrganismHeading::H0,
            world(),
            &[PatchCoordinate::new(10, 10)],
        ).unwrap_err();
        assert_eq!(error, BodyFootprintError::NoIntersectedPatch);
    }

    #[test]
    fn projection_uses_profile_geometry_not_a_hard_coded_founder_size() {
        let other = OrganismBodyGeometry::new(
            ProfileId::new("profile:other").unwrap(),
            3,
            GeometryStatus::Approved,
            BodyShape::Capsule {
                total_length_metres: 120.0e-6,
                diameter_metres: 60.0e-6,
            },
            vec![SurfaceCoordinateRegion::new("surface", 0.0, 1.0, 0.0, 1.0).unwrap()],
        ).unwrap();
        let patches = [
            PatchCoordinate::new(0, 0),
            PatchCoordinate::new(1, 0),
            PatchCoordinate::new(-1, 0),
        ];
        let footprint = project_capsule_footprint(
            &other,
            WorldPosition::new(0.0, 0.0).unwrap(),
            OrganismHeading::H0,
            world(),
            &patches,
        ).unwrap();
        assert!(footprint.patches().len() > 1);
    }

    #[test]
    fn boundary_contact_is_inclusive_and_deterministic() {
        let pitch = world().center_distance().value();
        let patches = [PatchCoordinate::new(0, 0), PatchCoordinate::new(1, 0)];
        let first = project_capsule_footprint(
            &body(),
            WorldPosition::new(pitch / 2.0, 0.0).unwrap(),
            OrganismHeading::H30,
            world(),
            &patches,
        ).unwrap();
        let second = project_capsule_footprint(
            &body(),
            WorldPosition::new(pitch / 2.0, 0.0).unwrap(),
            OrganismHeading::H30,
            world(),
            &patches,
        ).unwrap();
        assert_eq!(first, second);
    }
}
