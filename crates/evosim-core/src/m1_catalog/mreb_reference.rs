//! Evidence-bearing, profile-scoped E. coli K-12 MreB reference inputs.
//!
//! This is a biological reference estimate, not a finite founder inventory.
//! In particular, the total cellular pool is not interchangeable with the
//! amount incorporated into the load-bearing cortical scaffold.

/// Growth context attached to an MreB abundance reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MrebGrowthCondition {
    SlowGrowth,
}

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
    /// The approved slow-growth E. coli reference: approximately 17,000
    /// total cellular molecules per cell (Kruse et al., 2003).
    pub fn ecoli_k12_slow_growth() -> Self {
        let molecules_per_cell = 17_000_u64;
        let molecular_mass_da = 36_958_u32;
        // 1 Da = 1.66053906892e-24 g; 1 fg = 1e-15 g.
        let estimated_total_mass_fg =
            molecules_per_cell as f64 * molecular_mass_da as f64
                * 1.660_539_068_92e-24 / 1.0e-15;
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
///
/// The unresolved variant is intentional: no numeric value is inferred from
/// another species, an in-vitro assay, membrane localization, or morphology.
#[derive(Debug, Clone, PartialEq)]
pub enum MrebScaffoldIncorporation {
    Unresolved {
        reason: &'static str,
        evidence_review: &'static [&'static str],
    },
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
        estimate: f64,
        lower_bound: f64,
        upper_bound: f64,
        evidence_reference: &'static str,
        physical_context: &'static str,
    ) -> Option<Self> {
        if !estimate.is_finite() || !lower_bound.is_finite() || !upper_bound.is_finite()
            || lower_bound < 0.0 || upper_bound > 1.0
            || lower_bound > estimate || estimate > upper_bound
            || evidence_reference.trim().is_empty() || physical_context.trim().is_empty()
        {
            return None;
        }
        Some(Self::EstimatedFraction {
            estimate, lower_bound, upper_bound, evidence_reference, physical_context,
        })
    }

    pub const fn resolved_fraction(&self) -> Option<f64> {
        match self {
            Self::Unresolved { .. } => None,
            Self::EstimatedFraction { estimate, .. } => Some(*estimate),
        }
    }
}

/// Complete MreB evidence input for the current founder profile.
///
/// This does not seed inventory or assign a mechanical strength. Consumers
/// requiring scaffold mass/resistance must reject the unresolved state.
#[derive(Debug, Clone, PartialEq)]
pub struct EcoliK12MrebProfileReference {
    total_pool: MrebTotalPoolReference,
    scaffold_incorporation: MrebScaffoldIncorporation,
}

impl EcoliK12MrebProfileReference {
    pub fn slow_growth_founder_reference() -> Self {
        Self {
            total_pool: MrebTotalPoolReference::ecoli_k12_slow_growth(),
            scaffold_incorporation: MrebScaffoldIncorporation::unresolved_for_ecoli_k12_slow_growth(),
        }
    }

    pub const fn total_pool(&self) -> &MrebTotalPoolReference { &self.total_pool }
    pub const fn scaffold_incorporation(&self) -> &MrebScaffoldIncorporation { &self.scaffold_incorporation }
    pub const fn scaffold_fraction(&self) -> Option<f64> {
        self.scaffold_incorporation.resolved_fraction()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approved_slow_growth_reference_keeps_total_pool_separate_from_scaffold() {
        let profile = EcoliK12MrebProfileReference::slow_growth_founder_reference();
        assert_eq!(profile.total_pool().growth_condition(), MrebGrowthCondition::SlowGrowth);
        assert_eq!(profile.total_pool().molecules_per_cell(), 17_000);
        assert_eq!(profile.total_pool().molecular_mass_da(), 36_958);
        assert!((profile.total_pool().estimated_total_mass_fg() - 1.043).abs() < 0.002);
        assert_eq!(profile.scaffold_fraction(), None);
        assert!(matches!(
            profile.scaffold_incorporation(),
            MrebScaffoldIncorporation::Unresolved { .. }
        ));
    }

    #[test]
    fn estimated_scaffold_fraction_requires_a_bounded_valid_value_and_provenance() {
        assert!(MrebScaffoldIncorporation::estimated_fraction(
            0.4, 0.3, 0.5, "paper:condition-matched", "live E. coli K-12 slow growth",
        ).is_some());
        assert!(MrebScaffoldIncorporation::estimated_fraction(
            0.5, 0.6, 0.7, "paper", "context",
        ).is_none());
        assert!(MrebScaffoldIncorporation::estimated_fraction(
            0.5, 0.4, 1.2, "paper", "context",
        ).is_none());
        assert!(MrebScaffoldIncorporation::estimated_fraction(
            0.5, 0.4, 0.6, "", "context",
        ).is_none());
    }
}
