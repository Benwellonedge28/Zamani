//! Numerical helpers shared across the quantum subsystem.
//!
//! These are plain, dependency-free implementations of standard numerical
//! routines that several benchmarking, error-correction and optimization
//! modules need. Keeping one copy avoids each module carrying its own.

#![forbid(unsafe_code)]

/// Coefficients of Acklam's rational approximation, central region numerator.
const A: [f64; 6] = [
    -3.969_683_028_665_376e1,
    2.209_460_984_245_205e2,
    -2.759_285_104_469_687e2,
    1.383_577_518_672_69e2,
    -3.066_479_806_614_716e1,
    2.506_628_277_459_239,
];

/// Central region denominator.
const B: [f64; 5] = [
    -5.447_609_879_822_406e1,
    1.615_858_368_580_409e2,
    -1.556_989_798_598_866e2,
    6.680_131_188_771_972e1,
    -1.328_068_155_288_572e1,
];

/// Tail numerator.
const C: [f64; 6] = [
    -7.784_894_002_430_293e-3,
    -3.223_964_580_411_365e-1,
    -2.400_758_277_161_838,
    -2.549_732_539_343_734,
    4.374_664_141_464_968,
    2.938_163_982_698_783,
];

/// Tail denominator.
const D: [f64; 4] = [
    7.784_695_709_041_462e-3,
    3.224_671_290_700_398e-1,
    2.445_134_137_142_996,
    3.754_408_661_907_416,
];

/// Below this probability the lower-tail formula applies.
const LOW: f64 = 0.024_25;

/// Above this probability the upper-tail formula applies.
const HIGH: f64 = 1.0 - LOW;

/// Returns the quantile of the standard normal distribution at `p`: the
/// value `x` with `P(Z <= x) = p`.
///
/// Uses Acklam's rational approximation, whose relative error is below
/// 1.15e-9 across the whole range. `p = 0` gives negative infinity, `p = 1`
/// gives positive infinity, and a `p` outside `[0, 1]` or NaN gives NaN.
#[must_use]
#[allow(
    clippy::float_cmp,
    reason = "exact comparison with a boundary value (such as 0 or 1) is intended"
)]
pub fn standard_normal_quantile(p: f64) -> f64 {
    if p.is_nan() || !(0.0..=1.0).contains(&p) {
        return f64::NAN;
    }
    if p == 0.0 {
        return f64::NEG_INFINITY;
    }
    if p == 1.0 {
        return f64::INFINITY;
    }

    let tail = |q: f64| {
        let numerator = C[0]
            .mul_add(q, C[1])
            .mul_add(q, C[2])
            .mul_add(q, C[3])
            .mul_add(q, C[4])
            .mul_add(q, C[5]);
        let denominator = D[0]
            .mul_add(q, D[1])
            .mul_add(q, D[2])
            .mul_add(q, D[3])
            .mul_add(q, 1.0);
        numerator / denominator
    };

    if p < LOW {
        tail((-2.0 * p.ln()).sqrt())
    } else if p <= HIGH {
        let q = p - 0.5;
        let r = q * q;
        let numerator = A[0]
            .mul_add(r, A[1])
            .mul_add(r, A[2])
            .mul_add(r, A[3])
            .mul_add(r, A[4])
            .mul_add(r, A[5])
            * q;
        let denominator = B[0]
            .mul_add(r, B[1])
            .mul_add(r, B[2])
            .mul_add(r, B[3])
            .mul_add(r, B[4])
            .mul_add(r, 1.0);
        numerator / denominator
    } else {
        -tail((-2.0 * (1.0 - p).ln()).sqrt())
    }
}

#[cfg(test)]
#[allow(
    clippy::float_cmp,
    reason = "tests compare values that are computed exactly"
)]
mod tests {
    use super::standard_normal_quantile;

    fn close(actual: f64, expected: f64) -> bool {
        (actual - expected).abs() < 1e-6
    }

    #[test]
    fn median_is_zero() {
        assert!(close(standard_normal_quantile(0.5), 0.0));
    }

    #[test]
    fn matches_known_quantiles() {
        assert!(close(standard_normal_quantile(0.975), 1.959_963_985));
        assert!(close(standard_normal_quantile(0.025), -1.959_963_985));
        assert!(close(standard_normal_quantile(0.841_344_746), 1.0));
        // Tail regions.
        assert!(close(standard_normal_quantile(0.001), -3.090_232_306));
        assert!(close(standard_normal_quantile(0.999), 3.090_232_306));
    }

    #[test]
    fn is_symmetric() {
        for p in [0.01, 0.1, 0.2, 0.3, 0.4] {
            let low = standard_normal_quantile(p);
            let high = standard_normal_quantile(1.0 - p);
            assert!((low + high).abs() < 1e-9, "p = {p}");
        }
    }

    #[test]
    fn edges_and_invalid_inputs() {
        assert_eq!(standard_normal_quantile(0.0), f64::NEG_INFINITY);
        assert_eq!(standard_normal_quantile(1.0), f64::INFINITY);
        assert!(standard_normal_quantile(-0.1).is_nan());
        assert!(standard_normal_quantile(1.1).is_nan());
        assert!(standard_normal_quantile(f64::NAN).is_nan());
    }
}
