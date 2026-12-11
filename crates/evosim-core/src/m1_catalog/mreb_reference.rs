//! Evidence-bearing, profile-scoped E. coli K-12 MreB reference inputs.
//!
//! This is a biological reference estimate, not a finite founder inventory.
//! Total cellular abundance, scaffold incorporation and filament geometry are
//! separate inputs. Missing scaffold inputs must never be converted into
//! fabricated mechanical resistance.

/// Growth context attached to an MreB abundance reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MrebGrowthCondition { SlowGrowth }

/// Evidence-backed total cellular MreB abundance for one profile condition.
#[derive(Debug, Clone, PartialEq)]
pub struct MrebTotalPoolReference {
    growth_condition: MrebGrowthCondition,
    molecules_per_cell: u64,
    molecular_mass_da: u32,
    estimated_total_mass_fg: f64,
    source: &'static str,
    context: &'static str,
}

impl MrebTotalPoolReference {
    /// Approved slow-growth E. coli reference: approximately 17,000 total
    /// cellular molecules per cell (Kruse et al., 2003).
    pub fn ecoli_k12_slow_growth() -> Self {
        let molecules_per_cell = 17_000_u64;
        let molecular_mass_da = 36_958_u32;
        let estimated_total_mass_fg = molecules_per_cell as f64
            * molecular_mass_da as f64 * 1.660_539_068_92e-24 / 1.0e-15;
        Self {
            growth_condition: MrebGrowthCondition::SlowGrowth,
            molecules_per_cell,
            molecular_mass_da,
            estimated_total_mass_fg,
            source: "https://pmc.ncbi.nlm.nih.gov/articles/PMC204487/",
            context: "Approximate quantitative-immunoblot estimate for slowly growing E. coli cells; reference estimate, not exact inventory.",
        }
    }
    pub const fn growth_condition(&self) -> MrebGrowthCondition { self.growth_condition }
    pub const fn molecules_per_cell(&self) -> u64 { self.molecules_per_cell }
    pub const fn molecular_mass_da(&self) -> u32 { self.molecular_mass_da }
    pub const fn estimated_total_mass_fg(&self) -> f64 { self.estimated_total_mass_fg }
    pub const fn source(&self) -> &'static str { self.source }
    pub const fn context(&self) -> &'static str { self.context }
}

/// Status of the share of total MreB assigned to the mechanical scaffold.
#[derive(Debug, Clone, PartialEq)]
pub enum MrebScaffoldIncorporation {
    Unresolved { reason: &'static str, evidence_review: &'static [&'static str] },
    EstimatedFraction {
        estimate: f64,
        lower_bound: f64,
        upper_bound: f64,
        evidence_reference: &'static str,
        physical_context: &'static str,
    },
}

impl MrebScaffoldIncorporation {
    pub fn unresolved_for_ecoli_k12_slow_growth() -> Self {
        Self::Unresolved {
            reason: "No defensible condition-matched E. coli K-12 slow-growth fraction is established; scaffold amount and resistance must remain unresolved.",
            evidence_review: &[
                "https://pmc.ncbi.nlm.nih.gov/articles/PMC3561565/",
                "https://pmc.ncbi.nlm.nih.gov/articles/PMC4270829/",
                "https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0027035",
            ],
        }
    }
    pub fn estimated_fraction(
        estimate: f64, lower_bound: f64, upper_bound: f64,
        evidence_reference: &'static str, physical_context: &'static str,
    ) -> Option<Self> {
        if !estimate.is_finite() || !lower_bound.is_finite() || !upper_bound.is_finite()
            || lower_bound < 0.0 || upper_bound > 1.0
            || lower_bound > estimate || estimate > upper_bound
            || evidence_reference.trim().is_empty() || physical_context.trim().is_empty()
        { return None; }
        Some(Self::EstimatedFraction { estimate, lower_bound, upper_bound, evidence_reference, physical_context })
    }
    pub const fn resolved_fraction(&self) -> Option<f64> {
        match self { Self::Unresolved { .. } => None, Self::EstimatedFraction { estimate, .. } => Some(*estimate) }
    }
}

/// Evidence status for metric filament organization. This is distinct from
/// the already-approved coarse architecture family.
#[derive(Debug, Clone, PartialEq)]
pub enum MrebFilamentOrganization {
    Unresolved {
        reason: &'static str,
        evidence_review: &'static [&'static str],
    },
    EstimatedGeometry {
        typical_length_nm: f64,
        minimum_length_nm: f64,
        maximum_length_nm: f64,
        orientation_relative_to_long_axis_degrees: f64,
        evidence_reference: &'static str,
        physical_context: &'static str,
        limitations: &'static str,
    },
}

impl MrebFilamentOrganization {
    pub fn unresolved_for_ecoli_k12_slow_growth() -> Self {
        Self::Unresolved {
            reason: "Condition-matched filament count, length distribution, orientation distribution, cross-section and spatial coverage are not established for the selected slow-growth founder.",
            evidence_review: &[
                "https://pmc.ncbi.nlm.nih.gov/articles/PMC7075873/",
                "https://pmc.ncbi.nlm.nih.gov/articles/PMC5018124/",
                "https://pmc.ncbi.nlm.nih.gov/articles/PMC3727927/",
                "https://pmc.ncbi.nlm.nih.gov/articles/PMC204487/",
            ],
        }
    }

    /// Accept a future measured/derived geometry only with a valid bounded
    /// length interval, valid orientation and explicit source/context/limits.
    pub fn estimated_geometry(
        typical_length_nm: f64,
        minimum_length_nm: f64,
        maximum_length_nm: f64,
        orientation_relative_to_long_axis_degrees: f64,
        evidence_reference: &'static str,
        physical_context: &'static str,
        limitations: &'static str,
    ) -> Option<Self> {
        if !typical_length_nm.is_finite() || !minimum_length_nm.is_finite()
            || !maximum_length_nm.is_finite() || !orientation_relative_to_long_axis_degrees.is_finite()
            || minimum_length_nm <= 0.0 || minimum_length_nm > typical_length_nm
            || typical_length_nm > maximum_length_nm
            || !(0.0..=180.0).contains(&orientation_relative_to_long_axis_degrees)
            || evidence_reference.trim().is_empty() || physical_context.trim().is_empty()
            || limitations.trim().is_empty()
        { return None; }
        Some(Self::EstimatedGeometry {
            typical_length_nm, minimum_length_nm, maximum_length_nm,
            orientation_relative_to_long_axis_degrees, evidence_reference,
            physical_context, limitations,
        })
    }

    pub const fn is_resolved(&self) -> bool {
        matches!(self, Self::EstimatedGeometry { .. })
    }
}

/// Complete MreB evidence input for the current founder profile. This is not
/// a finite T0 inventory seed and does not itself assign mechanical strength.
#[derive(Debug, Clone, PartialEq)]
pub struct EcoliK12MrebProfileReference {
    total_pool: MrebTotalPoolReference,
    scaffold_incorporation: MrebScaffoldIncorporation,
    filament_organization: MrebFilamentOrganization,
}

impl EcoliK12MrebProfileReference {
    pub fn slow_growth_founder_reference() -> Self {
        Self {
            total_pool: MrebTotalPoolReference::ecoli_k12_slow_growth(),
            scaffold_incorporation: MrebScaffoldIncorporation::unresolved_for_ecoli_k12_slow_growth(),
            filament_organization: MrebFilamentOrganization::unresolved_for_ecoli_k12_slow_growth(),
        }
    }
    pub const fn total_pool(&self) -> &MrebTotalPoolReference { &self.total_pool }
    pub const fn scaffold_incorporation(&self) -> &MrebScaffoldIncorporation { &self.scaffold_incorporation }
    pub const fn filament_organization(&self) -> &MrebFilamentOrganization { &self.filament_organization }
    pub const fn scaffold_fraction(&self) -> Option<f64> { self.scaffold_incorporation.resolved_fraction() }

    /// A scaffold mechanical model is eligible for derivation only when both
    /// the incorporated fraction and metric organization are evidenced.
    pub const fn mechanical_geometry_is_resolved(&self) -> bool {
        self.scaffold_fraction().is_some() && self.filament_organization.is_resolved()
    }
}

/// Binds an MreB reference to one exact organism profile ID/version.
/// Callers must supply the version selected by the run; this type never
/// falls back to a latest profile version.
#[derive(Debug, Clone, PartialEq)]
pub struct MrebProfileBinding {
    profile_id: crate::identity::ProfileId,
    profile_version: u32,
    reference: EcoliK12MrebProfileReference,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MrebProfileBindingError {
    ZeroProfileVersion,
    ProfileIdentityMismatch,
    ProfileVersionMismatch,
}

impl MrebProfileBinding {
    pub fn new(
        profile_id: crate::identity::ProfileId,
        profile_version: u32,
        reference: EcoliK12MrebProfileReference,
    ) -> Result<Self, MrebProfileBindingError> {
        if profile_version == 0 {
            return Err(MrebProfileBindingError::ZeroProfileVersion);
        }
        Ok(Self { profile_id, profile_version, reference })
    }

    pub fn profile_id(&self) -> &crate::identity::ProfileId { &self.profile_id }
    pub const fn profile_version(&self) -> u32 { self.profile_version }
    pub const fn reference(&self) -> &EcoliK12MrebProfileReference { &self.reference }

    /// Resolve only for the exact profile ID/version pinned by the caller.
    pub fn resolve_exact(
        &self,
        profile_id: &crate::identity::ProfileId,
        profile_version: u32,
    ) -> Result<&EcoliK12MrebProfileReference, MrebProfileBindingError> {
        if &self.profile_id != profile_id {
            return Err(MrebProfileBindingError::ProfileIdentityMismatch);
        }
        if self.profile_version != profile_version {
            return Err(MrebProfileBindingError::ProfileVersionMismatch);
        }
        Ok(&self.reference)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mreb_binding_resolves_only_exact_profile_identity_and_version() {
        use crate::identity::ProfileId;
        let id = ProfileId::new("profile:m1-founder").unwrap();
        let other = ProfileId::new("profile:other").unwrap();
        let binding = MrebProfileBinding::new(
            id.clone(), 3, EcoliK12MrebProfileReference::slow_growth_founder_reference(),
        ).unwrap();
        assert!(binding.resolve_exact(&id, 3).is_ok());
        assert_eq!(binding.resolve_exact(&other, 3), Err(MrebProfileBindingError::ProfileIdentityMismatch));
        assert_eq!(binding.resolve_exact(&id, 2), Err(MrebProfileBindingError::ProfileVersionMismatch));
        assert!(MrebProfileBinding::new(
            id, 0, EcoliK12MrebProfileReference::slow_growth_founder_reference(),
        ).is_err());
    }

    #[test]
    fn approved_slow_growth_reference_keeps_total_pool_separate_from_scaffold() {
        let profile = EcoliK12MrebProfileReference::slow_growth_founder_reference();
        assert_eq!(profile.total_pool().growth_condition(), MrebGrowthCondition::SlowGrowth);
        assert_eq!(profile.total_pool().molecules_per_cell(), 17_000);
        assert_eq!(profile.total_pool().molecular_mass_da(), 36_958);
        assert!((profile.total_pool().estimated_total_mass_fg() - 1.043).abs() < 0.002);
        assert_eq!(profile.scaffold_fraction(), None);
        assert!(matches!(profile.scaffold_incorporation(), MrebScaffoldIncorporation::Unresolved { .. }));
        assert!(matches!(profile.filament_organization(), MrebFilamentOrganization::Unresolved { .. }));
        assert!(!profile.mechanical_geometry_is_resolved());
    }

    #[test]
    fn estimated_scaffold_fraction_requires_a_bounded_valid_value_and_provenance() {
        assert!(MrebScaffoldIncorporation::estimated_fraction(0.4, 0.3, 0.5, "paper", "live E. coli K-12 slow growth").is_some());
        assert!(MrebScaffoldIncorporation::estimated_fraction(0.5, 0.6, 0.7, "paper", "context").is_none());
        assert!(MrebScaffoldIncorporation::estimated_fraction(0.5, 0.4, 1.2, "paper", "context").is_none());
        assert!(MrebScaffoldIncorporation::estimated_fraction(0.5, 0.4, 0.6, "", "context").is_none());
    }

    #[test]
    fn filament_geometry_requires_bounded_lengths_and_provenance() {
        let geometry = MrebFilamentOrganization::estimated_geometry(
            250.0, 200.0, 300.0, 90.0, "paper", "condition-matched live E. coli K-12",
            "Measured distribution does not directly establish load-bearing cross-section.",
        );
        assert!(geometry.is_some());
        assert!(MrebFilamentOrganization::estimated_geometry(
            250.0, 300.0, 200.0, 90.0, "paper", "context", "limits",
        ).is_none());
        assert!(MrebFilamentOrganization::estimated_geometry(
            250.0, 200.0, 300.0, 181.0, "paper", "context", "limits",
        ).is_none());
    }

    #[test]
    fn scaffold_mechanical_readiness_requires_both_fraction_and_geometry() {
        let mut profile = EcoliK12MrebProfileReference::slow_growth_founder_reference();
        profile.scaffold_incorporation = MrebScaffoldIncorporation::estimated_fraction(
            0.4, 0.3, 0.5, "condition-matched study", "slow-growth E. coli K-12",
        ).unwrap();
        assert!(!profile.mechanical_geometry_is_resolved());
        profile.filament_organization = MrebFilamentOrganization::estimated_geometry(
            250.0, 200.0, 300.0, 90.0, "condition-matched study",
            "slow-growth E. coli K-12", "No cross-section or strength implied.",
        ).unwrap();
        assert!(profile.mechanical_geometry_is_resolved());
    }
}
