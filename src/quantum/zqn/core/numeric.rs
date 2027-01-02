//! Checked floating-point arithmetic for ZQN.
//!
//! Integer types offer `checked_add` and friends that return `None` on
//! overflow. ZQN probabilities, rates and bounds are `f64`, where overflow
//! silently becomes infinity and `0.0 / 0.0` becomes NaN. [`CheckedFloat`]
//! gives `f64` the same `Option`-returning shape, so a non-finite input or
//! result is reported instead of propagating into a noise model.

#![forbid(unsafe_code)]

/// `Option`-returning arithmetic for finite floating-point values.
///
/// Every operation returns `None` when an operand or the result is NaN or
/// infinite, and division also returns `None` for a zero divisor.
pub trait CheckedFloat: Sized {
    /// Finite addition.
    fn checked_add(self, rhs: Self) -> Option<Self>;

    /// Finite subtraction.
    fn checked_sub(self, rhs: Self) -> Option<Self>;

    /// Finite multiplication.
    fn checked_mul(self, rhs: Self) -> Option<Self>;

    /// Finite division by a non-zero divisor.
    fn checked_div(self, rhs: Self) -> Option<Self>;
}

fn finite(value: f64) -> Option<f64> {
    value.is_finite().then_some(value)
}

impl CheckedFloat for f64 {
    fn checked_add(self, rhs: Self) -> Option<Self> {
        finite(finite(self)? + finite(rhs)?)
    }

    fn checked_sub(self, rhs: Self) -> Option<Self> {
        finite(finite(self)? - finite(rhs)?)
    }

    fn checked_mul(self, rhs: Self) -> Option<Self> {
        finite(finite(self)? * finite(rhs)?)
    }

    fn checked_div(self, rhs: Self) -> Option<Self> {
        let divisor = finite(rhs)?;

        if divisor == 0.0 {
            return None;
        }

        finite(finite(self)? / divisor)
    }
}

#[cfg(test)]
mod tests {
    use super::CheckedFloat;

    #[test]
    fn finite_results_pass_through() {
        assert_eq!(0.25f64.checked_add(0.5), Some(0.75));
        assert_eq!(1.0f64.checked_sub(0.25), Some(0.75));
        assert_eq!(0.5f64.checked_mul(0.5), Some(0.25));
        assert_eq!(1.0f64.checked_div(4.0), Some(0.25));
    }

    #[test]
    fn overflow_and_non_finite_values_are_rejected() {
        assert_eq!(f64::MAX.checked_add(f64::MAX), None);
        assert_eq!(f64::MAX.checked_mul(2.0), None);
        assert_eq!(f64::NAN.checked_add(1.0), None);
        assert_eq!(1.0f64.checked_sub(f64::INFINITY), None);
    }

    #[test]
    fn division_by_zero_is_rejected() {
        assert_eq!(1.0f64.checked_div(0.0), None);
        assert_eq!(0.0f64.checked_div(-0.0), None);
    }
}
