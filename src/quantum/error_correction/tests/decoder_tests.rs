//! Production-grade tests for the Zamani quantum error-correction decoder.
//!
//! These tests intentionally exercise the public decoder contract rather than
//! implementation details. They verify:
//!
//! - construction and configuration;
//! - deterministic behaviour;
//! - trivial and non-trivial syndromes;
//! - correct and incorrect corrections;
//! - malformed input handling;
//! - decoder registration;
//! - decode metadata;
//! - repeated decoding;
//! - absence of panic-based validation.
//!
//! The suite is deliberately conservative: a decoder must never be considered
//! correct merely because it returns a result. The returned correction must
//! also explain the syndrome it was given.
//!
//! NOTE:
//! Keep this file aligned with the public API exposed by
//! `crate::quantum::error_correction::decoder` and
//! `crate::quantum::error_correction::surface_coder`.

use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::quantum::error_correction::decoder::{Decoder, DecoderRegistry, IdentityDecoder};
use crate::quantum::error_correction::decoder_result::{Correction, DecodeResult, DecoderId};
use crate::quantum::error_correction::noise::PauliError;
use crate::quantum::error_correction::stabilizer::{Pauli, PauliString, QubitIndex, Syndrome};
use crate::quantum::error_correction::surface_code::SurfaceCode;
use crate::quantum::error_correction::surface_coder::{
    DecoderError, SurfaceCodeDecoder, SurfaceCodeDecoderError, SURFACE_CODE_DECODER_ID,
};

// ============================================================================
// Test helpers
// ============================================================================

/// The smallest production-valid surface code.
fn code() -> SurfaceCode {
    SurfaceCode::new(3).expect("distance 3 must be a valid surface code")
}

/// Creates a decoder for the distance-3 code.
fn decoder() -> SurfaceCodeDecoder {
    SurfaceCodeDecoder::new(code()).expect("valid surface code must construct a decoder")
}

/// Creates a trivial syndrome: no stabilizer reports a violation.
fn trivial_syndrome() -> Syndrome {
    Syndrome::new(vec![false; code().num_stabilizers()])
}

/// Creates the syndrome of one physical X error on data qubit 0.
///
/// Deriving it from a real error keeps the syndrome consistent with the
/// code, so the decoder must find a correction for it.
fn single_error_syndrome() -> Syndrome {
    let code = code();

    let mut error = PauliString::identity(code.num_data_qubits());
    error
        .set_pauli(QubitIndex(0), Pauli::X)
        .expect("qubit zero is inside the code");

    code.stabilizer_group()
        .expect("valid code has stabilizers")
        .syndrome(&error)
        .expect("a full-width error has a syndrome")
}

/// Decodes through the plain surface-code entry point.
fn decode(decoder: &SurfaceCodeDecoder, syndrome: &Syndrome) -> DecodeResult {
    decoder
        .decode_surface(syndrome)
        .expect("a valid syndrome must decode")
}

/// Assert that an operation does not panic.
///
/// Production QEC receives data that may ultimately originate from external
/// hardware, files, network services, simulations, or untrusted integrations.
fn assert_no_panic<T, F>(operation: F) -> T
where
    F: FnOnce() -> T,
{
    catch_unwind(AssertUnwindSafe(operation)).expect("decoder API must not panic")
}

// ============================================================================
// Construction
// ============================================================================

#[test]
fn decoder_constructs_with_valid_configuration() {
    assert!(
        SurfaceCodeDecoder::new(code()).is_ok(),
        "valid surface-code configuration must construct a decoder"
    );
}

#[test]
fn decoder_rejects_invalid_distance() {
    assert!(
        SurfaceCode::new(0).is_err(),
        "distance zero must never produce a valid QEC configuration"
    );
}

#[test]
fn decoder_rejects_even_distance() {
    assert!(
        SurfaceCode::new(4).is_err(),
        "surface-code distance must satisfy the implementation's distance invariant"
    );
}

#[test]
fn decoder_configuration_is_deterministic() {
    assert_eq!(decoder().config(), decoder().config());
    assert_eq!(decoder().num_qubits(), decoder().num_qubits());
}

// ============================================================================
// Trivial syndrome
// ============================================================================

#[test]
fn trivial_syndrome_is_accepted() {
    let decoder = decoder();
    let syndrome = trivial_syndrome();

    let result = assert_no_panic(|| decoder.decode_surface(&syndrome));

    assert!(result.is_ok(), "a trivial syndrome should be decodable");
}

#[test]
fn trivial_syndrome_requires_no_nontrivial_correction() {
    let result = decode(&decoder(), &trivial_syndrome());

    assert!(
        result.is_identity_correction(),
        "trivial syndrome should produce an identity/no-op correction"
    );

    assert!(result.is_trivial());
}

// ============================================================================
// Non-trivial syndrome
// ============================================================================

#[test]
fn nontrivial_syndrome_is_decodable() {
    let decoder = decoder();
    let syndrome = single_error_syndrome();

    assert!(!syndrome.is_trivial(), "one X error must trigger a check");

    let result = assert_no_panic(|| decoder.decode_surface(&syndrome));

    assert!(
        result.is_ok(),
        "valid non-trivial syndrome must be handled without failure"
    );
}

#[test]
fn nontrivial_syndrome_does_not_produce_identity_without_justification() {
    let syndrome = single_error_syndrome();

    let result = decode(&decoder(), &syndrome);

    assert!(result.is_success());

    assert!(
        !result.is_identity_correction(),
        "a violated check cannot be explained by doing nothing"
    );

    // The correction must reproduce exactly the syndrome it was given.
    let explained = code()
        .stabilizer_group()
        .expect("valid code has stabilizers")
        .syndrome(result.correction().operator())
        .expect("the correction spans the code");

    assert_eq!(explained, syndrome);
}

// ============================================================================
// Determinism
// ============================================================================

#[test]
fn decoding_is_deterministic() {
    let decoder = decoder();
    let syndrome = single_error_syndrome();

    let first = decode(&decoder, &syndrome);
    let second = decode(&decoder, &syndrome);

    assert_eq!(
        first.correction(),
        second.correction(),
        "identical decoder inputs must produce identical corrections"
    );
}

#[test]
fn repeated_decoding_does_not_mutate_semantic_result() {
    let decoder = decoder();
    let syndrome = single_error_syndrome();

    let first = decode(&decoder, &syndrome);

    for _ in 0..100 {
        let current = decode(&decoder, &syndrome);

        assert_eq!(
            first.correction(),
            current.correction(),
            "repeated decoding must remain deterministic"
        );
    }
}

// ============================================================================
// Correction validation
// ============================================================================

#[test]
fn identity_correction_is_valid() {
    let correction = Correction::identity(9);

    assert!(
        correction.is_identity(),
        "identity correction must report itself as identity"
    );

    assert_eq!(correction.weight(), 0);
    assert_eq!(correction.num_qubits(), 9);
}

#[test]
fn valid_single_qubit_correction_is_accepted() {
    let mut operator = PauliString::identity(9);
    operator
        .set_pauli(QubitIndex(0), Pauli::X)
        .expect("qubit zero must be valid for the test fixture");

    let correction = Correction::new(operator);

    assert!(!correction.is_identity());
    assert_eq!(correction.weight(), 1);
}

#[test]
fn correction_rejects_invalid_qubit_index() {
    let mut operator = PauliString::identity(9);

    assert!(
        operator
            .set_pauli(QubitIndex(usize::MAX), Pauli::X)
            .is_err(),
        "invalid qubit indices must be rejected"
    );

    assert!(operator.is_identity(), "a rejected write leaves no trace");
}

#[test]
fn pauli_identity_is_not_a_physical_error() {
    assert!(
        PauliError::I.is_identity() && !PauliError::I.is_non_identity(),
        "I must represent absence of a Pauli error"
    );
}

#[test]
fn pauli_x_is_a_physical_error() {
    assert!(
        PauliError::X.is_non_identity(),
        "X must be classified as an error"
    );
}

#[test]
fn pauli_y_is_a_physical_error() {
    assert!(
        PauliError::Y.is_non_identity(),
        "Y must be classified as an error"
    );
}

#[test]
fn pauli_z_is_a_physical_error() {
    assert!(
        PauliError::Z.is_non_identity(),
        "Z must be classified as an error"
    );
}

// ============================================================================
// Error handling
// ============================================================================

#[test]
fn malformed_syndrome_returns_error_instead_of_panicking() {
    let decoder = decoder();

    for length in [0usize, 1, code().num_stabilizers() + 1, 1_000_001] {
        let malformed = Syndrome::new(vec![true; length]);

        let result = assert_no_panic(|| decoder.decode_surface(&malformed));

        assert!(
            result.is_err(),
            "a syndrome of length {length} does not fit the code and must be rejected"
        );
    }
}

#[test]
fn decoder_errors_are_structured() {
    let result = decoder().decode_surface(&Syndrome::new(vec![true]));

    let expected = code().num_stabilizers();

    assert!(
        matches!(
            result,
            Err(SurfaceCodeDecoderError::Decoder(
                DecoderError::SyndromeLengthMismatch { expected: e, actual: 1 }
            )) if e == expected
        ),
        "a malformed syndrome must be reported as a structured length error, got {result:?}"
    );
}

// ============================================================================
// Decode metadata
// ============================================================================

#[test]
fn statistics_start_empty() {
    let result = decode(&decoder(), &trivial_syndrome());

    assert_eq!(result.correction_weight(), 0);
    assert_eq!(result.decoder(), SURFACE_CODE_DECODER_ID);
}

#[test]
fn successful_decode_updates_statistics() {
    let result = decode(&decoder(), &single_error_syndrome());

    assert!(result.is_success());
    assert!(result.correction_weight() > 0);
    assert_eq!(result.syndrome(), &single_error_syndrome());
}

#[test]
fn repeated_decodes_update_statistics_monotonically() {
    let decoder = decoder();

    let trivial = decode(&decoder, &trivial_syndrome());
    let nontrivial = decode(&decoder, &single_error_syndrome());

    assert!(nontrivial.correction_weight() > trivial.correction_weight());
}

// ============================================================================
// Decoder registry
// ============================================================================

fn identity_decoder(id: usize) -> Box<dyn Decoder> {
    Box::new(IdentityDecoder::new(DecoderId::new(id), 9).expect("identity decoder must construct"))
}

#[test]
fn decoder_registry_can_be_created() {
    let registry = DecoderRegistry::new();

    assert!(registry.is_empty());
    assert_eq!(registry.len(), 0);
}

#[test]
fn decoder_registry_accepts_unique_decoder() {
    let mut registry = DecoderRegistry::new();

    registry
        .register(identity_decoder(7))
        .expect("a unique decoder must register");

    assert_eq!(registry.len(), 1);
    assert!(registry.get(DecoderId::new(7)).is_some());
    assert!(registry.get(DecoderId::new(8)).is_none());
}

#[test]
fn decoder_registry_rejects_duplicate_decoder_name() {
    let mut registry = DecoderRegistry::new();

    registry
        .register(identity_decoder(7))
        .expect("first registration must succeed");

    assert!(
        registry.register(identity_decoder(7)).is_err(),
        "a second decoder with the same identity must be rejected"
    );

    assert_eq!(registry.len(), 1);
}

#[test]
fn decoder_registry_lookup_is_deterministic() {
    let mut first = DecoderRegistry::new();
    let mut second = DecoderRegistry::new();

    for id in [9, 2, 5] {
        first.register(identity_decoder(id)).expect("unique id");
    }

    for id in [5, 9, 2] {
        second.register(identity_decoder(id)).expect("unique id");
    }

    assert_eq!(
        first.ids(),
        second.ids(),
        "order of registration must not matter"
    );
}

// ============================================================================
// Decode results
// ============================================================================

#[test]
fn decoder_result_can_represent_success() {
    let result = DecodeResult::new(
        DecoderId::new(1),
        trivial_syndrome(),
        Correction::identity(9),
    );

    assert!(result.is_success());
    assert!(!result.is_cancelled());
}

#[test]
fn decoder_result_can_represent_failure() {
    let result = decoder().decode_surface(&Syndrome::new(Vec::new()));

    assert!(
        result.is_err(),
        "an empty syndrome cannot belong to the code"
    );
}

// ============================================================================
// Robustness
// ============================================================================

#[test]
fn decoder_does_not_panic_for_empty_syndrome() {
    let decoder = decoder();

    let result = assert_no_panic(|| decoder.decode_surface(&Syndrome::new(Vec::new())));

    assert!(result.is_err());
}

#[test]
fn decoder_does_not_panic_for_repeated_empty_syndromes() {
    let decoder = decoder();

    for _ in 0..100 {
        let result = assert_no_panic(|| decoder.decode_surface(&trivial_syndrome()));

        assert!(result.is_ok());
    }
}

#[test]
fn decoder_does_not_panic_when_constructing_invalid_configuration() {
    for distance in [0usize, 1, 2, 4, 6, usize::MAX] {
        let result = assert_no_panic(|| SurfaceCode::new(distance));

        assert!(result.is_err(), "distance {distance} must be rejected");
    }
}

#[test]
fn decoder_distance_three_remains_supported() {
    let decoder = decoder();

    assert_eq!(decoder.num_qubits(), 9);

    assert!(decoder.decode_surface(&single_error_syndrome()).is_ok());
}

#[test]
fn decoder_has_no_hidden_randomness() {
    let syndrome = single_error_syndrome();

    let results: Vec<_> = (0..8)
        .map(|_| decode(&decoder(), &syndrome).correction().clone())
        .collect();

    assert!(results.windows(2).all(|pair| pair[0] == pair[1]));
}
