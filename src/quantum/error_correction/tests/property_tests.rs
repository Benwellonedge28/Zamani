//! Production-grade property and invariant tests for Zamani QEC.
//!
//! These tests are intentionally written without requiring a third-party
//! property-testing framework. They provide deterministic property generation,
//! bounded resource testing, malformed-input testing, backend/QPU boundary
//! testing, and mathematical invariants.
//!
//! The tests are designed around the following architectural principles:
//!
//! 1. Untrusted input must be validated before reaching QEC algorithms.
//! 2. QEC workloads must remain bounded by explicit resource policies.
//! 3. Core algorithms must return errors instead of panicking.
//! 4. Deterministic configurations must produce deterministic results.
//! 5. Sparse/streaming/partitioned execution must not alter mathematical
//!    correctness.
//! 6. CPU, parallel, GPU, accelerator, distributed, and QPU execution are
//!    explicit execution backends/capabilities.
//! 7. A QPU is never implicitly trusted merely because it is a backend.
//!
//! NOTE:
//! This file intentionally keeps the generated test domain conservative.
//! Property tests should detect invariant violations without becoming an
//! accidental denial-of-service workload themselves.

use std::collections::BTreeSet;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::{Duration, Instant};

use super::super::arithmetic::{validate_probability, Probability};
use super::super::backend::BackendKind;
use super::super::cancellation::{CancellationSource, CancellationToken};
use super::super::capabilities::{Capability, CapabilitySet};
use super::super::configuration::QecConfig;
use super::super::deterministic::{ReproducibleRng, DEFAULT_DETERMINISTIC_SEED};
use super::super::limits::QecLimits;
use super::super::memory::MemoryBudget;
use super::super::resources::ResourceManager;
use super::super::stabilizer::{Pauli, PauliString, QubitIndex};
use super::super::surface_code::{SurfaceCode, SurfaceStabilizer};
use super::super::surface_coder::SurfaceCodeDecoder;
use super::super::version::Version;
use super::super::{api_version, ExecutionEnvironment, QEC_API_VERSION};

// -----------------------------------------------------------------------------
// Test constants
// -----------------------------------------------------------------------------

const TEST_SEED: u64 = 0x5A4D_414E_4951_4543; // "ZAMANI QEC"

const MIN_DISTANCE: usize = 3;
const MAX_PROPERTY_DISTANCE: usize = 15;

const MAX_GENERATED_CASES: usize = 256;

const MAX_PROPERTY_RUNTIME: Duration = Duration::from_secs(10);

// -----------------------------------------------------------------------------
// Deterministic pseudo-random generator
// -----------------------------------------------------------------------------

/// Small deterministic PRNG used exclusively by this test module.
///
/// This is deliberately not cryptographic. It exists to guarantee that the
/// same seed and the same test always explore the same cases.
#[derive(Debug, Clone)]
struct PropertyRng {
    state: u64,
}

impl PropertyRng {
    const fn new(seed: u64) -> Self {
        // SplitMix64 never gets stuck, so even a zero seed is usable.
        Self { state: seed }
    }

    const fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);

        let mut value = self.state;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    fn next_usize(&mut self, upper_exclusive: usize) -> usize {
        if upper_exclusive == 0 {
            return 0;
        }

        usize::try_from(self.next_u64() % (upper_exclusive as u64)).unwrap_or(0)
    }

    fn next_bool(&mut self) -> bool {
        self.next_u64() & 1 == 1
    }
}

fn assert_no_panic<T, F>(operation: F) -> T
where
    F: FnOnce() -> T,
{
    catch_unwind(AssertUnwindSafe(operation)).expect("QEC property must not panic")
}

/// Odd distances from `MIN_DISTANCE` to `MAX_PROPERTY_DISTANCE`.
fn bounded_distance_cases() -> impl Iterator<Item = usize> {
    (MIN_DISTANCE..=MAX_PROPERTY_DISTANCE).step_by(2)
}

fn code(distance: usize) -> SurfaceCode {
    SurfaceCode::new(distance).expect("odd distances from 3 are valid")
}

fn assert_property_runtime(started: Instant) {
    assert!(
        started.elapsed() < MAX_PROPERTY_RUNTIME,
        "property exceeded its runtime budget"
    );
}

// -----------------------------------------------------------------------------
// Generator properties
// -----------------------------------------------------------------------------

#[test]
fn property_rng_is_deterministic() {
    let mut first = PropertyRng::new(TEST_SEED);
    let mut second = PropertyRng::new(TEST_SEED);

    for _ in 0..MAX_GENERATED_CASES {
        assert_eq!(first.next_u64(), second.next_u64());
    }
}

#[test]
fn property_rng_zero_seed_is_stable() {
    let mut rng = PropertyRng::new(0);

    let values: BTreeSet<_> = (0..64).map(|_| rng.next_u64()).collect();

    assert!(values.len() > 60, "a zero seed must not get stuck");
}

#[test]
fn property_generated_distances_are_bounded() {
    let mut rng = PropertyRng::new(TEST_SEED);

    for _ in 0..MAX_GENERATED_CASES {
        let distance = MIN_DISTANCE + 2 * rng.next_usize(7);

        assert!((MIN_DISTANCE..=MAX_PROPERTY_DISTANCE).contains(&distance));
        assert_eq!(distance % 2, 1);
    }
}

// -----------------------------------------------------------------------------
// Configuration properties
// -----------------------------------------------------------------------------

#[test]
fn property_configuration_has_explicit_resource_boundaries() {
    let config = QecConfig::production();

    let limits = config
        .validated_limits()
        .expect("the production configuration has valid limits");

    assert!(limits.max_qubits < usize::MAX);
    assert!(limits.max_memory_bytes < u64::MAX);
    assert!(limits.max_decoder_time_ns < u64::MAX);
}

#[test]
fn property_configuration_is_deterministic_by_default() {
    let config = QecConfig::deterministic_test();

    assert!(config.validate().is_ok());
    assert!(config.requires_determinism());
    assert_eq!(QecConfig::deterministic_test(), config);
}

#[test]
fn property_configuration_rejects_unbounded_resource_requests() {
    let mut config = QecConfig::production();
    config.limits.max_qubits = 0;

    assert!(
        config.validate().is_err(),
        "a zero ceiling must not be read as unlimited"
    );
}

#[test]
fn property_valid_configuration_passes_validation() {
    assert!(QecConfig::production().validate().is_ok());
    assert!(QecConfig::deterministic_test().validate().is_ok());
    assert!(QecLimits::default().validate().is_ok());
}

#[test]
fn property_validation_never_panics_on_bounded_inputs() {
    let mut rng = PropertyRng::new(TEST_SEED ^ 0x0A11);

    for _ in 0..MAX_GENERATED_CASES {
        let limits = QecLimits {
            max_code_distance: rng.next_usize(64),
            max_qubits: rng.next_usize(1 << 16),
            max_rounds: rng.next_usize(1024),
            max_parallelism: rng.next_usize(64),
            ..QecLimits::default()
        };

        let _ = assert_no_panic(|| limits.validate());
    }
}

// -----------------------------------------------------------------------------
// Probability properties
// -----------------------------------------------------------------------------

#[test]
fn property_probability_zero_is_handled_without_panic() {
    assert!(assert_no_panic(|| validate_probability(0.0)).is_ok());
}

#[test]
fn property_probability_one_is_valid() {
    assert!(validate_probability(1.0).is_ok());
    assert!(Probability::new(1.0).is_ok());
}

#[test]
fn property_probability_greater_than_one_is_rejected() {
    for value in [1.0 + f64::EPSILON, 1.5, 2.0, f64::MAX] {
        assert!(validate_probability(value).is_err(), "{value} > 1");
    }
}

#[test]
fn property_negative_probability_is_rejected() {
    for value in [-f64::MIN_POSITIVE, -0.5, -1.0, f64::MIN] {
        assert!(validate_probability(value).is_err(), "{value} < 0");
    }
}

#[test]
fn property_nan_probability_is_rejected() {
    assert!(validate_probability(f64::NAN).is_err());
}

#[test]
fn property_infinite_probability_is_rejected() {
    assert!(validate_probability(f64::INFINITY).is_err());
    assert!(validate_probability(f64::NEG_INFINITY).is_err());
}

#[test]
fn property_random_probabilities_in_range_are_accepted() {
    let mut rng = PropertyRng::new(TEST_SEED ^ 0x9E0B);

    for _ in 0..MAX_GENERATED_CASES {
        #[allow(
            clippy::cast_precision_loss,
            reason = "a 53-bit mantissa is plenty for a test probability"
        )]
        let value = (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64;

        assert!(validate_probability(value).is_ok(), "{value} is in [0, 1]");
    }
}

// -----------------------------------------------------------------------------
// Surface-code structure properties
// -----------------------------------------------------------------------------

#[test]
fn property_surface_code_distances_are_structurally_valid() {
    let started = Instant::now();

    for distance in bounded_distance_cases() {
        let code = code(distance);

        assert_eq!(code.distance(), distance);
        assert_eq!(code.num_data_qubits(), distance * distance);
        assert_eq!(code.num_stabilizers(), distance * distance - 1);
        assert_eq!(code.num_logical_qubits(), 1);
        assert!(code.validate().is_ok());
    }

    assert_property_runtime(started);
}

#[test]
fn property_surface_code_ids_are_unique() {
    for distance in bounded_distance_cases() {
        let code = code(distance);

        let ids: BTreeSet<_> = code
            .data_qubits()
            .iter()
            .map(|qubit| qubit.index())
            .collect();

        assert_eq!(ids.len(), code.num_data_qubits());
    }
}

#[test]
fn property_surface_code_coordinates_are_unique() {
    for distance in bounded_distance_cases() {
        let code = code(distance);

        let coordinates: BTreeSet<_> = code
            .data_qubits()
            .iter()
            .map(|qubit| (qubit.coordinate().row(), qubit.coordinate().column()))
            .collect();

        assert_eq!(coordinates.len(), code.num_data_qubits());
    }
}

#[test]
fn property_surface_code_qubits_are_within_declared_distance() {
    for distance in bounded_distance_cases() {
        let code = code(distance);

        for qubit in code.data_qubits() {
            assert!(qubit.coordinate().row() < distance);
            assert!(qubit.coordinate().column() < distance);

            assert_eq!(
                code.qubit_at(qubit.coordinate())
                    .expect("listed coordinate"),
                *qubit
            );
        }
    }
}

#[test]
fn property_stabilizer_ids_are_unique() {
    for distance in bounded_distance_cases() {
        let code = code(distance);

        let ids: BTreeSet<_> = code
            .stabilizers()
            .iter()
            .map(SurfaceStabilizer::id)
            .collect();

        assert_eq!(ids.len(), code.num_stabilizers());
    }
}

#[test]
fn property_stabilizer_support_contains_only_known_qubits() {
    for distance in bounded_distance_cases() {
        let code = code(distance);

        for stabilizer in code.stabilizers() {
            assert!(
                stabilizer
                    .support()
                    .iter()
                    .all(|qubit| qubit.0 < code.num_data_qubits()),
                "stabilizer {} touches an unknown qubit",
                stabilizer.id()
            );
        }
    }
}

#[test]
fn property_stabilizer_support_has_no_duplicates() {
    for distance in bounded_distance_cases() {
        for stabilizer in code(distance).stabilizers() {
            let unique: BTreeSet<_> = stabilizer.support().iter().collect();

            assert_eq!(unique.len(), stabilizer.support().len());
            assert!((2..=4).contains(&stabilizer.weight()));
        }
    }
}

#[test]
fn property_valid_stabilizers_commute() {
    for distance in [3, 5, 7] {
        let code = code(distance);
        let width = code.num_data_qubits();

        let operators: Vec<_> = code
            .stabilizers()
            .iter()
            .map(|stabilizer| stabilizer.pauli_string(width).expect("in range"))
            .collect();

        for (index, first) in operators.iter().enumerate() {
            for second in &operators[index + 1..] {
                assert!(first.commutes_with(second).expect("same width"));
            }
        }
    }
}

#[test]
fn property_logical_operators_commute_with_stabilizers() {
    for distance in bounded_distance_cases() {
        let code = code(distance);
        let width = code.num_data_qubits();

        for stabilizer in code.stabilizers() {
            let operator = stabilizer.pauli_string(width).expect("in range");

            assert!(code
                .logical_x()
                .operator()
                .commutes_with(&operator)
                .expect("same width"));
            assert!(code
                .logical_z()
                .operator()
                .commutes_with(&operator)
                .expect("same width"));
        }

        // The two logical operators of one logical qubit must anticommute.
        assert!(code
            .logical_x()
            .operator()
            .anticommutes_with(code.logical_z().operator())
            .expect("same width"));
    }
}

// -----------------------------------------------------------------------------
// Syndrome and decoding properties
// -----------------------------------------------------------------------------

#[test]
fn property_identity_error_produces_trivial_syndrome() {
    for distance in bounded_distance_cases() {
        let code = code(distance);

        let syndrome = code
            .syndrome(&PauliString::identity(code.num_data_qubits()))
            .expect("identity has a syndrome");

        assert!(syndrome.is_trivial());
    }
}

#[test]
fn property_syndrome_dimensions_match_code() {
    let mut rng = PropertyRng::new(TEST_SEED ^ 0x5D);

    for distance in bounded_distance_cases() {
        let code = code(distance);

        let mut error = PauliString::identity(code.num_data_qubits());

        let qubit = rng.next_usize(code.num_data_qubits());
        error
            .set_pauli(QubitIndex(qubit), Pauli::Y)
            .expect("qubit inside the code");

        let syndrome = code.syndrome(&error).expect("full-width error");

        assert_eq!(syndrome.len(), code.num_stabilizers());
        assert!(!syndrome.is_trivial(), "a single Y is always detected");
    }
}

#[test]
fn property_decoder_does_not_panic_on_identity_syndrome() {
    for distance in [3, 5] {
        let code = code(distance);

        let syndrome = code
            .syndrome(&PauliString::identity(code.num_data_qubits()))
            .expect("identity has a syndrome");

        let decoder = SurfaceCodeDecoder::new(code).expect("valid code");

        assert!(assert_no_panic(|| decoder.decode_surface(&syndrome)).is_ok());
    }
}

#[test]
fn property_identity_syndrome_has_no_logical_failure() {
    let code = code(3);

    let syndrome = code
        .syndrome(&PauliString::identity(code.num_data_qubits()))
        .expect("identity has a syndrome");

    let result = SurfaceCodeDecoder::new(code)
        .expect("valid code")
        .decode_surface(&syndrome)
        .expect("trivial syndrome decodes");

    assert!(result.is_identity_correction());
}

#[test]
fn property_identity_decode_is_deterministic() {
    let code = code(3);

    let syndrome = code
        .syndrome(&PauliString::identity(code.num_data_qubits()))
        .expect("identity has a syndrome");

    let decoder = SurfaceCodeDecoder::new(code).expect("valid code");

    let first = decoder.decode_surface(&syndrome).expect("decodes");
    let second = decoder.decode_surface(&syndrome).expect("decodes");

    assert_eq!(first.correction(), second.correction());
}

#[test]
fn property_decoder_output_is_validated() {
    let mut rng = PropertyRng::new(TEST_SEED ^ 0xDEC0);

    let code = code(3);
    let group = code.stabilizer_group().expect("valid code");
    let decoder = SurfaceCodeDecoder::new(code.clone()).expect("valid code");

    for _ in 0..32 {
        let mut error = PauliString::identity(code.num_data_qubits());

        let pauli = [Pauli::X, Pauli::Y, Pauli::Z][rng.next_usize(3)];
        error
            .set_pauli(QubitIndex(rng.next_usize(code.num_data_qubits())), pauli)
            .expect("inside the code");

        let syndrome = code.syndrome(&error).expect("full-width error");

        let result = decoder
            .decode_surface(&syndrome)
            .expect("single errors decode");

        // Whatever correction the decoder chose, it must explain the syndrome.
        assert_eq!(
            group
                .syndrome(result.correction().operator())
                .expect("correction spans the code"),
            syndrome
        );
    }
}

#[test]
fn property_known_identity_case_is_logically_trivial() {
    let code = code(3);

    // Applying a stabilizer is the same as doing nothing: trivial syndrome.
    let stabilizer = code.stabilizers()[0]
        .pauli_string(code.num_data_qubits())
        .expect("in range");

    assert!(code.syndrome(&stabilizer).expect("full width").is_trivial());
}

// -----------------------------------------------------------------------------
// Resource-limit properties
// -----------------------------------------------------------------------------

#[test]
fn property_resource_limits_reject_excessive_distance() {
    let limits = QecLimits {
        max_code_distance: 5,
        ..QecLimits::default()
    };

    assert!(SurfaceCode::new_with_limits(5, &limits).is_ok());
    assert!(SurfaceCode::new_with_limits(7, &limits).is_err());
}

#[test]
fn property_resource_limits_reject_excessive_rounds() {
    let manager = ResourceManager::new(QecLimits {
        max_rounds: 4,
        ..QecLimits::default()
    })
    .expect("valid limits");

    assert!(manager.record_measurement_rounds(4).is_ok());
    assert!(manager.record_measurement_rounds(5).is_err());
}

#[test]
fn property_resource_limits_reject_excessive_events() {
    let manager = ResourceManager::new(QecLimits {
        max_syndrome_events: 100,
        ..QecLimits::default()
    })
    .expect("valid limits");

    assert!(manager.record_syndrome_events(100).is_ok());
    assert!(
        manager.record_syndrome_events(1).is_err(),
        "101 events exceed 100"
    );
}

#[test]
fn property_resource_limits_reject_excessive_parallelism() {
    let limits = QecLimits {
        max_parallelism: 0,
        ..QecLimits::default()
    };

    assert!(limits.validate().is_err());
    assert!(ResourceManager::new(limits).is_err());
}

#[test]
fn property_memory_budget_is_explicit() {
    let budget = MemoryBudget::from_qec_limits(&QecLimits::default());

    assert!(budget.validate().is_ok());
    assert!(!budget.is_unlimited());
    assert_eq!(budget.max_bytes, QecLimits::default().max_memory_bytes);
}

#[test]
fn property_memory_budget_rejects_overallocation() {
    let manager = ResourceManager::new(QecLimits {
        max_memory_bytes: 1024,
        ..QecLimits::default()
    })
    .expect("valid limits");

    assert!(manager.reserve_memory(1025).is_err());
    assert!(manager.reserve_memory(u64::MAX).is_err());
}

#[test]
fn property_memory_budget_allows_bounded_allocation() {
    let manager = ResourceManager::new(QecLimits {
        max_memory_bytes: 1024,
        ..QecLimits::default()
    })
    .expect("valid limits");

    {
        let _reservation = manager.reserve_memory(512).expect("fits the budget");

        assert_eq!(manager.available_memory(), 512);
    }

    assert_eq!(
        manager.available_memory(),
        1024,
        "the reservation is released on drop"
    );
}

#[test]
fn property_resource_accounting_never_exceeds_declared_limits() {
    let mut rng = PropertyRng::new(TEST_SEED ^ 0xACC7);

    let limits = QecLimits {
        max_syndrome_events: 1_000,
        ..QecLimits::default()
    };

    let manager = ResourceManager::new(limits).expect("valid limits");

    for _ in 0..MAX_GENERATED_CASES {
        let _ = manager.record_syndrome_events(rng.next_u64() % 64);

        assert!(manager.snapshot().syndrome_events <= 1_000);
    }
}

#[test]
fn property_resource_counters_are_monotonic() {
    let manager = ResourceManager::new(QecLimits::default()).expect("valid limits");

    let mut previous = manager.snapshot().graph_nodes;

    for count in [1u64, 5, 10, 0, 3] {
        manager.record_graph_nodes(count).expect("small counts fit");

        let current = manager.snapshot().graph_nodes;

        assert!(current >= previous);
        previous = current;
    }
}

#[test]
fn property_scalability_is_resource_bounded_not_infinite() {
    assert!(SurfaceCode::new(usize::MAX).is_err());
    assert!(SurfaceCode::new(usize::MAX - 1).is_err());

    let limits = QecLimits::default();

    assert!(limits.max_code_distance < usize::MAX);
}

// -----------------------------------------------------------------------------
// Determinism properties
// -----------------------------------------------------------------------------

#[test]
fn property_deterministic_configuration_produces_stable_seed() {
    let mut first = ReproducibleRng::from_seed(DEFAULT_DETERMINISTIC_SEED);
    let mut second = ReproducibleRng::from_seed(DEFAULT_DETERMINISTIC_SEED);

    for _ in 0..MAX_GENERATED_CASES {
        assert_eq!(first.next_u64(), second.next_u64());
    }

    assert_eq!(first.seed(), DEFAULT_DETERMINISTIC_SEED);
    assert_ne!(first.state(), first.seed(), "drawing advances the state");

    second.restart();

    let mut fresh = ReproducibleRng::from_seed(DEFAULT_DETERMINISTIC_SEED);

    for _ in 0..16 {
        assert_eq!(
            second.next_u64(),
            fresh.next_u64(),
            "restart replays the stream"
        );
    }

    assert_eq!(
        ReproducibleRng::from_seed(0).seed(),
        DEFAULT_DETERMINISTIC_SEED
    );
}

#[test]
fn property_deterministic_seed_changes_when_input_seed_changes() {
    let mut first = ReproducibleRng::from_seed(1);
    let mut second = ReproducibleRng::from_seed(2);

    let a: Vec<_> = (0..8).map(|_| first.next_u64()).collect();
    let b: Vec<_> = (0..8).map(|_| second.next_u64()).collect();

    assert_ne!(a, b);
}

#[test]
fn property_randomized_boolean_generation_is_deterministic() {
    let mut first = PropertyRng::new(TEST_SEED);
    let mut second = PropertyRng::new(TEST_SEED);

    let a: Vec<_> = (0..MAX_GENERATED_CASES)
        .map(|_| first.next_bool())
        .collect();
    let b: Vec<_> = (0..MAX_GENERATED_CASES)
        .map(|_| second.next_bool())
        .collect();

    assert_eq!(a, b);
    assert!(a.iter().any(|&bit| bit) && a.iter().any(|&bit| !bit));
}

// -----------------------------------------------------------------------------
// Backend and capability properties
// -----------------------------------------------------------------------------

#[test]
fn property_all_supported_backends_have_explicit_identity() {
    let names: BTreeSet<_> = super::super::supported_execution_environments()
        .iter()
        .map(|environment| environment.name())
        .collect();

    assert_eq!(
        names.len(),
        super::super::supported_execution_environments().len()
    );
    assert!(names.contains("qpu"));
    assert!(names.contains("cpu"));
}

#[test]
fn property_qpu_is_an_explicit_backend() {
    assert!(ExecutionEnvironment::Qpu.is_qpu());
    assert!(BackendKind::Qpu.is_physical_qpu());
    assert!(!BackendKind::Qpu.is_software());
}

#[test]
fn property_qpu_is_not_implicitly_selected() {
    let config = QecConfig::production();

    assert!(!config.requires_qpu());
    assert_ne!(config.backend_kind(), BackendKind::Qpu);
    assert!(!config.qpu.enabled);
}

#[test]
fn property_qpu_requires_explicit_capability() {
    assert!(ExecutionEnvironment::Qpu.requires_hardware_capability());

    let empty = CapabilitySet::new();

    assert!(!empty.contains_qpu_capability());
    assert!(!empty.can_execute_hardware());
}

#[test]
fn property_qpu_capability_is_distinct_from_cpu_decode() {
    let decode_only = CapabilitySet::from_iter([Capability::Decode]);

    assert!(decode_only.contains(Capability::Decode));
    assert!(!decode_only.contains_qpu_capability());
    assert_ne!(Capability::Decode, Capability::QpuSubmit);
}

#[test]
fn property_decode_capability_does_not_grant_distributed_execution() {
    let decode_only = CapabilitySet::from_iter([Capability::Decode]);

    assert!(!decode_only.contains(Capability::DistributedExecution));
}

#[test]
fn property_simulation_does_not_grant_qpu_access() {
    let simulate = CapabilitySet::from_iter([Capability::Simulate]);

    assert!(!simulate.contains(Capability::QpuAccess));
    assert!(!simulate.contains_qpu_capability());
}

#[test]
fn property_accelerator_access_is_separate_from_qpu_access() {
    let accelerator = CapabilitySet::from_iter([Capability::UseAccelerator]);

    assert!(accelerator.contains(Capability::UseAccelerator));
    assert!(!accelerator.contains_qpu_capability());
    assert!(ExecutionEnvironment::Accelerator.requires_hardware_capability());
    assert!(!ExecutionEnvironment::Accelerator.is_qpu());
}

#[test]
fn property_capability_attenuation_never_widens() {
    let granted = CapabilitySet::from_iter([Capability::Decode, Capability::Simulate]);
    let requested = CapabilitySet::from_iter([Capability::Decode, Capability::QpuSubmit]);

    let attenuated = granted.attenuate(&requested);

    assert!(granted.contains_all(&attenuated));
    assert!(!attenuated.contains(Capability::QpuSubmit));
}

#[test]
fn property_qpu_execution_requires_explicit_configuration() {
    let config = QecConfig::production();

    assert!(!config.qpu.enabled, "QPU execution is opt-in");
}

#[test]
fn property_qpu_configuration_is_resource_bounded() {
    let limits = QecLimits::default();

    assert!(limits.max_qpu_shots < u64::MAX);
    assert!(limits.max_qpu_circuits < u64::MAX);
}

#[test]
fn property_backend_selection_is_explicit() {
    let config = QecConfig::production();

    assert!(config.backend_kind().is_software());
}

#[test]
fn property_qpu_and_classical_backend_are_distinguishable() {
    for environment in super::super::supported_execution_environments() {
        assert_ne!(
            environment.is_qpu(),
            environment.is_classical() || environment.is_distributed()
        );
    }
}

// -----------------------------------------------------------------------------
// Streaming and partitioning properties
// -----------------------------------------------------------------------------

#[test]
fn property_streaming_has_bounded_buffer_configuration() {
    let config = QecConfig::production();

    assert!(config.streaming.buffer_capacity_events > 0);
    assert!(config.streaming.buffer_capacity_events < u64::MAX);
}

#[test]
fn property_streaming_does_not_require_unbounded_history() {
    let limits = QecLimits::default();

    assert!(limits.max_stream_buffer_events < usize::MAX);
}

#[test]
fn property_partitioning_has_bounded_partition_size() {
    let config = QecConfig::production();

    assert!(config.partitioning.max_events_per_partition < u64::MAX);
    assert!(QecLimits::default().max_qubits_per_partition < usize::MAX);
}

// -----------------------------------------------------------------------------
// Cancellation properties
// -----------------------------------------------------------------------------

#[test]
fn property_cancellation_is_supported() {
    let (source, token) = CancellationSource::new_pair();

    assert!(token.check().is_ok());

    assert!(source.cancel());

    assert!(token.is_cancelled());
    assert!(token.check().is_err());
}

#[test]
fn property_cancellation_is_idempotent() {
    let (source, token) = CancellationSource::new_pair();

    assert!(source.cancel());
    let generation = token.generation();

    assert!(!source.cancel(), "a second cancel reports no change");

    assert!(token.is_cancelled());
    assert_eq!(
        token.generation(),
        generation,
        "a second cancel changes nothing"
    );
}

#[test]
fn property_fresh_token_is_not_cancelled() {
    assert!(!CancellationToken::new().is_cancelled());
}

// -----------------------------------------------------------------------------
// Version properties
// -----------------------------------------------------------------------------

#[test]
fn property_version_is_present() {
    assert!(!api_version().is_empty());
    assert_eq!(api_version(), QEC_API_VERSION);
    assert_ne!(Version::current(), Version::zero());
}

#[test]
fn property_version_is_deterministic() {
    assert_eq!(Version::current(), Version::current());
    assert_eq!(Version::current().packed(), Version::current().packed());
}

// -----------------------------------------------------------------------------
// Extreme-input properties
// -----------------------------------------------------------------------------

#[test]
fn property_extreme_distances_never_panic() {
    for distance in [0, 1, 2, 4, usize::MAX / 2, usize::MAX - 1, usize::MAX] {
        let result = assert_no_panic(|| SurfaceCode::new(distance));

        assert!(result.is_err(), "distance {distance} is rejected");
    }
}

#[test]
fn property_extreme_round_counts_never_panic() {
    let manager = ResourceManager::new(QecLimits::default()).expect("valid limits");

    let result = assert_no_panic(|| manager.record_measurement_rounds(usize::MAX));

    assert!(result.is_err());
}

#[test]
fn property_extreme_event_counts_never_panic() {
    let manager = ResourceManager::new(QecLimits::default()).expect("valid limits");

    let result = assert_no_panic(|| manager.record_syndrome_events(u64::MAX));

    assert!(result.is_err());
}

#[test]
fn property_random_bounded_configurations_remain_safe() {
    let mut rng = PropertyRng::new(TEST_SEED ^ 0xC0F6);

    for _ in 0..MAX_GENERATED_CASES {
        let distance = rng.next_usize(32);

        let result = assert_no_panic(|| SurfaceCode::new(distance));

        assert_eq!(
            result.is_ok(),
            distance >= MIN_DISTANCE && distance % 2 == 1,
            "distance {distance}"
        );
    }
}

// -----------------------------------------------------------------------------
// Global invariants
// -----------------------------------------------------------------------------

#[test]
fn property_qec_global_invariants() {
    assert!(super::super::self_check().is_ok());
    assert!(QecConfig::production().validate().is_ok());
    assert!(code(MIN_DISTANCE).validate().is_ok());
}

#[test]
fn property_regression_guard_no_unbounded_test_generation() {
    const { assert!(MAX_GENERATED_CASES <= 4_096) };
    const { assert!(MAX_PROPERTY_DISTANCE <= 25) };
}
