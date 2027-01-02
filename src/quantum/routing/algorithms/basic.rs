//! Zamani Quantum Routing — Basic Deterministic Router
//!
//! This module implements Zamani's production baseline routing algorithm.
//!
//! # Responsibility
//!
//! `BasicRouter` performs conservative, deterministic, topology-aware routing
//! of logical quantum interactions onto physical hardware connectivity.
//!
//! It is intentionally a baseline algorithm rather than a global optimizer.
//! Its primary purposes are:
//!
//! - correctness;
//! - determinism;
//! - predictable behavior;
//! - small implementation surface;
//! - a reliable fallback for more advanced routers;
//! - a reference implementation against which heuristic routers can be tested.
//!
//! # Algorithm
//!
//! For every operation in the routing front layer:
//!
//! 1. determine the physical locations of its logical operands;
//! 2. check whether the operation is currently executable;
//! 3. if executable, emit it;
//! 4. otherwise generate legal adjacent movement candidates;
//! 5. choose the deterministic minimum-cost candidate;
//! 6. apply the movement to the mapping;
//! 7. emit the routing operation;
//! 8. repeat until the operation becomes executable;
//! 9. emit the original logical operation;
//! 10. continue with the next operation.
//!
//! This implementation never modifies the caller's input circuit or mapping.
//!
//! # Important architectural boundary
//!
//! This module does NOT:
//!
//! - parse Zamani source;
//! - parse OpenQASM;
//! - manipulate compiler-specific `IrInstruction` values;
//! - know about a particular quantum vendor;
//! - synthesize pulses;
//! - schedule operations;
//! - perform general gate decomposition;
//! - perform circuit optimization;
//! - perform QEC decoding;
//! - communicate with hardware;
//! - assume that a physical SWAP is a native hardware gate.
//!
//! A [`RoutingOperation::Swap`] represents a routing state permutation. Hardware
//! lowering is a later compiler/backend responsibility.
//!
//! # Determinism
//!
//! Given identical:
//!
//! - routing input;
//! - topology;
//! - initial mapping;
//! - cost model;
//! - configuration;
//!
//! this implementation produces identical routing decisions.
//!
//! Candidate ordering is canonicalized using physical qubit identifiers and
//! stable operation indices. No hash-map iteration order is used to make a
//! routing decision.
//!
//! # Rust compatibility
//!
//! This module targets Rust 1.97.1.
//!
//! It requires no nightly features and contains no `unsafe` code.
//!
//! # Integration
//!
//! This file depends only on the stable routing contracts:
//!
//! ```text
//! types.rs
//! errors.rs
//! topology.rs
//! mapping.rs
//! cost.rs
//! config.rs
//! result.rs
//! path.rs
//! candidates.rs
//! moves/swap.rs
//! ```
//!
//! It does NOT depend on:
//!
//! ```text
//! lookahead.rs
//! sabre.rs
//! noise_aware.rs
//! dynamic.rs
//! router.rs
//! transpiler.rs
//! hardware/
//! compiler/
//! frontend/
//! ```
//!
//! Consequently, those later modules can be implemented without requiring a
//! change to this file.

// =============================================================================
// Imports from the frozen routing contracts
// =============================================================================

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::Instant;

use crate::quantum::routing::config::{RoutingAlgorithm, RoutingConfig, VerificationLevel};
use crate::quantum::routing::errors::RoutingError;
use crate::quantum::routing::mapping::QubitMapping;
use crate::quantum::routing::result::{
    ReproducibilityMetadata, RoutingInput, RoutingMetrics, RoutingResult, VerificationSummary,
};
use crate::quantum::routing::topology::Topology;
use crate::quantum::routing::types::{
    PhysicalQubitId, QuantumOperation, RouteDisposition, RoutingMove, RoutingOperation, RoutingSeed,
};
use crate::quantum::routing::verification::RoutingVerifier;

/// Version of the basic routing implementation recorded in results.
pub const BASIC_ALGORITHM_VERSION: &str = "1.0.0";

// =============================================================================
// Public algorithm
// =============================================================================

/// Deterministic greedy routing algorithm.
///
/// `BasicRouter` is intentionally conservative:
///
/// - it never speculates across multiple future gates;
/// - it never mutates the caller's state;
/// - it only performs topology-legal movement;
/// - it orders candidates by a fixed, documented lexicographic rule;
/// - it has explicit iteration and resource limits.
///
/// It is suitable as:
///
/// - the default correctness baseline;
/// - a deterministic fallback;
/// - a reference implementation for testing SABRE/lookahead;
/// - a simple router for small circuits;
/// - a debugging router.
///
/// It should not be expected to achieve the minimum possible SWAP count for
/// arbitrary circuits.
#[derive(Debug, Clone, Default)]
pub struct BasicRouter;

impl BasicRouter {
    /// Creates a deterministic basic router.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Routes a complete circuit.
    ///
    /// The input is treated as immutable. A private working mapping is created
    /// and all routing operations are accumulated into a new result.
    ///
    /// No externally visible state is modified if routing fails.
    ///
    /// # Errors
    ///
    /// Returns a [`RoutingError`] when `validate_input`, `validate_mapping`, `checked_increment` or `validate_operation` fails.
    #[allow(
        clippy::too_many_lines,
        reason = "one sequential algorithm; splitting it would scatter the steps"
    )]
    pub fn route(&self, input: &RoutingInput<'_>) -> Result<RoutingResult, RoutingError> {
        let started = Instant::now();

        validate_input(input)?;

        let mut mapping = input.initial_mapping.clone();
        validate_mapping(&mapping, input.topology)?;

        let initial_mapping = mapping.clone();

        let mut operations = Vec::with_capacity(input.operations.len());
        let mut metrics = RoutingMetrics::new(mapping.len(), input.topology.qubit_count());

        let max_iterations = effective_iteration_limit(input.config);
        let mut total_iterations = 0usize;

        for operation in input.operations {
            metrics.original_operations =
                checked_increment(metrics.original_operations, "original operation count")?;

            validate_operation(operation, input.topology, &mapping)?;

            if operation.is_zero_qubit() || operation.is_single_qubit() {
                metrics.original_single_qubit_operations = checked_increment(
                    metrics.original_single_qubit_operations,
                    "single-qubit operation count",
                )?;

                operations.push(routed_gate(operation, &mapping)?);
                continue;
            }

            metrics.original_two_qubit_operations = checked_increment(
                metrics.original_two_qubit_operations,
                "two-qubit operation count",
            )?;

            let mut iterations = 0usize;

            while !is_executable(operation, input.topology, &mapping)? {
                iterations = checked_increment(iterations, "basic-router iteration count")?;

                if iterations > max_iterations {
                    return Err(RoutingError::iteration_limit_exceeded(max_iterations));
                }

                if !input.config.allow_swap {
                    return Err(RoutingError::unsupported_movement(
                        "SWAP insertion is disabled by the routing configuration",
                    ));
                }

                if let Some(max_swaps) = input.config.limits.max_swaps {
                    if metrics.inserted_swaps >= max_swaps {
                        return Err(RoutingError::swap_limit_exceeded(max_swaps));
                    }
                }

                let candidates = generate_candidates(operation, input.topology, &mapping)?;

                metrics.candidate_evaluations = metrics
                    .candidate_evaluations
                    .saturating_add(candidates.len());

                let candidate = choose_candidate(&candidates)?;

                apply_candidate(&candidate, input.topology, &mut mapping)?;

                operations.push(RoutingOperation::Move(RoutingMove::Swap {
                    a: candidate.a,
                    b: candidate.b,
                }));

                metrics.inserted_swaps =
                    checked_increment(metrics.inserted_swaps, "inserted SWAP count")?;

                metrics.inserted_moves =
                    checked_increment(metrics.inserted_moves, "routing operation count")?;
            }

            total_iterations = total_iterations.saturating_add(iterations);

            operations.push(routed_gate(operation, &mapping)?);

            metrics.routed_two_qubit_operations =
                checked_increment(metrics.routed_two_qubit_operations, "routed gate count")?;
        }

        validate_mapping(&mapping, input.topology)?;

        metrics.final_operations = operations.len();
        metrics.final_gate_operations = operations
            .iter()
            .filter(|operation| operation.is_gate())
            .count();
        metrics.physical_two_qubit_operations = metrics.routed_two_qubit_operations;
        metrics.routing_iterations = total_iterations;

        metrics.routing_overhead_operations = metrics
            .final_operations
            .checked_sub(metrics.original_operations)
            .ok_or_else(|| {
                RoutingError::internal_invariant(
                    "final operation count is smaller than original operation count",
                )
            })?;

        metrics.routing_depth = metrics.inserted_swaps;
        metrics.routing_two_qubit_depth = metrics.inserted_swaps;
        metrics.final_depth = metrics.original_depth.saturating_add(metrics.routing_depth);
        metrics.final_two_qubit_depth = metrics
            .original_two_qubit_depth
            .saturating_add(metrics.routing_two_qubit_depth);
        metrics.total_duration = started.elapsed();
        metrics.routing_duration = metrics.total_duration;

        let disposition = if metrics.inserted_swaps == 0 {
            RouteDisposition::AlreadyExecutable
        } else {
            RouteDisposition::Routed
        };

        let mut reproducibility = if input.config.deterministic {
            ReproducibilityMetadata::deterministic()
        } else {
            ReproducibilityMetadata::nondeterministic()
        };

        if let Some(seed) = input.config.seed {
            reproducibility = reproducibility.with_seed(RoutingSeed::new(seed));
        }

        reproducibility = reproducibility.with_algorithm_version(BASIC_ALGORITHM_VERSION);

        let mut result = RoutingResult::new(
            disposition,
            RoutingAlgorithm::Basic,
            input.config.layout.clone(),
            input.config.objective.clone(),
            input.config.mode,
            initial_mapping.snapshot(),
            mapping.snapshot(),
            operations,
            metrics,
            VerificationSummary::not_requested(),
            reproducibility,
        );

        if input.config.verify_output {
            let interactions: Vec<_> = input
                .operations
                .iter()
                .map(QuantumOperation::interaction)
                .collect();

            let level = if input.config.verification.enabled() {
                input.config.verification
            } else {
                VerificationLevel::Standard
            };

            let report = RoutingVerifier::new().verify_result(
                &result,
                input.topology,
                &interactions,
                level,
            )?;

            result.verification = report.summary();
        }

        Ok(result)
    }

    /// Routes a circuit with an explicitly supplied initial mapping.
    ///
    /// This convenience method does not own or mutate the supplied mapping.
    ///
    /// # Errors
    ///
    /// Returns a [`RoutingError`] when the input violates this function's preconditions.
    pub fn route_with_mapping(
        &self,
        operations: &[QuantumOperation],
        topology: &Topology,
        mapping: &QubitMapping,
        config: &RoutingConfig,
    ) -> Result<RoutingResult, RoutingError> {
        let input = RoutingInput::new(operations, topology, mapping, config)?;

        self.route(&input)
    }

    /// Returns the name of this algorithm.
    ///
    /// This is used by the algorithm registry and reproducibility metadata.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        "basic"
    }
}

// =============================================================================
// Input validation
// =============================================================================

/// Validates every invariant required by the basic router.
///
/// This validation intentionally happens before any routing mutation so that
/// invalid input cannot result in a partially constructed output.
fn validate_input(input: &RoutingInput<'_>) -> Result<(), RoutingError> {
    if input.topology.qubit_count() == 0 {
        return Err(RoutingError::empty_topology());
    }

    input.topology.validate()?;

    validate_mapping(input.initial_mapping, input.topology)?;

    if input.initial_mapping.len() > input.topology.qubit_count() {
        return Err(RoutingError::insufficient_physical_qubits(
            input.initial_mapping.len(),
            input.topology.qubit_count(),
        ));
    }

    for (index, operation) in input.operations.iter().enumerate() {
        validate_operation(operation, input.topology, input.initial_mapping)
            .map_err(|error| error.with_operation_index(index))?;
    }

    Ok(())
}

/// Validates the mapping invariants and that every mapped physical qubit
/// exists in the topology.
fn validate_mapping(mapping: &QubitMapping, topology: &Topology) -> Result<(), RoutingError> {
    mapping.validate_with(|physical| topology.contains(physical))?;

    Ok(())
}

/// Validates one logical operation against the mapping and topology.
///
/// This does not require the operation to currently be executable. A
/// non-adjacent two-qubit operation is precisely the case that routing is
/// supposed to repair.
fn validate_operation(
    operation: &QuantumOperation,
    topology: &Topology,
    mapping: &QubitMapping,
) -> Result<(), RoutingError> {
    if operation.is_zero_qubit() || operation.is_single_qubit() {
        for logical in operation.logical_operands() {
            if !mapping.contains_logical(*logical) {
                return Err(RoutingError::unknown_logical_qubit(logical.to_string()));
            }
        }

        return Ok(());
    }

    let arity = operation.arity();

    if arity != 2 {
        return Err(RoutingError::unsupported_arity(operation.name(), arity));
    }

    let operands = operation.logical_operands();

    let logical_a = operands[0];
    let logical_b = operands[1];

    if logical_a == logical_b {
        return Err(RoutingError::invalid_operation(
            operation.name(),
            "a two-qubit operation cannot use the same logical qubit twice",
        ));
    }

    let physical_a = mapping
        .physical_of(logical_a)
        .ok_or_else(|| RoutingError::unknown_logical_qubit(logical_a.to_string()))?;

    let physical_b = mapping
        .physical_of(logical_b)
        .ok_or_else(|| RoutingError::unknown_logical_qubit(logical_b.to_string()))?;

    if !topology.contains(physical_a) {
        return Err(RoutingError::unknown_physical_qubit(physical_a.index()));
    }

    if !topology.contains(physical_b) {
        return Err(RoutingError::unknown_physical_qubit(physical_b.index()));
    }

    if movement_distance(topology, physical_a, physical_b).is_none() {
        return Err(RoutingError::no_routing_path(
            physical_a.index(),
            physical_b.index(),
        ));
    }

    Ok(())
}

// =============================================================================
// Executability
// =============================================================================

/// Determines whether an operation can execute under the current mapping.
///
/// Importantly, physical adjacency is not sufficient. Gate-specific topology
/// legality is checked as well, allowing the same topology to distinguish
/// between operations such as directional CX and symmetric CZ.
fn is_executable(
    operation: &QuantumOperation,
    topology: &Topology,
    mapping: &QubitMapping,
) -> Result<bool, RoutingError> {
    if operation.arity() <= 1 {
        return Ok(true);
    }

    if operation.arity() != 2 {
        return Err(RoutingError::unsupported_arity(
            operation.name(),
            operation.arity(),
        ));
    }

    let (physical_a, physical_b) = physical_pair(operation, mapping)?;

    Ok(topology.supports_gate(operation.name(), physical_a, physical_b))
}

/// Returns the current physical locations of a two-qubit operation.
fn physical_pair(
    operation: &QuantumOperation,
    mapping: &QubitMapping,
) -> Result<(PhysicalQubitId, PhysicalQubitId), RoutingError> {
    let operands = operation.logical_operands();

    let logical_a = *operands.first().ok_or_else(|| {
        RoutingError::internal_invariant("two-qubit operation has no first operand")
    })?;

    let logical_b = *operands.get(1).ok_or_else(|| {
        RoutingError::internal_invariant("two-qubit operation has no second operand")
    })?;

    let physical_a = mapping
        .physical_of(logical_a)
        .ok_or_else(|| RoutingError::unknown_logical_qubit(logical_a.to_string()))?;

    let physical_b = mapping
        .physical_of(logical_b)
        .ok_or_else(|| RoutingError::unknown_logical_qubit(logical_b.to_string()))?;

    Ok((physical_a, physical_b))
}

/// Builds the routed form of a logical gate under the current mapping.
fn routed_gate(
    operation: &QuantumOperation,
    mapping: &QubitMapping,
) -> Result<RoutingOperation, RoutingError> {
    let mut operands = Vec::with_capacity(operation.arity());

    for logical in operation.logical_operands() {
        let physical = mapping
            .physical_of(*logical)
            .ok_or_else(|| RoutingError::unknown_logical_qubit(logical.to_string()))?;

        operands.push(physical);
    }

    Ok(RoutingOperation::Gate {
        gate: operation.gate().clone(),
        operands,
        logical_operands: operation.logical_operands().to_vec(),
    })
}

// =============================================================================
// Candidate generation
// =============================================================================

/// One SWAP the greedy router may insert, with its effect on the blocked
/// interaction.
#[derive(Debug, Clone, PartialEq, Eq)]
struct GreedySwapCandidate {
    /// Smaller physical endpoint.
    a: PhysicalQubitId,

    /// Larger physical endpoint.
    b: PhysicalQubitId,

    /// Movement distance between the operands before the SWAP.
    distance_before: usize,

    /// Movement distance between the operands after the SWAP.
    distance_after: usize,

    /// `distance_before - distance_after`, saturating at zero.
    improvement: usize,
}

/// Generates all currently legal SWAP candidates relevant to the blocked
/// two-qubit interaction.
///
/// The basic algorithm deliberately limits candidates to edges incident to
/// either operand. A SWAP elsewhere cannot change the distance between the two
/// operands and therefore cannot help route the currently blocked operation.
fn generate_candidates(
    operation: &QuantumOperation,
    topology: &Topology,
    mapping: &QubitMapping,
) -> Result<Vec<GreedySwapCandidate>, RoutingError> {
    if operation.arity() != 2 {
        return Err(RoutingError::unsupported_arity(
            operation.name(),
            operation.arity(),
        ));
    }

    let (physical_a, physical_b) = physical_pair(operation, mapping)?;

    let mut candidates = Vec::new();
    let mut seen = BTreeSet::new();

    add_incident_candidates(physical_a, physical_b, topology, &mut candidates, &mut seen)?;
    add_incident_candidates(physical_b, physical_a, topology, &mut candidates, &mut seen)?;

    if candidates.is_empty() {
        return Err(RoutingError::no_candidate());
    }

    candidates.sort_by(compare_candidates);

    Ok(candidates)
}

/// Adds legal SWAPs incident to one physical operand.
fn add_incident_candidates(
    operand: PhysicalQubitId,
    other_operand: PhysicalQubitId,
    topology: &Topology,
    output: &mut Vec<GreedySwapCandidate>,
    seen: &mut BTreeSet<(PhysicalQubitId, PhysicalQubitId)>,
) -> Result<(), RoutingError> {
    let neighbours = topology.undirected_neighbors(operand);

    let distance_before = movement_distance(topology, operand, other_operand)
        .ok_or_else(|| RoutingError::no_routing_path(operand.index(), other_operand.index()))?;

    for neighbour in neighbours {
        if neighbour == other_operand {
            continue;
        }

        let edge = canonical_edge(operand, neighbour);

        if !seen.insert(edge) {
            continue;
        }

        if !swap_allowed(topology, edge.0, edge.1) {
            continue;
        }

        // A physical location with no logical qubit is a valid routing target.
        // Therefore the candidate does not require both endpoints to be
        // occupied.
        //
        // After the exchange, the routed operand occupies `neighbour` while
        // the other operand stays where it is.
        let distance_after =
            movement_distance(topology, neighbour, other_operand).ok_or_else(|| {
                RoutingError::no_routing_path(neighbour.index(), other_operand.index())
            })?;

        let improvement = distance_before.saturating_sub(distance_after);

        output.push(GreedySwapCandidate {
            a: edge.0,
            b: edge.1,
            distance_before,
            distance_after,
            improvement,
        });
    }

    Ok(())
}

/// Shortest movement distance between two physical qubits.
///
/// SWAP movement can use a coupling in either direction, so the search treats
/// every available coupling as undirected and skips unavailable qubits.
fn movement_distance(
    topology: &Topology,
    from: PhysicalQubitId,
    to: PhysicalQubitId,
) -> Option<usize> {
    if from == to {
        return Some(0);
    }

    let mut distances = BTreeMap::new();
    let mut queue = VecDeque::new();

    distances.insert(from, 0usize);
    queue.push_back(from);

    while let Some(current) = queue.pop_front() {
        let distance = distances[&current];

        for neighbour in topology.undirected_neighbors(current) {
            if distances.contains_key(&neighbour) {
                continue;
            }

            if !topology.is_available(neighbour) || !swap_allowed(topology, current, neighbour) {
                continue;
            }

            let next = distance.checked_add(1)?;

            if neighbour == to {
                return Some(next);
            }

            distances.insert(neighbour, next);
            queue.push_back(neighbour);
        }
    }

    None
}

/// Returns whether a routing SWAP may use the coupling between `a` and `b`.
///
/// A SWAP is symmetric, so either direction of a directed coupling suffices,
/// unless the target explicitly marks `swap` unsupported on that pair.
fn swap_allowed(topology: &Topology, a: PhysicalQubitId, b: PhysicalQubitId) -> bool {
    topology.supports_gate("swap", a, b) || topology.supports_gate("swap", b, a)
}

// =============================================================================
// Candidate selection
// =============================================================================

/// Selects the best candidate.
///
/// The baseline router uses a lexicographic objective:
///
/// 1. maximize distance improvement;
/// 2. minimize resulting distance;
/// 3. canonical physical endpoint order.
///
/// Every candidate is exactly one SWAP, so the configured objective cannot
/// distinguish them; the explicit endpoint tie-break guarantees deterministic
/// behavior.
fn choose_candidate(
    candidates: &[GreedySwapCandidate],
) -> Result<GreedySwapCandidate, RoutingError> {
    candidates
        .iter()
        .min_by(|left, right| compare_candidates(left, right))
        .cloned()
        .ok_or_else(RoutingError::no_candidate)
}

/// Canonical candidate ordering.
///
/// This is deliberately stable and independent of hash-map ordering.
fn compare_candidates(left: &GreedySwapCandidate, right: &GreedySwapCandidate) -> Ordering {
    right
        .improvement
        .cmp(&left.improvement)
        .then_with(|| left.distance_after.cmp(&right.distance_after))
        .then_with(|| left.a.cmp(&right.a))
        .then_with(|| left.b.cmp(&right.b))
}

// =============================================================================
// Mapping mutation
// =============================================================================

/// Applies a selected routing SWAP to the working mapping.
///
/// This operation is intentionally performed through `QubitMapping` rather
/// than by manipulating its internal storage. That keeps mapping invariants
/// centralized in `mapping.rs`.
fn apply_candidate(
    candidate: &GreedySwapCandidate,
    topology: &Topology,
    mapping: &mut QubitMapping,
) -> Result<(), RoutingError> {
    if candidate.a == candidate.b {
        return Err(RoutingError::invalid_operation(
            "swap",
            "a routing SWAP cannot use the same physical qubit twice",
        ));
    }

    if !topology.contains(candidate.a) {
        return Err(RoutingError::unknown_physical_qubit(candidate.a.index()));
    }

    if !topology.contains(candidate.b) {
        return Err(RoutingError::unknown_physical_qubit(candidate.b.index()));
    }

    if !topology.has_connection(candidate.a, candidate.b) {
        return Err(RoutingError::non_adjacent_movement(
            candidate.a.index(),
            candidate.b.index(),
        ));
    }

    if !swap_allowed(topology, candidate.a, candidate.b) {
        return Err(RoutingError::unsupported_movement(format!(
            "SWAP({}, {})",
            candidate.a, candidate.b
        )));
    }

    mapping.swap_physical(candidate.a, candidate.b)?;

    validate_mapping(mapping, topology)?;

    Ok(())
}

// =============================================================================
// Utility
// =============================================================================

/// Produces a canonical undirected edge representation.
///
/// This prevents `(a,b)` and `(b,a)` from being considered different
/// candidates when the physical SWAP is symmetric.
fn canonical_edge(a: PhysicalQubitId, b: PhysicalQubitId) -> (PhysicalQubitId, PhysicalQubitId) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

/// Returns the configured per-operation iteration budget.
///
/// A budget of zero is honored literally: only operations that are already
/// executable can be routed.
const fn effective_iteration_limit(config: &RoutingConfig) -> usize {
    config.limits.max_iterations
}

/// Overflow-safe increment used for metrics and counters.
fn checked_increment(value: usize, counter: &'static str) -> Result<usize, RoutingError> {
    value
        .checked_add(1)
        .ok_or_else(|| RoutingError::internal_invariant(counter))
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantum::routing::errors::RoutingErrorKind;
    use crate::quantum::routing::types::LogicalQubitId;

    // -------------------------------------------------------------------------
    // Test helper
    // -------------------------------------------------------------------------

    fn line_topology() -> Topology {
        Topology::line(3).expect("three-qubit line topology must be valid")
    }

    fn default_config() -> RoutingConfig {
        RoutingConfig::default()
    }

    // -------------------------------------------------------------------------
    // Constructor
    // -------------------------------------------------------------------------

    #[test]
    fn constructor_is_const_and_has_stable_name() {
        let router = BasicRouter::new();

        assert_eq!(router.name(), "basic");
    }

    // -------------------------------------------------------------------------
    // Adjacent interaction
    // -------------------------------------------------------------------------

    #[test]
    fn adjacent_operation_requires_no_swap() {
        let topology = line_topology();

        let mapping = QubitMapping::from_pairs(
            [
                (LogicalQubitId::new(0), PhysicalQubitId::new(0)),
                (LogicalQubitId::new(1), PhysicalQubitId::new(1)),
            ],
            &topology,
        )
        .expect("mapping must be valid");

        let operation =
            QuantumOperation::two_qubit("cx", LogicalQubitId::new(0), LogicalQubitId::new(1))
                .expect("operation must be valid");

        let config = default_config();

        let input = RoutingInput::new(
            std::slice::from_ref(&operation),
            &topology,
            &mapping,
            &config,
        )
        .expect("input must be valid");

        let result = BasicRouter::new()
            .route(&input)
            .expect("adjacent operation must route");

        assert_eq!(result.metrics.inserted_swaps, 0);

        assert_eq!(result.operations.len(), 1);
    }

    // -------------------------------------------------------------------------
    // Non-adjacent interaction
    // -------------------------------------------------------------------------

    #[test]
    fn non_adjacent_operation_inserts_swap() {
        let topology = line_topology();

        let mapping = QubitMapping::from_pairs(
            [
                (LogicalQubitId::new(0), PhysicalQubitId::new(0)),
                (LogicalQubitId::new(1), PhysicalQubitId::new(2)),
            ],
            &topology,
        )
        .expect("mapping must be valid");

        let operation =
            QuantumOperation::two_qubit("cx", LogicalQubitId::new(0), LogicalQubitId::new(1))
                .expect("operation must be valid");

        let config = default_config();

        let input = RoutingInput::new(
            std::slice::from_ref(&operation),
            &topology,
            &mapping,
            &config,
        )
        .expect("input must be valid");

        let result = BasicRouter::new()
            .route(&input)
            .expect("operation must route");

        assert_eq!(result.metrics.inserted_swaps, 1);

        assert!(result.operations.len() >= 2);

        assert!(result
            .layout
            .final_mapping
            .logical_to_physical()
            .iter()
            .all(|(_, physical)| topology.contains(*physical)));
    }

    // -------------------------------------------------------------------------
    // Determinism
    // -------------------------------------------------------------------------

    #[test]
    fn routing_is_deterministic() {
        let topology = Topology::line(5).expect("topology must be valid");

        let mapping = QubitMapping::from_pairs(
            [
                (LogicalQubitId::new(0), PhysicalQubitId::new(0)),
                (LogicalQubitId::new(1), PhysicalQubitId::new(4)),
            ],
            &topology,
        )
        .expect("mapping must be valid");

        let operation =
            QuantumOperation::two_qubit("cx", LogicalQubitId::new(0), LogicalQubitId::new(1))
                .expect("operation must be valid");

        let config = default_config();

        let input = RoutingInput::new(
            std::slice::from_ref(&operation),
            &topology,
            &mapping,
            &config,
        )
        .expect("input must be valid");

        let first = BasicRouter::new()
            .route(&input)
            .expect("first route must succeed");

        let second = BasicRouter::new()
            .route(&input)
            .expect("second route must succeed");

        assert_eq!(first.operations, second.operations);

        assert_eq!(first.layout.final_mapping, second.layout.final_mapping);

        assert_eq!(first.metrics.inserted_swaps, second.metrics.inserted_swaps);
    }

    // -------------------------------------------------------------------------
    // Transactional behavior
    // -------------------------------------------------------------------------

    #[test]
    fn failed_routing_does_not_modify_input_mapping() {
        let topology = line_topology();

        let mapping = QubitMapping::from_pairs(
            [
                (LogicalQubitId::new(0), PhysicalQubitId::new(0)),
                (LogicalQubitId::new(1), PhysicalQubitId::new(2)),
            ],
            &topology,
        )
        .expect("mapping must be valid");

        let original_mapping = mapping.clone();

        let operation =
            QuantumOperation::two_qubit("cx", LogicalQubitId::new(0), LogicalQubitId::new(1))
                .expect("operation must be valid");

        let mut config = default_config();

        config.limits.max_iterations = 0;

        let input = RoutingInput::new(
            std::slice::from_ref(&operation),
            &topology,
            &mapping,
            &config,
        )
        .expect("input construction must succeed");

        let result = BasicRouter::new().route(&input);

        assert!(result.is_err());

        assert_eq!(mapping, original_mapping);
    }

    // -------------------------------------------------------------------------
    // Same logical qubit
    // -------------------------------------------------------------------------

    #[test]
    fn same_qubit_two_operand_operation_is_rejected() {
        let topology = line_topology();

        let mapping = QubitMapping::from_pairs(
            [(LogicalQubitId::new(0), PhysicalQubitId::new(0))],
            &topology,
        )
        .expect("mapping must be valid");

        let operation =
            QuantumOperation::two_qubit("cx", LogicalQubitId::new(0), LogicalQubitId::new(0));

        assert!(operation.is_err());

        let _ = mapping;
    }

    // -------------------------------------------------------------------------
    // Unsupported arity
    // -------------------------------------------------------------------------

    #[test]
    fn basic_router_rejects_unlowered_multi_qubit_operations() {
        let topology = line_topology();

        let mapping = QubitMapping::from_pairs(
            [
                (LogicalQubitId::new(0), PhysicalQubitId::new(0)),
                (LogicalQubitId::new(1), PhysicalQubitId::new(1)),
                (LogicalQubitId::new(2), PhysicalQubitId::new(2)),
            ],
            &topology,
        )
        .expect("mapping must be valid");

        let operation = QuantumOperation::multi_qubit(
            "ccx",
            vec![
                LogicalQubitId::new(0),
                LogicalQubitId::new(1),
                LogicalQubitId::new(2),
            ],
        )
        .expect("operation construction must succeed");

        let config = default_config();

        let input = RoutingInput::new(
            std::slice::from_ref(&operation),
            &topology,
            &mapping,
            &config,
        )
        .expect("input should be structurally valid");

        let error = BasicRouter::new()
            .route(&input)
            .expect_err("basic router must reject unlowered three-qubit operations");

        assert!(matches!(
            error,
            RoutingError {
                kind: RoutingErrorKind::Operation(_),
                ..
            }
        ));
    }

    // -------------------------------------------------------------------------
    // Candidate canonicalization
    // -------------------------------------------------------------------------

    #[test]
    fn canonical_edge_is_direction_independent() {
        let a = PhysicalQubitId::new(2);

        let b = PhysicalQubitId::new(5);

        assert_eq!(canonical_edge(a, b), canonical_edge(b, a));
    }
}
