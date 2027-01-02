//! Probability-level randomized-benchmarking analysis.
//!
//! The sequence-level API in the parent module works from per-sequence shot
//! counts. Many callers only have a survival probability and a shot count per
//! depth (from a backend report, a paper, or another tool). This module fits
//! the same model,
//!
//! ```text
//! P(m) = A p^m + B
//! ```
//!
//! to such data and reports the decay parameter with a confidence interval
//! and an error rate in an explicit convention:
//!
//! ```text
//! average gate infidelity   r     = (d - 1) / d   (1 - p)
//! entanglement infidelity   r_e   = (d^2 - 1) / d^2 (1 - p)
//! ```
//!
//! where `d = 2^n` for `n` qubits. Observations that share a depth are pooled
//! by shots unless the configuration forbids repeated depths.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use super::{
    fit_exponential_decay, fit_inputs, solve_linear_amplitude_offset, AggregatedObservation,
    RandomizedBenchmarkingAnalyzer, RandomizedBenchmarkingConfig, RandomizedBenchmarkingError,
    RandomizedBenchmarkingObservation, RandomizedBenchmarkingResult,
    MIN_SEQUENCE_LENGTHS_FOR_EXPONENTIAL_FIT,
};
use crate::quantum::benchmarking::statistics::confidence::standard_normal_quantile;

/// Schema version of [`RbFitResult`].
pub const RB_ANALYSIS_SCHEMA_VERSION: u32 = 1;

/// Protocol identifier reported by [`RbFitResult::protocol_id`].
pub const RB_PROTOCOL_ID: &str = "randomized_benchmarking";

/// Statistical method reported by [`RbFitResult::statistical_method`].
pub const RB_STATISTICAL_METHOD: &str = "shot-weighted least squares of A p^m + B \
     (profile grid search with golden-section refinement); Wald interval on \
     the decay rate from the profile curvature";

/// Coefficient of determination below which a fit is flagged as poor.
const POOR_FIT_R_SQUARED: f64 = 0.90;

/// Number of binomial standard deviations a survival probability may rise
/// between consecutive depths before the data are flagged as non-monotonic.
const NON_MONOTONIC_SIGMAS: f64 = 3.0;

/// Smallest standard deviation used in the monotonicity check, so that data
/// at exactly 0 or 1 are not judged with zero tolerance.
const MIN_MONOTONIC_SIGMA: f64 = 1.0e-3;

// =============================================================================
// Error-rate convention
// =============================================================================

/// Which infidelity an RB error rate denotes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RbErrorRateConvention {
    /// `r = (d - 1) / d (1 - p)`, the usual error per Clifford.
    #[default]
    AverageGateInfidelity,

    /// `r_e = (d^2 - 1) / d^2 (1 - p)`, the process (entanglement)
    /// infidelity.
    EntanglementInfidelity,
}

impl RbErrorRateConvention {
    /// Stable identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AverageGateInfidelity => "average_gate_infidelity",
            Self::EntanglementInfidelity => "entanglement_infidelity",
        }
    }

    /// The error rate for decay parameter `p` in dimension `d`.
    #[must_use]
    #[allow(
        clippy::suboptimal_flops,
        reason = "kept as the plain formula; a fused multiply-add would change rounding against the reference values"
    )]
    pub fn error_rate(self, decay_parameter: f64, dimension: f64) -> f64 {
        let factor = match self {
            Self::AverageGateInfidelity => (dimension - 1.0) / dimension,
            Self::EntanglementInfidelity => {
                dimension.mul_add(dimension, -1.0) / (dimension * dimension)
            }
        };

        factor * (1.0 - decay_parameter)
    }
}

impl fmt::Display for RbErrorRateConvention {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

// =============================================================================
// Configuration builder
// =============================================================================

/// Builds a [`RandomizedBenchmarkingConfig`] from its defaults.
#[derive(Debug, Clone, Default)]
pub struct RandomizedBenchmarkingConfigBuilder {
    config: RandomizedBenchmarkingConfig,
}

impl RandomizedBenchmarkingConfigBuilder {
    /// Number of qubits.
    #[must_use]
    pub const fn num_qubits(mut self, num_qubits: usize) -> Self {
        self.config.num_qubits = num_qubits;
        self
    }

    /// Confidence level of reported intervals, strictly inside (0, 1).
    #[must_use]
    pub const fn confidence_level(mut self, confidence_level: f64) -> Self {
        self.config.confidence_level = confidence_level;
        self
    }

    /// Error-rate convention of the probability-level analysis.
    #[must_use]
    pub const fn error_rate_convention(mut self, convention: RbErrorRateConvention) -> Self {
        self.config.error_rate_convention = convention;
        self
    }

    /// Minimum number of distinct depths the analysis requires.
    #[must_use]
    pub const fn minimum_depths(mut self, minimum_depths: usize) -> Self {
        self.config.minimum_depths = minimum_depths;
        self
    }

    /// Whether several observations may share a depth.
    #[must_use]
    pub const fn allow_repeated_depths(mut self, allow: bool) -> Self {
        self.config.allow_repeated_depths = allow;
        self
    }

    /// Sequence lengths used for generation.
    #[must_use]
    pub fn sequence_lengths(mut self, sequence_lengths: Vec<usize>) -> Self {
        self.config.sequence_lengths = sequence_lengths;
        self
    }

    /// Sequences sampled per length.
    #[must_use]
    pub const fn sequences_per_length(mut self, sequences_per_length: usize) -> Self {
        self.config.sequences_per_length = sequences_per_length;
        self
    }

    /// Shots per sequence.
    #[must_use]
    pub const fn shots_per_sequence(mut self, shots_per_sequence: usize) -> Self {
        self.config.shots_per_sequence = shots_per_sequence;
        self
    }

    /// Generation seed (non-zero).
    #[must_use]
    pub const fn seed(mut self, seed: u64) -> Self {
        self.config.seed = seed;
        self
    }

    /// Validates and returns the configuration.
    ///
    /// # Errors
    ///
    /// Returns a [`RandomizedBenchmarkingError`] when the configuration is
    /// invalid.
    pub fn build(self) -> Result<RandomizedBenchmarkingConfig, RandomizedBenchmarkingError> {
        self.config.validate()?;

        Ok(self.config)
    }
}

impl RandomizedBenchmarkingConfig {
    /// Starts a builder from the default configuration.
    #[must_use]
    pub fn builder() -> RandomizedBenchmarkingConfigBuilder {
        RandomizedBenchmarkingConfigBuilder::default()
    }
}

// =============================================================================
// Observation
// =============================================================================

/// One measured survival probability at one RB depth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RbObservation {
    depth: usize,
    success_probability: f64,
    shots: usize,
}

impl RbObservation {
    /// Creates a validated observation. Depth 0 (no random Cliffords) is a
    /// valid baseline.
    ///
    /// # Errors
    ///
    /// Returns [`RbAnalysisError::InvalidObservation`] when the probability
    /// is not a finite value in [0, 1] or there are no shots.
    pub fn new(
        depth: usize,
        success_probability: f64,
        shots: usize,
    ) -> Result<Self, RbAnalysisError> {
        if shots == 0 {
            return Err(RbAnalysisError::InvalidObservation {
                depth,
                reason: "an observation needs at least one shot",
            });
        }

        if !success_probability.is_finite() || !(0.0..=1.0).contains(&success_probability) {
            return Err(RbAnalysisError::InvalidObservation {
                depth,
                reason: "the success probability must be a finite value in [0, 1]",
            });
        }

        Ok(Self {
            depth,
            success_probability,
            shots,
        })
    }

    /// Number of random Cliffords before recovery.
    #[must_use]
    pub const fn depth(&self) -> usize {
        self.depth
    }

    /// Measured survival probability.
    #[must_use]
    pub const fn success_probability(&self) -> f64 {
        self.success_probability
    }

    /// Shots behind the probability.
    #[must_use]
    pub const fn shots(&self) -> usize {
        self.shots
    }
}

// =============================================================================
// Errors
// =============================================================================

/// Errors of the probability-level analysis.
#[derive(Debug, Clone, PartialEq)]
pub enum RbAnalysisError {
    /// An observation is malformed.
    InvalidObservation {
        /// Depth of the observation.
        depth: usize,
        /// What is wrong with it.
        reason: &'static str,
    },

    /// Too few observations were supplied.
    InsufficientObservations {
        /// Observations supplied.
        supplied: usize,
        /// Observations required.
        required: usize,
    },

    /// Too few distinct depths were supplied.
    InsufficientDepths {
        /// Distinct depths supplied.
        supplied: usize,
        /// Distinct depths required.
        required: usize,
    },

    /// A depth appears twice although repeated depths are not allowed.
    DuplicateDepth {
        /// The repeated depth.
        depth: usize,
    },

    /// The configuration is invalid.
    InvalidConfiguration(RandomizedBenchmarkingError),

    /// The exponential fit failed.
    Fit(RandomizedBenchmarkingError),
}

impl fmt::Display for RbAnalysisError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidObservation { depth, reason } => {
                write!(
                    formatter,
                    "invalid RB observation at depth {depth}: {reason}"
                )
            }
            Self::InsufficientObservations { supplied, required } => write!(
                formatter,
                "RB analysis needs at least {required} observations; {supplied} supplied"
            ),
            Self::InsufficientDepths { supplied, required } => write!(
                formatter,
                "RB analysis needs at least {required} distinct depths; {supplied} supplied"
            ),
            Self::DuplicateDepth { depth } => write!(
                formatter,
                "depth {depth} appears more than once and repeated depths are not allowed"
            ),
            Self::InvalidConfiguration(error) => {
                write!(formatter, "invalid RB configuration: {error}")
            }
            Self::Fit(error) => write!(formatter, "RB fit failed: {error}"),
        }
    }
}

impl Error for RbAnalysisError {}

// =============================================================================
// Result types
// =============================================================================

/// A two-sided confidence interval.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RbConfidenceInterval {
    lower: f64,
    upper: f64,
    confidence_level: f64,
}

impl RbConfidenceInterval {
    /// Lower bound.
    #[must_use]
    pub const fn lower(&self) -> f64 {
        self.lower
    }

    /// Upper bound.
    #[must_use]
    pub const fn upper(&self) -> f64 {
        self.upper
    }

    /// Confidence level.
    #[must_use]
    pub const fn confidence_level(&self) -> f64 {
        self.confidence_level
    }
}

/// A reason to treat a fit with care.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RbFitWarning {
    /// The model explains too little of the variation (R² below 0.9).
    PoorFit,
    /// Survival rises between consecutive depths by more than shot noise
    /// allows.
    NonMonotonicSurvival,
    /// The decay parameter sits at 0 or 1.
    DecayAtBoundary,
    /// No confidence interval could be derived.
    NoUncertainty,
}

/// Goodness-of-fit summary.
#[derive(Debug, Clone, PartialEq)]
pub struct RbFitQuality {
    r_squared: f64,
    residual_sum_of_squares: f64,
    warnings: Vec<RbFitWarning>,
}

impl RbFitQuality {
    /// Coefficient of determination of the weighted fit (1 for flat data
    /// that the fit reproduces exactly).
    #[must_use]
    pub const fn r_squared(&self) -> f64 {
        self.r_squared
    }

    /// Weighted residual sum of squares.
    #[must_use]
    pub const fn residual_sum_of_squares(&self) -> f64 {
        self.residual_sum_of_squares
    }

    /// Whether any warning applies.
    #[must_use]
    pub const fn has_warning(&self) -> bool {
        !self.warnings.is_empty()
    }

    /// The warnings that apply.
    #[must_use]
    pub fn warnings(&self) -> &[RbFitWarning] {
        &self.warnings
    }
}

/// Result of the probability-level analysis.
#[derive(Debug, Clone, PartialEq)]
pub struct RbFitResult {
    decay_parameter: f64,
    amplitude: f64,
    offset: f64,
    error_rate: f64,
    error_rate_convention: RbErrorRateConvention,
    num_qubits: usize,
    confidence_level: f64,
    decay_parameter_interval: Option<RbConfidenceInterval>,
    error_rate_interval: Option<RbConfidenceInterval>,
    fit_quality: RbFitQuality,
    depth_count: usize,
    sample_count: usize,
    total_shots: u128,
}

impl RbFitResult {
    /// Fitted decay parameter `p`.
    #[must_use]
    pub const fn decay_parameter(&self) -> f64 {
        self.decay_parameter
    }

    /// Fitted amplitude `A`.
    #[must_use]
    pub const fn amplitude(&self) -> f64 {
        self.amplitude
    }

    /// Fitted offset `B`.
    #[must_use]
    pub const fn offset(&self) -> f64 {
        self.offset
    }

    /// Error rate in [`Self::error_rate_convention`].
    #[must_use]
    pub const fn error_rate(&self) -> f64 {
        self.error_rate
    }

    /// Convention of [`Self::error_rate`].
    #[must_use]
    pub const fn error_rate_convention(&self) -> RbErrorRateConvention {
        self.error_rate_convention
    }

    /// Number of qubits.
    #[must_use]
    pub const fn num_qubits(&self) -> usize {
        self.num_qubits
    }

    /// Confidence level of the intervals.
    #[must_use]
    pub const fn confidence_level(&self) -> f64 {
        self.confidence_level
    }

    /// Confidence interval of the decay parameter, when it can be derived.
    #[must_use]
    pub const fn decay_parameter_confidence_interval(&self) -> Option<RbConfidenceInterval> {
        self.decay_parameter_interval
    }

    /// Confidence interval of the error rate, when it can be derived.
    #[must_use]
    pub const fn error_rate_confidence_interval(&self) -> Option<RbConfidenceInterval> {
        self.error_rate_interval
    }

    /// Goodness of fit.
    #[must_use]
    pub const fn fit_quality(&self) -> &RbFitQuality {
        &self.fit_quality
    }

    /// Number of distinct depths fitted.
    #[must_use]
    pub const fn depth_count(&self) -> usize {
        self.depth_count
    }

    /// Number of observations supplied.
    #[must_use]
    pub const fn sample_count(&self) -> usize {
        self.sample_count
    }

    /// Total shots behind the observations.
    #[must_use]
    pub const fn total_shots(&self) -> u128 {
        self.total_shots
    }

    /// Protocol identifier.
    #[must_use]
    pub const fn protocol_id(&self) -> &'static str {
        RB_PROTOCOL_ID
    }

    /// Statistical method.
    #[must_use]
    pub const fn statistical_method(&self) -> &'static str {
        RB_STATISTICAL_METHOD
    }

    /// Schema version.
    #[must_use]
    pub const fn schema_version(&self) -> u32 {
        RB_ANALYSIS_SCHEMA_VERSION
    }

    /// Stable 64-bit FNV-1a fingerprint of the whole result, as hex.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
        const PRIME: u64 = 0x0000_0100_0000_01b3;

        let text = format!("{RB_ANALYSIS_SCHEMA_VERSION}|{self:?}");

        let hash = text.bytes().fold(OFFSET, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(PRIME)
        });

        format!("{hash:016x}")
    }
}

// =============================================================================
// Analyzer dispatch
// =============================================================================

/// Observation types that [`RandomizedBenchmarkingAnalyzer::analyze`]
/// accepts.
pub trait RbAnalysisInput: Sized {
    /// What analyzing a slice of these observations returns.
    type Output;

    /// Analyzes `observations` with `analyzer`.
    fn analyze_with(
        analyzer: &RandomizedBenchmarkingAnalyzer,
        observations: &[Self],
    ) -> Self::Output;
}

impl RbAnalysisInput for RandomizedBenchmarkingObservation {
    type Output = Result<RandomizedBenchmarkingResult, RandomizedBenchmarkingError>;

    fn analyze_with(
        analyzer: &RandomizedBenchmarkingAnalyzer,
        observations: &[Self],
    ) -> Self::Output {
        analyzer.analyze_sequences(observations)
    }
}

impl RbAnalysisInput for RbObservation {
    type Output = Result<RbFitResult, RbAnalysisError>;

    fn analyze_with(
        analyzer: &RandomizedBenchmarkingAnalyzer,
        observations: &[Self],
    ) -> Self::Output {
        analyzer.analyze_probabilities(observations)
    }
}

impl RandomizedBenchmarkingAnalyzer {
    /// Fits per-depth survival probabilities.
    ///
    /// # Errors
    ///
    /// Returns an [`RbAnalysisError`] when the configuration is invalid, the
    /// data are too few, a depth repeats where that is not allowed, or the
    /// fit fails.
    #[allow(
        clippy::cast_precision_loss,
        reason = "qubit counts are at most MAX_RB_ANALYSIS_QUBITS, so 2^n is exact in f64"
    )]
    pub fn analyze_probabilities(
        &self,
        observations: &[RbObservation],
    ) -> Result<RbFitResult, RbAnalysisError> {
        let config = self.config();

        config
            .validate()
            .map_err(RbAnalysisError::InvalidConfiguration)?;

        let required_depths = config
            .minimum_depths
            .max(MIN_SEQUENCE_LENGTHS_FOR_EXPONENTIAL_FIT);

        if observations.is_empty() {
            return Err(RbAnalysisError::InsufficientObservations {
                supplied: 0,
                required: required_depths,
            });
        }

        let aggregated = pool_by_depth(observations, config.allow_repeated_depths)?;

        if aggregated.len() < required_depths {
            return Err(RbAnalysisError::InsufficientDepths {
                supplied: aggregated.len(),
                required: required_depths,
            });
        }

        let fit = fit_exponential_decay(&aggregated, config).map_err(RbAnalysisError::Fit)?;

        let dimension = (1_u64 << config.num_qubits) as f64;
        let convention = config.error_rate_convention;
        let error_rate = convention
            .error_rate(fit.decay_parameter, dimension)
            .max(0.0);

        let decay_parameter_interval =
            decay_interval(&aggregated, fit.decay_parameter, config.confidence_level)
                .map_err(RbAnalysisError::Fit)?;

        // The error rate falls as p rises, so the bounds swap.
        let error_rate_interval = decay_parameter_interval.map(|interval| RbConfidenceInterval {
            lower: convention.error_rate(interval.upper, dimension).max(0.0),
            upper: convention.error_rate(interval.lower, dimension).max(0.0),
            confidence_level: interval.confidence_level,
        });

        let mut warnings = Vec::new();

        let residual_sum_of_squares = fit.diagnostics.sum_squared_error;

        let r_squared =
            fit.diagnostics
                .r_squared
                .unwrap_or(if residual_sum_of_squares <= f64::EPSILON {
                    1.0
                } else {
                    0.0
                });

        if r_squared < POOR_FIT_R_SQUARED {
            warnings.push(RbFitWarning::PoorFit);
        }

        if is_non_monotonic(&aggregated) {
            warnings.push(RbFitWarning::NonMonotonicSurvival);
        }

        if fit.diagnostics.decay_parameter_at_boundary {
            warnings.push(RbFitWarning::DecayAtBoundary);
        }

        if decay_parameter_interval.is_none() && fit.decay_parameter < 1.0 {
            warnings.push(RbFitWarning::NoUncertainty);
        }

        Ok(RbFitResult {
            decay_parameter: fit.decay_parameter,
            amplitude: fit.amplitude,
            offset: fit.offset,
            error_rate,
            error_rate_convention: convention,
            num_qubits: config.num_qubits,
            confidence_level: config.confidence_level,
            decay_parameter_interval,
            error_rate_interval,
            fit_quality: RbFitQuality {
                r_squared,
                residual_sum_of_squares,
                warnings,
            },
            depth_count: aggregated.len(),
            sample_count: observations.len(),
            total_shots: aggregated
                .iter()
                .map(|observation| u128::from(observation.shots))
                .sum(),
        })
    }
}

// =============================================================================
// Helpers
// =============================================================================

/// Pools observations that share a depth, weighting by shots.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "shot counts stay far below 2^52 and the rounded success count is in [0, shots]"
)]
#[allow(
    clippy::suboptimal_flops,
    reason = "kept as the plain formula; a fused multiply-add would change rounding against the reference values"
)]
fn pool_by_depth(
    observations: &[RbObservation],
    allow_repeated_depths: bool,
) -> Result<Vec<AggregatedObservation>, RbAnalysisError> {
    // depth -> (observations, shots, probability-weighted shots)
    let mut pools: BTreeMap<usize, (usize, u64, f64)> = BTreeMap::new();

    for observation in observations {
        let shots =
            u64::try_from(observation.shots).map_err(|_| RbAnalysisError::InvalidObservation {
                depth: observation.depth,
                reason: "the shot count does not fit in 64 bits",
            })?;

        let pool = pools.entry(observation.depth).or_insert((0, 0, 0.0));

        if pool.0 > 0 && !allow_repeated_depths {
            return Err(RbAnalysisError::DuplicateDepth {
                depth: observation.depth,
            });
        }

        pool.0 += 1;
        pool.1 = pool
            .1
            .checked_add(shots)
            .ok_or(RbAnalysisError::InvalidObservation {
                depth: observation.depth,
                reason: "the pooled shot count overflows",
            })?;
        pool.2 = observation
            .success_probability
            .mul_add(shots as f64, pool.2);
    }

    Ok(pools
        .into_iter()
        .map(|(depth, (count, shots, weighted))| {
            let survival_probability = (weighted / shots as f64).clamp(0.0, 1.0);

            AggregatedObservation {
                length: depth,
                sequence_count: count,
                successes: (survival_probability * shots as f64).round() as u64,
                shots,
                survival_probability,
            }
        })
        .collect())
}

/// Whether survival rises between consecutive depths by more than shot noise.
#[allow(
    clippy::cast_precision_loss,
    reason = "shot counts stay far below 2^52, so converting them to f64 is exact"
)]
fn is_non_monotonic(aggregated: &[AggregatedObservation]) -> bool {
    aggregated.windows(2).any(|pair| {
        let sigma = |observation: &AggregatedObservation| {
            let p = observation.survival_probability;

            (p * (1.0 - p) / observation.shots as f64).sqrt()
        };

        let combined = sigma(&pair[0])
            .hypot(sigma(&pair[1]))
            .max(MIN_MONOTONIC_SIGMA);

        pair[1].survival_probability - pair[0].survival_probability
            > NON_MONOTONIC_SIGMAS * combined
    })
}

/// Wald interval of the decay parameter from the curvature of the profile
/// residual `S(k)`, with `p = exp(-k)`:
///
/// ```text
/// Var(k) ≈ 2 / S''(k) · max(1, S_min / (n - 3))
/// ```
///
/// The variance is inflated by the reduced chi-square when the scatter
/// exceeds shot noise. Returns `None` when the curvature is not positive
/// (for example for flat data, where `k` is not identifiable).
#[allow(
    clippy::cast_precision_loss,
    reason = "observation counts stay far below 2^52, so converting them to f64 is exact"
)]
#[allow(
    clippy::suboptimal_flops,
    reason = "kept as the plain formula; a fused multiply-add would change rounding against the reference values"
)]
fn decay_interval(
    aggregated: &[AggregatedObservation],
    decay_parameter: f64,
    confidence_level: f64,
) -> Result<Option<RbConfidenceInterval>, RandomizedBenchmarkingError> {
    if !(decay_parameter > 0.0 && decay_parameter < 1.0) {
        return Ok(None);
    }

    let (x, y, weights) = fit_inputs(aggregated)?;

    let profile = |k: f64| -> Result<Option<f64>, RandomizedBenchmarkingError> {
        Ok(solve_linear_amplitude_offset(&x, &y, &weights, k)?.map(|candidate| candidate.sse))
    };

    let k = -decay_parameter.ln();
    let step = (k * 1.0e-3).max(1.0e-6);

    let points = if k - step > 0.0 {
        [k - step, k, k + step]
    } else {
        [k, k + step, 2.0f64.mul_add(step, k)]
    };

    let (Some(left), Some(middle), Some(right)) = (
        profile(points[0])?,
        profile(points[1])?,
        profile(points[2])?,
    ) else {
        return Ok(None);
    };

    let curvature = (2.0f64.mul_add(-middle, left) + right) / (step * step);

    if !curvature.is_finite() || curvature <= 0.0 {
        return Ok(None);
    }

    let minimum = profile(k)?.unwrap_or(middle);
    let degrees_of_freedom = aggregated.len().saturating_sub(3);

    let scale = if degrees_of_freedom == 0 {
        1.0
    } else {
        (minimum / degrees_of_freedom as f64).max(1.0)
    };

    let standard_error = (2.0 / curvature * scale).sqrt();

    let Ok(z) = standard_normal_quantile(0.5 + confidence_level / 2.0) else {
        return Ok(None);
    };

    let k_low = z.mul_add(-standard_error, k).max(0.0);
    let k_high = z.mul_add(standard_error, k);

    let lower = (-k_high).exp().min(decay_parameter);
    let upper = (-k_low).exp().max(decay_parameter).min(1.0);

    if !lower.is_finite() || !upper.is_finite() {
        return Ok(None);
    }

    Ok(Some(RbConfidenceInterval {
        lower,
        upper,
        confidence_level,
    }))
}
