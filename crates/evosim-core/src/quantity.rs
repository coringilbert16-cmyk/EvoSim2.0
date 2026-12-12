//! Canonical, validated quantities used at domain boundaries.
//!
//! Values are stored in SI units. Material inventory quantities retain an
//! explicit basis; energy remains a distinct physical quantity and is not an
//! ATP reserve or environmental spendable currency.
//! Scientific traceability: EVO-MAT-001, EVO-ENV-001, EVO-ENER-001 and EVO-WORLD-001. See
//! `docs/DECISION-STATUS-REGISTER.md`.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantityError {
    NonFinite,
    Negative,
    NonPositive,
    Overflow,
    IncompatibleBasis,
    InvalidFraction,
    InvertedInterval,
    AvailabilityExceedsCapacity,
}

impl fmt::Display for QuantityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFinite => f.write_str("quantity must be finite"),
            Self::Negative => f.write_str("quantity must not be negative"),
            Self::NonPositive => f.write_str("density must be greater than zero"),
            Self::Overflow => f.write_str("quantity arithmetic overflowed"),
            Self::IncompatibleBasis => f.write_str("material quantity bases are incompatible"),
            Self::InvalidFraction => f.write_str("quantity allocation fraction must be finite and within [0, 1]"),
            Self::InvertedInterval => f.write_str("quantity interval minimum must not exceed its maximum"),
            Self::AvailabilityExceedsCapacity => f.write_str("minimum available quantity exceeds maximum capacity"),
        }
    }
}

impl std::error::Error for QuantityError {}

/// Canonical unit contract for values stored in configuration parameters.
pub trait UnitTagged {
    const UNIT_SYMBOL: &'static str;
}

impl UnitTagged for () {
    const UNIT_SYMBOL: &'static str = "1";
}

fn validate_nonnegative(value: f64) -> Result<f64, QuantityError> {
    if !value.is_finite() {
        return Err(QuantityError::NonFinite);
    }
    if value < 0.0 {
        return Err(QuantityError::Negative);
    }
    Ok(value)
}

macro_rules! define_si_quantity {
    ($name:ident, $unit:literal) => {
        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
        pub struct $name(f64);

        impl UnitTagged for $name {
            const UNIT_SYMBOL: &'static str = $unit;
        }

        impl $name {
            pub fn new(value: f64) -> Result<Self, QuantityError> {
                validate_nonnegative(value).map(Self)
            }

            pub const fn value(self) -> f64 {
                self.0
            }

            pub fn checked_add(self, other: Self) -> Result<Self, QuantityError> {
                let sum = self.0 + other.0;
                if !sum.is_finite() {
                    return Err(QuantityError::Overflow);
                }
                Self::new(sum)
            }

            pub fn checked_sub(self, other: Self) -> Result<Self, QuantityError> {
                if other.0 > self.0 {
                    return Err(QuantityError::Negative);
                }
                Self::new(self.0 - other.0)
            }

            pub const fn unit() -> &'static str {
                $unit
            }
        }
    };
}

define_si_quantity!(AmountOfSubstanceMol, "mol");
define_si_quantity!(ConcentrationMolPerCubicMetre, "mol/m^3");
define_si_quantity!(MassKg, "kg");
define_si_quantity!(TimeSeconds, "s");
/// Specific molar transport rate per unit dry cell mass.
define_si_quantity!(MolarRatePerKilogramSecond, "mol/(s*kg)");
define_si_quantity!(EnergyJoule, "J");
define_si_quantity!(AreaSquareMetre, "m^2");
define_si_quantity!(VolumeCubicMetre, "m^3");
define_si_quantity!(LengthMetre, "m");
define_si_quantity!(TemperatureKelvin, "K");
define_si_quantity!(PressurePascal, "Pa");
// Mechanical stress/failure strength. Kept distinct from pressure despite sharing SI units.
define_si_quantity!(StressPascal, "Pa");
// Geometric section modulus used to derive bending stress from bending moment.
define_si_quantity!(BendingSectionModulusCubicMetre, "m^3");
define_si_quantity!(BendingMomentNewtonMetre, "N*m");

/// Mass density is a material/phase property, not mass concentration. The
/// density basis and reference conditions belong to the versioned material
/// property record; this primitive alone does not authorize mass-to-volume
/// conversion.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct MassDensityKgPerCubicMetre(f64);

impl UnitTagged for MassDensityKgPerCubicMetre {
    const UNIT_SYMBOL: &'static str = "kg/m^3";
}

impl MassDensityKgPerCubicMetre {
    pub fn new(value: f64) -> Result<Self, QuantityError> {
        if !value.is_finite() {
            return Err(QuantityError::NonFinite);
        }
        if value <= 0.0 {
            return Err(QuantityError::NonPositive);
        }
        Ok(Self(value))
    }

    pub const fn value(self) -> f64 {
        self.0
    }

    pub const fn unit() -> &'static str {
        "kg/m^3"
    }
}

impl TemperatureKelvin {
    /// Converts Celsius input to canonical kelvin storage.
    pub fn from_celsius(value: f64) -> Result<Self, QuantityError> {
        if !value.is_finite() {
            return Err(QuantityError::NonFinite);
        }
        Self::new(value + 273.15)
    }

    /// Converts canonical kelvin storage for display only.
    pub const fn as_celsius(self) -> f64 {
        self.value() - 273.15
    }
}

/// Logarithmic pH is dimensionless but remains a distinct semantic quantity.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct PhValue(f64);

impl UnitTagged for PhValue {
    const UNIT_SYMBOL: &'static str = "1";
}

impl PhValue {
    pub fn new(value: f64) -> Result<Self, QuantityError> {
        if !value.is_finite() {
            return Err(QuantityError::NonFinite);
        }
        Ok(Self(value))
    }

    pub const fn value(self) -> f64 {
        self.0
    }
}

/// Input/output conversion helpers for the canonical mol/m³ concentration.
/// Values are stored internally only as mol/m³; mol/L is a scaled boundary unit.
impl ConcentrationMolPerCubicMetre {
    pub fn from_mol_per_litre(value: f64) -> Result<Self, QuantityError> {
        validate_nonnegative(value)?;
        let canonical_value = value * 1_000.0;
        if !canonical_value.is_finite() {
            return Err(QuantityError::Overflow);
        }
        Self::new(canonical_value)
    }

    pub const fn as_mol_per_litre(self) -> f64 {
        self.value() / 1_000.0
    }
}

/// Closed nonnegative volume bounds for a physical phase. Unlike
/// `VolumeInterval`, a phase may legitimately have zero volume.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NonNegativeVolumeInterval {
    minimum: VolumeCubicMetre,
    maximum: VolumeCubicMetre,
}

impl NonNegativeVolumeInterval {
    pub fn new(minimum: VolumeCubicMetre, maximum: VolumeCubicMetre) -> Result<Self, QuantityError> {
        if minimum.value() > maximum.value() {
            return Err(QuantityError::InvertedInterval);
        }
        Ok(Self { minimum, maximum })
    }
    pub const fn minimum(self) -> VolumeCubicMetre { self.minimum }
    pub const fn maximum(self) -> VolumeCubicMetre { self.maximum }
    pub fn checked_add(self, other: Self) -> Result<Self, QuantityError> {
        Self::new(self.minimum.checked_add(other.minimum)?, self.maximum.checked_add(other.maximum)?)
    }
}

/// Closed interval for a strictly positive represented compartment volume.
/// Zero is not a valid lower bound because concentration would be undefined.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeInterval {
    minimum: VolumeCubicMetre,
    maximum: VolumeCubicMetre,
}

impl VolumeInterval {
    pub fn new(
        minimum: VolumeCubicMetre,
        maximum: VolumeCubicMetre,
    ) -> Result<Self, QuantityError> {
        if minimum.value() <= 0.0 || maximum.value() <= 0.0 {
            return Err(QuantityError::NonPositive);
        }
        if minimum.value() > maximum.value() {
            return Err(QuantityError::InvertedInterval);
        }
        Ok(Self { minimum, maximum })
    }

    pub const fn minimum(self) -> VolumeCubicMetre { self.minimum }
    pub const fn maximum(self) -> VolumeCubicMetre { self.maximum }
}

/// Closed interval for molar concentration. Bounds use the canonical mol/m^3
/// basis and are not interchangeable with mass concentration or activity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConcentrationInterval {
    minimum: ConcentrationMolPerCubicMetre,
    maximum: ConcentrationMolPerCubicMetre,
}

impl ConcentrationInterval {
    pub fn new(
        minimum: ConcentrationMolPerCubicMetre,
        maximum: ConcentrationMolPerCubicMetre,
    ) -> Result<Self, QuantityError> {
        if minimum.value() > maximum.value() {
            return Err(QuantityError::InvertedInterval);
        }
        Ok(Self { minimum, maximum })
    }

    pub const fn minimum(self) -> ConcentrationMolPerCubicMetre { self.minimum }
    pub const fn maximum(self) -> ConcentrationMolPerCubicMetre { self.maximum }

    /// Derive an enclosing concentration interval from amount and volume
    /// intervals. The lower concentration uses minimum amount / maximum
    /// volume; the upper uses maximum amount / minimum volume. Volume must be
    /// strictly positive throughout the interval. No free fraction or
    /// chemical activity is inferred from total amount.
    pub fn from_amount_and_volume_bounds(
        amount: MaterialQuantityInterval,
        minimum_volume: VolumeCubicMetre,
        maximum_volume: VolumeCubicMetre,
    ) -> Result<Self, QuantityError> {
        let (MaterialQuantity::Amount(minimum_amount), MaterialQuantity::Amount(maximum_amount)) =
            (amount.minimum(), amount.maximum()) else {
                return Err(QuantityError::IncompatibleBasis);
            };
        if minimum_volume.value() <= 0.0 || maximum_volume.value() <= 0.0 {
            return Err(QuantityError::NonPositive);
        }
        if minimum_volume.value() > maximum_volume.value() {
            return Err(QuantityError::InvertedInterval);
        }
        let minimum = minimum_amount.value() / maximum_volume.value();
        let maximum = maximum_amount.value() / minimum_volume.value();
        Self::new(
            ConcentrationMolPerCubicMetre::new(minimum)?,
            ConcentrationMolPerCubicMetre::new(maximum)?,
        )
    }
}

/// Positive dimensionless chemical activity relative to an explicitly
/// selected standard state. It is not a concentration and is never derived
/// from concentration without a profile-owned activity model.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct ChemicalActivity(f64);

impl ChemicalActivity {
    pub fn new(value: f64) -> Result<Self, QuantityError> {
        if !value.is_finite() { return Err(QuantityError::NonFinite); }
        if value <= 0.0 { return Err(QuantityError::NonPositive); }
        Ok(Self(value))
    }

    pub const fn value(self) -> f64 { self.0 }
}

/// Closed positive interval for a dimensionless chemical activity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChemicalActivityInterval {
    minimum: ChemicalActivity,
    maximum: ChemicalActivity,
}

impl ChemicalActivityInterval {
    pub fn new(minimum: ChemicalActivity, maximum: ChemicalActivity) -> Result<Self, QuantityError> {
        if minimum.value() > maximum.value() { return Err(QuantityError::InvertedInterval); }
        Ok(Self { minimum, maximum })
    }

    pub const fn minimum(self) -> ChemicalActivity { self.minimum }
    pub const fn maximum(self) -> ChemicalActivity { self.maximum }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityGradientDirection {
    DefinitelyInward,
    DefinitelyOutward,
    NoGradient,
    Indeterminate,
}

/// Interval-valued external/internal activity gradient. Direction is only
/// asserted when the two intervals are strictly ordered; overlapping bounds
/// remain indeterminate rather than being collapsed to their midpoints.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChemicalActivityGradientInterval {
    external: ChemicalActivityInterval,
    internal: ChemicalActivityInterval,
}

impl ChemicalActivityGradientInterval {
    pub const fn new(
        external: ChemicalActivityInterval,
        internal: ChemicalActivityInterval,
    ) -> Self { Self { external, internal } }

    pub const fn external(self) -> ChemicalActivityInterval { self.external }
    pub const fn internal(self) -> ChemicalActivityInterval { self.internal }

    pub fn direction(self) -> ActivityGradientDirection {
        if self.external.minimum().value() > self.internal.maximum().value() {
            ActivityGradientDirection::DefinitelyInward
        } else if self.external.maximum().value() < self.internal.minimum().value() {
            ActivityGradientDirection::DefinitelyOutward
        } else if self.external.minimum().value() == self.external.maximum().value()
            && self.internal.minimum().value() == self.internal.maximum().value()
            && self.external.minimum().value() == self.internal.minimum().value()
        {
            ActivityGradientDirection::NoGradient
        } else {
            ActivityGradientDirection::Indeterminate
        }
    }
}

/// Explicit basis for a material inventory quantity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MaterialQuantity {
    Amount(AmountOfSubstanceMol),
    Mass(MassKg),
    Count(u64),
}

impl MaterialQuantity {
    pub const fn is_zero(self) -> bool {
        match self {
            Self::Amount(value) => value.value() == 0.0,
            Self::Mass(value) => value.value() == 0.0,
            Self::Count(value) => value == 0,
        }
    }

    pub const fn is_positive(self) -> bool { !self.is_zero() }

    pub const fn basis(self) -> MaterialQuantityBasis {
        match self {
            Self::Amount(_) => MaterialQuantityBasis::AmountOfSubstance,
            Self::Mass(_) => MaterialQuantityBasis::Mass,
            Self::Count(_) => MaterialQuantityBasis::Count,
        }
    }

    pub fn checked_add(self, other: Self) -> Result<Self, QuantityError> {
        match (self, other) {
            (Self::Amount(a), Self::Amount(b)) => Ok(Self::Amount(a.checked_add(b)?)),
            (Self::Mass(a), Self::Mass(b)) => Ok(Self::Mass(a.checked_add(b)?)),
            (Self::Count(a), Self::Count(b)) => a
                .checked_add(b)
                .map(Self::Count)
                .ok_or(QuantityError::Overflow),
            _ => Err(QuantityError::IncompatibleBasis),
        }
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, QuantityError> {
        match (self, other) {
            (Self::Amount(a), Self::Amount(b)) => Ok(Self::Amount(a.checked_sub(b)?)),
            (Self::Mass(a), Self::Mass(b)) => Ok(Self::Mass(a.checked_sub(b)?)),
            (Self::Count(a), Self::Count(b)) => a
                .checked_sub(b)
                .map(Self::Count)
                .ok_or(QuantityError::Negative),
            _ => Err(QuantityError::IncompatibleBasis),
        }
    }


    /// Scale a material quantity by any finite nonnegative dimensionless
    /// coefficient. Discrete counts must remain exactly integral.
    pub fn checked_scale_nonnegative(self, coefficient: f64) -> Result<Self, QuantityError> {
        if !coefficient.is_finite() || coefficient < 0.0 {
            return Err(QuantityError::InvalidFraction);
        }
        match self {
            Self::Amount(value) => {
                let scaled = value.value() * coefficient;
                if !scaled.is_finite() { return Err(QuantityError::Overflow); }
                Ok(Self::Amount(AmountOfSubstanceMol::new(scaled)?))
            }
            Self::Mass(value) => {
                let scaled = value.value() * coefficient;
                if !scaled.is_finite() { return Err(QuantityError::Overflow); }
                Ok(Self::Mass(MassKg::new(scaled)?))
            }
            Self::Count(value) => {
                let scaled = (value as f64) * coefficient;
                if !scaled.is_finite() || scaled > u64::MAX as f64 { return Err(QuantityError::Overflow); }
                if scaled.fract() != 0.0 { return Err(QuantityError::InvalidFraction); }
                Ok(Self::Count(scaled as u64))
            }
        }
    }

    /// Allocate a dimensionless fraction of a quantity without changing its
    /// physical basis. Count allocations must be exactly integral; this method
    /// never rounds discrete entities into existence or silently loses them.
    pub fn checked_scale_fraction(self, fraction: f64) -> Result<Self, QuantityError> {
        if !fraction.is_finite() || !(0.0..=1.0).contains(&fraction) {
            return Err(QuantityError::InvalidFraction);
        }
        match self {
            Self::Amount(value) => {
                let scaled = value.value() * fraction;
                if !scaled.is_finite() { return Err(QuantityError::Overflow); }
                Ok(Self::Amount(AmountOfSubstanceMol::new(scaled)?))
            }
            Self::Mass(value) => {
                let scaled = value.value() * fraction;
                if !scaled.is_finite() { return Err(QuantityError::Overflow); }
                Ok(Self::Mass(MassKg::new(scaled)?))
            }
            Self::Count(value) => {
                let scaled = (value as f64) * fraction;
                if !scaled.is_finite() || scaled > u64::MAX as f64 {
                    return Err(QuantityError::Overflow);
                }
                if scaled.fract() != 0.0 {
                    return Err(QuantityError::InvalidFraction);
                }
                Ok(Self::Count(scaled as u64))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaterialQuantityBasis {
    AmountOfSubstance,
    Mass,
    Count,
}

/** Closed uncertainty bounds for an absolute material quantity. Both bounds
 * retain the same canonical basis; cross-basis comparisons are rejected. */
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialQuantityInterval {
    minimum: MaterialQuantity,
    maximum: MaterialQuantity,
}

/// Relationship between an interval-valued available quantity and an
/// interval-valued storage/supply capacity. Bounds are treated as enclosing
/// possibilities; no correlation is inferred between the two intervals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvailabilityCapacityStatus {
    GuaranteedWithinCapacity,
    PotentiallyWithinCapacity,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialAvailabilityCapacity {
    available: MaterialQuantityInterval,
    capacity: MaterialQuantityInterval,
    status: AvailabilityCapacityStatus,
}

impl MaterialAvailabilityCapacity {
    pub fn new(
        available: MaterialQuantityInterval,
        capacity: MaterialQuantityInterval,
    ) -> Result<Self, QuantityError> {
        if available.minimum().basis() != capacity.minimum().basis() {
            return Err(QuantityError::IncompatibleBasis);
        }
        if !material_quantity_leq(available.minimum(), capacity.maximum())? {
            return Err(QuantityError::AvailabilityExceedsCapacity);
        }
        let status = if material_quantity_leq(available.maximum(), capacity.minimum())? {
            AvailabilityCapacityStatus::GuaranteedWithinCapacity
        } else {
            AvailabilityCapacityStatus::PotentiallyWithinCapacity
        };
        Ok(Self { available, capacity, status })
    }

    pub const fn available(self) -> MaterialQuantityInterval { self.available }
    pub const fn capacity(self) -> MaterialQuantityInterval { self.capacity }
    pub const fn status(self) -> AvailabilityCapacityStatus { self.status }
}

fn material_quantity_leq(left: MaterialQuantity, right: MaterialQuantity) -> Result<bool, QuantityError> {
    match (left, right) {
        (MaterialQuantity::Amount(a), MaterialQuantity::Amount(b)) => Ok(a.value() <= b.value()),
        (MaterialQuantity::Mass(a), MaterialQuantity::Mass(b)) => Ok(a.value() <= b.value()),
        (MaterialQuantity::Count(a), MaterialQuantity::Count(b)) => Ok(a <= b),
        _ => Err(QuantityError::IncompatibleBasis),
    }
}

impl MaterialQuantityInterval {
    pub fn new(
        minimum: MaterialQuantity,
        maximum: MaterialQuantity,
    ) -> Result<Self, QuantityError> {
        if minimum.basis() != maximum.basis() {
            return Err(QuantityError::IncompatibleBasis);
        }
        maximum.checked_sub(minimum).map_err(|error| match error {
            QuantityError::Negative => QuantityError::InvertedInterval,
            other => other,
        })?;
        Ok(Self { minimum, maximum })
    }

    pub const fn minimum(self) -> MaterialQuantity { self.minimum }
    pub const fn maximum(self) -> MaterialQuantity { self.maximum }

    /// Propagate a nonnegative dimensionless allocation interval through an
    /// absolute quantity interval. Since all supported quantities are
    /// nonnegative, the extrema are monotonic and require no sign branching.
    /// This does not assert that the allocation fractions across constituents
    /// sum to one; that is a separate composition-level constraint.
    pub fn checked_scale_fraction_interval(
        self,
        minimum_fraction: f64,
        maximum_fraction: f64,
    ) -> Result<Self, QuantityError> {
        if !minimum_fraction.is_finite()
            || !maximum_fraction.is_finite()
            || minimum_fraction < 0.0
            || maximum_fraction > 1.0
            || minimum_fraction > maximum_fraction
        {
            return Err(QuantityError::InvalidFraction);
        }
        let minimum = self.minimum.checked_scale_fraction(minimum_fraction)?;
        let maximum = self.maximum.checked_scale_fraction(maximum_fraction)?;
        Self::new(minimum, maximum)
    }

    /// Conservative interval addition for independent or correlated
    /// nonnegative quantities when no covariance information is available.
    /// The result is the enclosing sum interval, not a probability statement.
    pub fn checked_add(self, other: Self) -> Result<Self, QuantityError> {
        Self::new(
            self.minimum.checked_add(other.minimum)?,
            self.maximum.checked_add(other.maximum)?,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_negative_and_non_finite_si_values() {
        assert_eq!(MassKg::new(-1.0), Err(QuantityError::Negative));
        assert_eq!(MassKg::new(f64::NAN), Err(QuantityError::NonFinite));
        assert_eq!(MassKg::new(f64::INFINITY), Err(QuantityError::NonFinite));
    }

    #[test]
    fn every_si_quantity_wrapper_rejects_negative_and_non_finite_values() {
        assert_eq!(
            AmountOfSubstanceMol::new(-1.0),
            Err(QuantityError::Negative)
        );
        assert_eq!(
            ConcentrationMolPerCubicMetre::new(f64::INFINITY),
            Err(QuantityError::NonFinite)
        );
        assert_eq!(MassKg::new(-1.0), Err(QuantityError::Negative));
        assert_eq!(AreaSquareMetre::new(-1.0), Err(QuantityError::Negative));
        assert_eq!(
            AreaSquareMetre::new(f64::INFINITY),
            Err(QuantityError::NonFinite)
        );
        assert_eq!(EnergyJoule::new(f64::NAN), Err(QuantityError::NonFinite));
        assert_eq!(
            VolumeCubicMetre::new(f64::NEG_INFINITY),
            Err(QuantityError::NonFinite)
        );
        assert_eq!(LengthMetre::new(-1.0), Err(QuantityError::Negative));
        assert_eq!(
            TemperatureKelvin::new(f64::NAN),
            Err(QuantityError::NonFinite)
        );
        assert_eq!(PressurePascal::new(-1.0), Err(QuantityError::Negative));
    }

    #[test]
    fn material_density_is_positive_finite_and_distinctly_typed() {
        let density = MassDensityKgPerCubicMetre::new(998.2).unwrap();
        assert_eq!(density.value(), 998.2);
        assert_eq!(MassDensityKgPerCubicMetre::unit(), "kg/m^3");
        assert_eq!(
            MassDensityKgPerCubicMetre::new(0.0),
            Err(QuantityError::NonPositive)
        );
        assert_eq!(
            MassDensityKgPerCubicMetre::new(-1.0),
            Err(QuantityError::NonPositive)
        );
        assert_eq!(
            MassDensityKgPerCubicMetre::new(f64::NAN),
            Err(QuantityError::NonFinite)
        );
        assert_eq!(
            MassDensityKgPerCubicMetre::new(f64::INFINITY),
            Err(QuantityError::NonFinite)
        );
    }

    #[test]
    fn area_uses_canonical_square_metre_unit() {
        let area = AreaSquareMetre::new(2.5).unwrap();
        assert_eq!(area.value(), 2.5);
        assert_eq!(AreaSquareMetre::unit(), "m^2");
    }

    #[test]
    fn temperature_boundary_conversion_round_trips_without_changing_storage_unit() {
        let freezing = TemperatureKelvin::from_celsius(0.0).unwrap();
        assert!((freezing.value() - 273.15).abs() < f64::EPSILON * 273.15);
        assert!(freezing.as_celsius().abs() < f64::EPSILON * 273.15);
    }

    #[test]
    fn ph_is_finite_but_not_artificially_clamped_to_a_conventional_range() {
        assert_eq!(PhValue::new(-1.0).unwrap().value(), -1.0);
        assert_eq!(PhValue::new(15.0).unwrap().value(), 15.0);
        assert_eq!(PhValue::new(f64::INFINITY), Err(QuantityError::NonFinite));
    }

    #[test]
    fn zero_is_valid_and_distinct_from_absence() {
        assert_eq!(AmountOfSubstanceMol::new(0.0).unwrap().value(), 0.0);
        let absent: Option<AmountOfSubstanceMol> = None;
        assert!(absent.is_none());
    }

    #[test]
    fn material_quantity_basis_is_explicit() {
        let amount = MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap());
        let mass = MaterialQuantity::Mass(MassKg::new(2.0).unwrap());
        assert_eq!(amount.basis(), MaterialQuantityBasis::AmountOfSubstance);
        assert_eq!(mass.basis(), MaterialQuantityBasis::Mass);
        assert!(amount.checked_add(mass).is_err());
    }

    #[test]
    fn subtraction_distinguishes_underflow_from_incompatible_basis() {
        assert_eq!(
            MaterialQuantity::Count(1).checked_sub(MaterialQuantity::Count(2)),
            Err(QuantityError::Negative)
        );
        assert_eq!(
            MaterialQuantity::Count(1)
                .checked_sub(MaterialQuantity::Mass(MassKg::new(1.0).unwrap())),
            Err(QuantityError::IncompatibleBasis)
        );
    }

    #[test]
    fn count_is_integral_and_checked() {
        let count = MaterialQuantity::Count(u64::MAX);
        assert_eq!(
            count.checked_add(MaterialQuantity::Count(1)),
            Err(QuantityError::Overflow)
        );
    }

    #[test]
    fn concentration_conversion_rejects_non_finite_input_and_reports_conversion_overflow() {
        assert_eq!(
            ConcentrationMolPerCubicMetre::from_mol_per_litre(f64::NAN),
            Err(QuantityError::NonFinite)
        );
        assert_eq!(
            ConcentrationMolPerCubicMetre::from_mol_per_litre(-1.0),
            Err(QuantityError::Negative)
        );
        assert_eq!(
            ConcentrationMolPerCubicMetre::from_mol_per_litre(f64::MAX),
            Err(QuantityError::Overflow)
        );
    }

    #[test]
    fn concentration_interval_propagates_amount_and_volume_bounds_monotonically() {
        let amount = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap()),
        ).unwrap();
        let interval = ConcentrationInterval::from_amount_and_volume_bounds(
            amount, VolumeCubicMetre::new(1.0).unwrap(), VolumeCubicMetre::new(2.0).unwrap(),
        ).unwrap();
        assert_eq!(interval.minimum().value(), 1.0);
        assert_eq!(interval.maximum().value(), 4.0);
    }

    #[test]
    fn concentration_interval_rejects_wrong_basis_and_nonpositive_volume() {
        let mass = MaterialQuantityInterval::new(
            MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
            MaterialQuantity::Mass(MassKg::new(2.0).unwrap()),
        ).unwrap();
        assert_eq!(ConcentrationInterval::from_amount_and_volume_bounds(
            mass, VolumeCubicMetre::new(1.0).unwrap(), VolumeCubicMetre::new(2.0).unwrap(),
        ), Err(QuantityError::IncompatibleBasis));
        let amount = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
        ).unwrap();
        assert_eq!(ConcentrationInterval::from_amount_and_volume_bounds(
            amount, VolumeCubicMetre::new(0.0).unwrap(), VolumeCubicMetre::new(1.0).unwrap(),
        ), Err(QuantityError::NonPositive));
    }

    #[test]
    fn activity_gradient_requires_separated_bounds_for_directional_certainty() {
        let activity = |value| ChemicalActivity::new(value).unwrap();
        let interval = |minimum, maximum| ChemicalActivityInterval::new(activity(minimum), activity(maximum)).unwrap();
        assert_eq!(
            ChemicalActivityGradientInterval::new(interval(0.8, 0.9), interval(0.2, 0.4)).direction(),
            ActivityGradientDirection::DefinitelyInward,
        );
        assert_eq!(
            ChemicalActivityGradientInterval::new(interval(0.1, 0.2), interval(0.5, 0.8)).direction(),
            ActivityGradientDirection::DefinitelyOutward,
        );
        assert_eq!(
            ChemicalActivityGradientInterval::new(interval(0.4, 0.4), interval(0.4, 0.4)).direction(),
            ActivityGradientDirection::NoGradient,
        );
        assert_eq!(
            ChemicalActivityGradientInterval::new(interval(0.3, 0.7), interval(0.5, 0.8)).direction(),
            ActivityGradientDirection::Indeterminate,
        );
    }

    #[test]
    fn availability_capacity_distinguishes_guaranteed_and_uncertain_bounds() {
        let interval = |minimum, maximum| MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(minimum).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(maximum).unwrap()),
        ).unwrap();
        let guaranteed = MaterialAvailabilityCapacity::new(interval(2.0, 3.0), interval(4.0, 5.0)).unwrap();
        assert_eq!(guaranteed.status(), AvailabilityCapacityStatus::GuaranteedWithinCapacity);
        let uncertain = MaterialAvailabilityCapacity::new(interval(2.0, 4.0), interval(3.0, 5.0)).unwrap();
        assert_eq!(uncertain.status(), AvailabilityCapacityStatus::PotentiallyWithinCapacity);
        assert_eq!(uncertain.available(), interval(2.0, 4.0));
        assert_eq!(uncertain.capacity(), interval(3.0, 5.0));
    }

    #[test]
    fn availability_capacity_rejects_impossible_and_incompatible_bounds() {
        let amount_interval = |minimum, maximum| MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(minimum).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(maximum).unwrap()),
        ).unwrap();
        assert_eq!(
            MaterialAvailabilityCapacity::new(amount_interval(6.0, 7.0), amount_interval(3.0, 5.0)),
            Err(QuantityError::AvailabilityExceedsCapacity),
        );
        let mass_interval = MaterialQuantityInterval::new(
            MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
            MaterialQuantity::Mass(MassKg::new(2.0).unwrap()),
        ).unwrap();
        assert_eq!(
            MaterialAvailabilityCapacity::new(amount_interval(1.0, 2.0), mass_interval),
            Err(QuantityError::IncompatibleBasis),
        );
        let count_interval = |minimum, maximum| MaterialQuantityInterval::new(
            MaterialQuantity::Count(minimum), MaterialQuantity::Count(maximum),
        ).unwrap();
        let count_capacity = MaterialAvailabilityCapacity::new(
            count_interval(2, 4), count_interval(4, 8),
        ).unwrap();
        assert_eq!(count_capacity.status(), AvailabilityCapacityStatus::GuaranteedWithinCapacity);
    }

    #[test]
    fn concentration_conversion_uses_exact_canonical_scale() {
        let concentration = ConcentrationMolPerCubicMetre::from_mol_per_litre(0.025).unwrap();
        assert_eq!(concentration.value(), 25.0);
        assert_eq!(concentration.as_mol_per_litre(), 0.025);
    }

    #[test]
    fn temperature_conversion_rejects_below_absolute_zero() {
        assert_eq!(
            TemperatureKelvin::from_celsius(-273.16),
            Err(QuantityError::Negative)
        );
        assert_eq!(
            TemperatureKelvin::from_celsius(f64::INFINITY),
            Err(QuantityError::NonFinite)
        );
    }

    #[test]
    fn checked_float_arithmetic_rejects_overflow_and_underflow_without_wrapping() {
        let huge = MassKg::new(f64::MAX).unwrap();
        assert_eq!(huge.checked_add(huge), Err(QuantityError::Overflow));
        assert_eq!(
            MassKg::new(1.0)
                .unwrap()
                .checked_sub(MassKg::new(2.0).unwrap()),
            Err(QuantityError::Negative)
        );
        assert_eq!(
            EnergyJoule::new(1.0)
                .unwrap()
                .checked_add(EnergyJoule::new(2.0).unwrap())
                .unwrap()
                .value(),
            3.0
        );
    }

    #[test]
    fn floating_material_quantities_keep_zero_distinct_from_absence() {
        let zero = MaterialQuantity::Amount(AmountOfSubstanceMol::new(0.0).unwrap());
        assert_eq!(zero.checked_add(zero).unwrap(), zero);
        assert_ne!(Some(zero), None);
    }

    #[test]
    fn fractional_allocation_preserves_quantity_basis_and_rejects_fractional_counts() {
        let amount = MaterialQuantity::Amount(AmountOfSubstanceMol::new(10.0).unwrap());
        assert_eq!(
            amount.checked_scale_fraction(0.25).unwrap(),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.5).unwrap())
        );
        let mass = MaterialQuantity::Mass(MassKg::new(8.0).unwrap());
        assert_eq!(
            mass.checked_scale_fraction(0.5).unwrap(),
            MaterialQuantity::Mass(MassKg::new(4.0).unwrap())
        );
        assert_eq!(MaterialQuantity::Count(3).checked_scale_fraction(0.5), Err(QuantityError::InvalidFraction));
        assert_eq!(MaterialQuantity::Count(4).checked_scale_fraction(0.5), Ok(MaterialQuantity::Count(2)));
        assert_eq!(amount.checked_scale_fraction(f64::NAN), Err(QuantityError::InvalidFraction));
        assert_eq!(amount.checked_scale_fraction(1.01), Err(QuantityError::InvalidFraction));
    }

    #[test]
    fn quantity_uncertainty_interval_is_closed_ordered_and_basis_safe() {
        let min = MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap());
        let max = MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap());
        let interval = MaterialQuantityInterval::new(min, max).unwrap();
        assert_eq!(interval.minimum(), min);
        assert_eq!(interval.maximum(), max);
        assert_eq!(MaterialQuantityInterval::new(max, min), Err(QuantityError::InvertedInterval));
        assert_eq!(
            MaterialQuantityInterval::new(min, MaterialQuantity::Mass(MassKg::new(2.0).unwrap())),
            Err(QuantityError::IncompatibleBasis)
        );
        assert_eq!(
            MaterialQuantityInterval::new(MaterialQuantity::Count(2), MaterialQuantity::Count(3)).unwrap().maximum(),
            MaterialQuantity::Count(3)
        );
    }

    #[test]
    fn quantity_interval_allocation_propagates_bounds_conservatively() {
        let interval = MaterialQuantityInterval::new(
            MaterialQuantity::Mass(MassKg::new(8.0).unwrap()),
            MaterialQuantity::Mass(MassKg::new(10.0).unwrap()),
        ).unwrap();
        let allocated = interval.checked_scale_fraction_interval(0.2, 0.4).unwrap();
        assert_eq!(allocated.minimum(), MaterialQuantity::Mass(MassKg::new(1.6).unwrap()));
        assert_eq!(allocated.maximum(), MaterialQuantity::Mass(MassKg::new(4.0).unwrap()));

        let counts = MaterialQuantityInterval::new(
            MaterialQuantity::Count(4), MaterialQuantity::Count(8),
        ).unwrap();
        assert_eq!(
            counts.checked_scale_fraction_interval(0.25, 0.5).unwrap(),
            MaterialQuantityInterval::new(MaterialQuantity::Count(1), MaterialQuantity::Count(4)).unwrap()
        );
    }

    #[test]
    fn quantity_interval_allocation_rejects_invalid_or_non_integral_bounds() {
        let interval = MaterialQuantityInterval::new(
            MaterialQuantity::Count(1), MaterialQuantity::Count(3),
        ).unwrap();
        assert_eq!(interval.checked_scale_fraction_interval(0.0, 1.1), Err(QuantityError::InvalidFraction));
        assert_eq!(interval.checked_scale_fraction_interval(0.8, 0.2), Err(QuantityError::InvalidFraction));
        assert_eq!(interval.checked_scale_fraction_interval(f64::NAN, 1.0), Err(QuantityError::InvalidFraction));
        assert_eq!(interval.checked_scale_fraction_interval(0.5, 0.5), Err(QuantityError::InvalidFraction));
    }

    #[test]
    fn quantity_interval_addition_encloses_endpoint_sums_and_rejects_basis_mismatch() {
        let a = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(1.0).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(2.0).unwrap()),
        ).unwrap();
        let b = MaterialQuantityInterval::new(
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(3.0).unwrap()),
            MaterialQuantity::Amount(AmountOfSubstanceMol::new(5.0).unwrap()),
        ).unwrap();
        let sum = a.checked_add(b).unwrap();
        assert_eq!(sum.minimum(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(4.0).unwrap()));
        assert_eq!(sum.maximum(), MaterialQuantity::Amount(AmountOfSubstanceMol::new(7.0).unwrap()));
        let mass = MaterialQuantityInterval::new(
            MaterialQuantity::Mass(MassKg::new(1.0).unwrap()),
            MaterialQuantity::Mass(MassKg::new(2.0).unwrap()),
        ).unwrap();
        assert_eq!(a.checked_add(mass), Err(QuantityError::IncompatibleBasis));
    }

    #[test]
    fn nonnegative_phase_volume_interval_allows_zero_but_rejects_inversion() {
        let zero = VolumeCubicMetre::new(0.0).unwrap();
        let upper = VolumeCubicMetre::new(2.0).unwrap();
        assert_eq!(NonNegativeVolumeInterval::new(zero, upper).unwrap().minimum(), zero);
        assert_eq!(NonNegativeVolumeInterval::new(upper, zero), Err(QuantityError::InvertedInterval));
    }

    #[test]
    fn positive_volume_interval_rejects_zero_and_inverted_bounds() {
        let minimum = VolumeCubicMetre::new(1.0e-18).unwrap();
        let maximum = VolumeCubicMetre::new(2.0e-18).unwrap();
        assert_eq!(VolumeInterval::new(minimum, maximum).unwrap().minimum(), minimum);
        assert_eq!(VolumeInterval::new(VolumeCubicMetre::new(0.0).unwrap(), maximum), Err(QuantityError::NonPositive));
        assert_eq!(VolumeInterval::new(maximum, minimum), Err(QuantityError::InvertedInterval));
    }

    #[test]
    fn energy_is_a_separate_si_quantity() {
        let energy = EnergyJoule::new(12.5).unwrap();
        assert_eq!(energy.value(), 12.5);
        assert_eq!(EnergyJoule::unit(), "J");
    }
}
