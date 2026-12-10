//! User-approved synthetic L-aspartate field for the first M1 reference world.
//!
//! The 2 nM background is grounded in Lake Zurich evidence; the 15 nM value,
//! hotspot fraction and cluster geometry are explicit synthetic scenario choices.
//! This module defines patch assignments and unit conversion only. It does not
//! instantiate a World, choose material catalog identities, or authorize uptake.

use std::collections::HashSet;

use crate::{
    d4_source::{molar_amount_from_nanomolar_concentration, D4AqueousSourceError},
    environment::PatchCoordinate,
    quantity::{AmountOfSubstanceMol, VolumeCubicMetre},
};

pub const M1_REFERENCE_WORLD_RADIUS: u32 = 15;
pub const M1_REFERENCE_WORLD_PATCH_COUNT: usize = 721;
pub const M1_ASPARTATE_BACKGROUND_NANOMOLAR: f64 = 2.0;
pub const M1_ASPARTATE_HOTSPOT_NANOMOLAR: f64 = 15.0;
pub const M1_ASPARTATE_HOTSPOT_PATCH_COUNT: usize = 58;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum M1AspartateHotspotCluster {
    H1,
    H2,
    H3,
}

impl M1AspartateHotspotCluster {
    pub const fn center(self) -> PatchCoordinate {
        match self {
            Self::H1 => PatchCoordinate::new(-7, 0),
            Self::H2 => PatchCoordinate::new(7, 0),
            Self::H3 => PatchCoordinate::new(0, 7),
        }
    }

    pub const fn patch_count(self) -> usize {
        match self {
            Self::H1 => 20,
            Self::H2 | Self::H3 => 19,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum M1AspartateFieldRegion {
    Background,
    Hotspot(M1AspartateHotspotCluster),
}

/// One exact concentration assignment to one horizontal axial coordinate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct M1AspartatePatchAssignment {
    coordinate: PatchCoordinate,
    concentration_nanomolar: f64,
    region: M1AspartateFieldRegion,
}

impl M1AspartatePatchAssignment {
    pub const fn coordinate(self) -> PatchCoordinate { self.coordinate }
    pub const fn concentration_nanomolar(self) -> f64 { self.concentration_nanomolar }
    pub const fn region(self) -> M1AspartateFieldRegion { self.region }

    /// Convert this patch's concentration to finite molar stock using the
    /// caller-supplied aqueous volume. No volume is inferred or defaulted.
    pub fn molar_inventory(
        self,
        aqueous_volume: VolumeCubicMetre,
    ) -> Result<AmountOfSubstanceMol, D4AqueousSourceError> {
        molar_amount_from_nanomolar_concentration(self.concentration_nanomolar, aqueous_volume)
    }
}

fn radius_contains(coordinate: PatchCoordinate) -> bool {
    coordinate.distance(PatchCoordinate::new(0, 0)) <= u64::from(M1_REFERENCE_WORLD_RADIUS)
}

fn all_reference_coordinates() -> Vec<PatchCoordinate> {
    let radius = M1_REFERENCE_WORLD_RADIUS as i32;
    let mut coordinates = Vec::with_capacity(M1_REFERENCE_WORLD_PATCH_COUNT);
    for q in -radius..=radius {
        for r in -radius..=radius {
            let coordinate = PatchCoordinate::new(q, r);
            if radius_contains(coordinate) {
                coordinates.push(coordinate);
            }
        }
    }
    coordinates.sort_unstable();
    coordinates
}

/// Build the deterministic, approved synthetic field over all 721 coordinates.
///
/// Each cluster takes the nearest still-unassigned coordinates to its center;
/// ties are resolved by ascending axial q, then r. The result is independent of
/// hash iteration order and is sorted by coordinate for stable serialization.
pub fn m1_reference_aspartate_initial_field() -> Vec<M1AspartatePatchAssignment> {
    let coordinates = all_reference_coordinates();
    let mut assigned = Vec::with_capacity(M1_ASPARTATE_HOTSPOT_PATCH_COUNT);
    let mut assigned_set = HashSet::with_capacity(M1_ASPARTATE_HOTSPOT_PATCH_COUNT);

    for cluster in [
        M1AspartateHotspotCluster::H1,
        M1AspartateHotspotCluster::H2,
        M1AspartateHotspotCluster::H3,
    ] {
        let center = cluster.center();
        let mut candidates: Vec<_> = coordinates.iter().copied()
            .filter(|coordinate| !assigned_set.contains(coordinate))
            .collect();
        candidates.sort_by_key(|coordinate| (center.distance(*coordinate), coordinate.q(), coordinate.r()));
        for coordinate in candidates.into_iter().take(cluster.patch_count()) {
            assigned_set.insert(coordinate);
            assigned.push((coordinate, cluster));
        }
    }

    let mut field: Vec<_> = coordinates.into_iter().map(|coordinate| {
        let hotspot = assigned.iter().find(|(candidate, _)| *candidate == coordinate);
        match hotspot {
            Some((_, cluster)) => M1AspartatePatchAssignment {
                coordinate,
                concentration_nanomolar: M1_ASPARTATE_HOTSPOT_NANOMOLAR,
                region: M1AspartateFieldRegion::Hotspot(*cluster),
            },
            None => M1AspartatePatchAssignment {
                coordinate,
                concentration_nanomolar: M1_ASPARTATE_BACKGROUND_NANOMOLAR,
                region: M1AspartateFieldRegion::Background,
            },
        }
    }).collect();
    field.sort_by_key(|assignment| assignment.coordinate());
    field
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantity::VolumeCubicMetre;

    #[test]
    fn approved_field_covers_exact_radius_fifteen_disk_once() {
        let field = m1_reference_aspartate_initial_field();
        assert_eq!(field.len(), M1_REFERENCE_WORLD_PATCH_COUNT);
        let coordinates: HashSet<_> = field.iter().map(|entry| entry.coordinate()).collect();
        assert_eq!(coordinates.len(), M1_REFERENCE_WORLD_PATCH_COUNT);
        assert!(field.iter().all(|entry| radius_contains(entry.coordinate())));
    }

    #[test]
    fn approved_field_has_58_hotspots_and_663_uniform_background_patches() {
        let field = m1_reference_aspartate_initial_field();
        let hotspots: Vec<_> = field.iter().filter(|entry| matches!(entry.region(), M1AspartateFieldRegion::Hotspot(_))).collect();
        let background: Vec<_> = field.iter().filter(|entry| entry.region() == M1AspartateFieldRegion::Background).collect();
        assert_eq!(hotspots.len(), 58);
        assert_eq!(background.len(), 663);
        assert!(hotspots.iter().all(|entry| entry.concentration_nanomolar() == 15.0));
        assert!(background.iter().all(|entry| entry.concentration_nanomolar() == 2.0));
    }

    #[test]
    fn synthetic_hotspot_clusters_have_approved_sizes_and_centers() {
        let field = m1_reference_aspartate_initial_field();
        for cluster in [M1AspartateHotspotCluster::H1, M1AspartateHotspotCluster::H2, M1AspartateHotspotCluster::H3] {
            let entries: Vec<_> = field.iter().filter(|entry| entry.region() == M1AspartateFieldRegion::Hotspot(cluster)).collect();
            assert_eq!(entries.len(), cluster.patch_count());
            assert!(entries.iter().any(|entry| entry.coordinate() == cluster.center()));
        }
    }

    #[test]
    fn molar_inventory_uses_explicit_aqueous_volume() {
        let assignment = M1AspartatePatchAssignment {
            coordinate: PatchCoordinate::new(0, 0),
            concentration_nanomolar: M1_ASPARTATE_BACKGROUND_NANOMOLAR,
            region: M1AspartateFieldRegion::Background,
        };
        let volume = VolumeCubicMetre::new(8.660254037844386e-13).unwrap();
        let amount = assignment.molar_inventory(volume).unwrap();
        assert!((amount.value() - 1.7320508075688772e-18).abs() < 1e-30);
    }

    #[test]
    fn field_is_deterministic_and_coordinate_sorted() {
        let first = m1_reference_aspartate_initial_field();
        let second = m1_reference_aspartate_initial_field();
        assert_eq!(first, second);
        assert!(first.windows(2).all(|pair| pair[0].coordinate() < pair[1].coordinate()));
    }
}
