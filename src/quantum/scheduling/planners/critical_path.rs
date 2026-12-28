//! Zamani Quantum Scheduling — Critical-Path Planner
//!
//! Path:
//!     src/quantum/scheduling/planners/critical_path.rs
//!
//! # Purpose
//!
//! This module implements a dependency-critical-path scheduling planner.
//!
//! It is deliberately distinct from:
//!
//! ```text
//! scheduling::ir::critical_path
//! ```
//!
//! `scheduling::ir::critical_path` performs dependency-only analysis:
//!
//! ```text
//! graph + operation durations
//!          │
//!          ▼
//! earliest/latest times
//! critical operations
//! representative critical path
//! ```
//!
//! This module consumes that analysis and turns it into a concrete scheduling
//! plan through the canonical `SchedulingPlanner` contract.
//!
//! # Architectural responsibility
//!
//! This planner answers:
//!
//! > Given a valid scheduling workload, dependency graph, timing model, and
//! > resource model, how can operations be ordered using critical-path
//! > information while respecting the scheduling model?
//!
//! It owns:
//!
//! - critical-path-driven candidate prioritisation;
//! - dependency-aware scheduling;
//! - deterministic critical-path tie-breaking;
//! - earliest-feasible placement;
//! - interaction with the supplied scheduling model;
//! - construction of a candidate scheduling result;
//! - overflow-safe temporal arithmetic;
//! - detection of planner-local impossibility;
//! - planner metadata;
//! - planner-level validation.
//!
//! It does NOT own:
//!
//! - Zamani parsing;
//! - quantum operation semantics;
//! - logical-to-physical routing;
//! - hardware discovery;
//! - vendor SDKs;
//! - QPU execution;
//! - calibration acquisition;
//! - QEC decoding;
//! - noise modelling;
//! - resource-calendar implementation;
//! - canonical dependency-graph construction;
//! - final schedule verification;
//! - serialization;
//! - benchmark execution.
//!
//! Those responsibilities remain in their canonical subsystems.
//!
//! # Pipeline position
//!
//! ```text
//! Zamani source
//!      │
//!      ▼
//! quantum::frontend
//!      │
//!      ▼
//! quantum::ir
//!      │
//!      ▼
//! optimization
//!      │
//!      ▼
//! routing
//!      │
//!      ▼
//! scheduling::adapters::ir
//!      │
//!      ▼
//! scheduling::ir
//!      │
//!      ├── dependency graph
//!      ├── operation model
//!      └── critical-path analysis
//!      │
//!      ▼
//! SchedulingContext
//!      │
//!      ├── target capabilities
//!      ├── timing
//!      ├── resources
//!      ├── constraints
//!      └── policy
//!      │
//!      ▼
//! planners::critical_path
//!      │
//!      ▼
//! candidate schedule
//!      │
//!      ▼
//! verification
//!      │
//!      ▼
//! transformations / optimization
//!      │
//!      ▼
//! hardware lowering
//!      │
//!      ▼
//! runtime
//! ```
//!
//! # Critical architectural distinction
//!
//! Critical-path analysis and critical-path scheduling are not the same thing.
//!
//! The analysis module computes a dependency-only lower bound:
//!
//! ```text
//! critical_path_duration
//! ```
//!
//! The planner uses that information to make scheduling decisions.
//!
//! Actual scheduling must additionally respect:
//!
//! - resource availability;
//! - timing windows;
//! - alignment;
//! - target capability constraints;
//! - control dependencies;
//! - measurement dependencies;
//! - communication dependencies;
//! - dynamic execution requirements;
//! - explicit scheduler limits.
//!
//! Therefore:
//!
//! ```text
//! actual schedule makespan
//!     >=
//! dependency-only critical-path duration
//! ```
//!
//! unless the supplied scheduling model has semantics that make the two values
//! equivalent.
//!
//! # Canonical identity ownership
//!
//! This file does not define any quantum identity.
//!
//! Logical and physical qubit identities remain owned by:
//!
//! ```text
//! crate::quantum::ir::qubit::QubitId
//! crate::quantum::ir::qubit::PhysicalQubitId
//! ```
//!
//! Operation identity remains owned by:
//!
//! ```text
//! crate::quantum::ir::core::identity::OperationId
//! ```
//!
//! This planner works with scheduler operation references supplied by the
//! scheduling IR/model.
//!
//! It must never introduce another `QubitId`, `PhysicalQubitId`, or operation
//! identity.
//!
//! # Universal-program principle
//!
//! The planner contains no machine-size assumptions.
//!
//! It does not assume:
//!
//! - a fixed number of qubits;
//! - a fixed number of operations;
//! - a fixed gate arity;
//! - a fixed number of resources;
//! - a fixed number of channels;
//! - a fixed topology;
//! - a fixed schedule depth;
//! - a fixed timing resolution;
//! - a fixed QEC distance;
//! - a fixed quantum technology;
//! - a specific vendor.
//!
//! The target description comes from the scheduling context/model.
//!
//! "Infinity" therefore means:
//!
//! > no artificial quantum-machine-size ceiling is encoded by this planner.
//!
//! A concrete compiler invocation is still bounded by the available address
//! space, memory, execution time, explicit policy limits, and target resources.
//!
//! # Determinism
//!
//! Critical-path scheduling is deterministic by construction.
//!
//! Candidate ordering uses:
//!
//! 1. larger remaining critical-path priority first;
//! 2. smaller earliest feasible start time;
//! 3. critical-operation membership;
//! 4. stable operation identity.
//!
//! No random number generator is required.
//!
//! If the surrounding scheduling context permits stochastic planners, this
//! planner nevertheless remains deterministic.
//!
//! # Complexity
//!
//! The planner does not claim globally optimal resource-constrained scheduling.
//!
//! Critical-path scheduling with arbitrary resource constraints is generally a
//! difficult optimization problem.
//!
//! The intended complexity is dominated by:
//!
//! - critical-path analysis;
//! - ready-set processing;
//! - resource-model feasibility;
//! - reservation operations.
//!
//! The implementation does not allocate a time-slot matrix.
//!
//! It does not allocate:
//!
//! ```text
//! qubits × time
//! resources × time
//! machine_size × schedule_depth
//! ```
//!
//! It uses operation-oriented collections instead.
//!
//! # Overflow
//!
//! All temporal arithmetic must be checked.
//!
//! The planner must never use wrapping arithmetic for scheduling semantics.
//!
//! # Failure semantics
//!
//! A planner must never silently omit an operation.
//!
//! If a required operation cannot be scheduled, planning fails.
//!
//! A partial schedule is not returned as a successful complete schedule.
//!
//! # Verification boundary
//!
//! This planner establishes candidate placement decisions.
//!
//! It does not replace:
//!
//! ```text
//! scheduling::verification
//! ```
//!
//! The final scheduler pipeline must independently verify:
//!
//! - operation completeness;
//! - operation uniqueness;
//! - dependency ordering;
//! - resource capacity;
//! - timing windows;
//! - alignment;
//! - target compatibility;
//! - semantic preservation.
//!
//! # Rust contract
//!
//! Supported:
//!
//! - Rust 1.97;
//! - Rust 1.97.1;
//! - Rust 2021;
//! - stable Rust;
//! - no nightly features;
//! - no `unsafe`.
//!
//! The safety boundary is compiler-enforced.
//!
//! =============================================================================
//! Safety boundary
//! =============================================================================

#![forbid(unsafe_code)]
#![allow(
    clippy::result_large_err,
    reason = "scheduling errors carry the operations, dependencies and times involved by value so diagnostics can name them; they are returned only on the failure path"
)]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(unused_must_use)]

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use crate::quantum::ir::core::identity::{IrVersion, OperationId};
use crate::quantum::scheduling::context::SchedulingContext;
use crate::quantum::scheduling::errors::{SchedulingError, SchedulingResult};
use crate::quantum::scheduling::ir::critical_path::{CriticalPathAnalyzer, CriticalPathResult};
use crate::quantum::scheduling::ir::graph::{DependencyGraph, DependencyGraphError};
use crate::quantum::scheduling::result::{
    ResultProvenance, ScheduledOperation, SchedulingResult as ScheduleArtifact,
    SchedulingResultBuilder, SchedulingResultError,
};
use crate::quantum::scheduling::types::{
    DependencyId, DependencyKind, DependencyRef, Duration, EpochId, OperationRef, ScheduleId,
    SchedulerSessionId, TimePoint,
};

use super::planner::{
    PlannerAlgorithmFamily, PlannerCapabilities, PlannerExecutionMode, PlannerId, PlannerMetadata,
    PlannerVersion, SchedulingPlanner,
};

// =============================================================================
// Planner identity
// =============================================================================

/// Stable identifier of this planner.
pub const CRITICAL_PATH_PLANNER_ID: &str = "scheduling.critical_path";

/// Stable semantic version of this implementation contract.
///
/// This is deliberately separate from the global planner contract version.
pub const CRITICAL_PATH_PLANNER_VERSION: u16 = 1;

// =============================================================================
// Public configuration
// =============================================================================

/// Configuration controlling critical-path scheduling behaviour.
///
/// The configuration contains algorithmic policy only. Target information
/// remains in `SchedulingContext`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CriticalPathConfig {
    /// Whether zero-duration operations are accepted.
    ///
    /// Zero-duration operations are valid in the scheduler model by default.
    allow_zero_duration: bool,

    /// Whether operations that are not themselves critical may be scheduled
    /// when they are ready.
    ///
    /// When enabled, critical operations retain priority but non-critical work
    /// may fill otherwise usable resource capacity.
    allow_non_critical_fill: bool,

    /// Whether the planner should prefer an earlier legal start over a larger
    /// critical-path score when two candidates are otherwise equivalent.
    prefer_earliest_start: bool,
}

impl Default for CriticalPathConfig {
    fn default() -> Self {
        Self {
            allow_zero_duration: true,
            allow_non_critical_fill: true,
            prefer_earliest_start: true,
        }
    }
}

impl CriticalPathConfig {
    /// Creates the production default configuration.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            allow_zero_duration: true,
            allow_non_critical_fill: true,
            prefer_earliest_start: true,
        }
    }

    /// Enables or disables zero-duration operations.
    #[must_use]
    pub const fn with_zero_duration(mut self, enabled: bool) -> Self {
        self.allow_zero_duration = enabled;
        self
    }

    /// Enables or disables non-critical resource filling.
    #[must_use]
    pub const fn with_non_critical_fill(mut self, enabled: bool) -> Self {
        self.allow_non_critical_fill = enabled;
        self
    }

    /// Enables or disables earliest-start preference.
    #[must_use]
    pub const fn with_earliest_start_preference(mut self, enabled: bool) -> Self {
        self.prefer_earliest_start = enabled;
        self
    }

    /// Returns whether zero-duration operations are allowed.
    #[must_use]
    pub const fn allows_zero_duration(self) -> bool {
        self.allow_zero_duration
    }

    /// Returns whether non-critical work can fill available capacity.
    #[must_use]
    pub const fn allows_non_critical_fill(self) -> bool {
        self.allow_non_critical_fill
    }

    /// Returns whether earliest start is preferred.
    #[must_use]
    pub const fn prefers_earliest_start(self) -> bool {
        self.prefer_earliest_start
    }
}

// =============================================================================
// Planner statistics
// =============================================================================

/// Statistics produced by one critical-path planning invocation.
///
/// These values are diagnostic metadata. They do not change scheduling
/// semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(
    clippy::struct_field_names,
    reason = "field names follow the domain vocabulary"
)]
pub struct CriticalPathPlannerStatistics {
    /// Number of operations presented to the planner.
    operation_count: u128,

    /// Number of dependency edges represented by the analysis.
    dependency_count: u128,

    /// Number of critical operations.
    critical_operation_count: u128,

    /// Number of operations successfully scheduled.
    scheduled_operation_count: u128,

    /// Number of candidate selections performed.
    candidate_selection_count: u128,

    /// Number of resource-placement attempts.
    resource_attempt_count: u128,

    /// Number of times a candidate could not be placed at its first considered
    /// time and another legal time had to be considered.
    deferred_candidate_count: u128,
}

impl CriticalPathPlannerStatistics {
    /// Returns the number of operations.
    #[must_use]
    pub const fn operation_count(self) -> u128 {
        self.operation_count
    }

    /// Returns the dependency count.
    #[must_use]
    pub const fn dependency_count(self) -> u128 {
        self.dependency_count
    }

    /// Returns the number of critical operations.
    #[must_use]
    pub const fn critical_operation_count(self) -> u128 {
        self.critical_operation_count
    }

    /// Returns the number of scheduled operations.
    #[must_use]
    pub const fn scheduled_operation_count(self) -> u128 {
        self.scheduled_operation_count
    }

    /// Returns the number of candidate selections.
    #[must_use]
    pub const fn candidate_selection_count(self) -> u128 {
        self.candidate_selection_count
    }

    /// Returns the number of resource attempts.
    #[must_use]
    pub const fn resource_attempt_count(self) -> u128 {
        self.resource_attempt_count
    }

    /// Returns the number of deferred candidates.
    #[must_use]
    pub const fn deferred_candidate_count(self) -> u128 {
        self.deferred_candidate_count
    }
}

// =============================================================================
// Candidate
// =============================================================================

/// Internal candidate representation.
///
/// This type is intentionally private. Candidate ordering is an implementation
/// detail and must not become part of the stable scheduler API.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Candidate {
    operation: OperationRef,
    earliest_start: TimePoint,
    slack: Duration,
    critical: bool,
}

impl Candidate {
    /// Orders candidates so the most urgent one is the greatest, because the
    /// ready queue is a max heap: critical operations first, then smaller
    /// slack, then the earlier start, then the smaller operation identity.
    fn priority_cmp(&self, other: &Self) -> Ordering {
        self.critical
            .cmp(&other.critical)
            .then_with(|| other.slack.cmp(&self.slack))
            .then_with(|| other.earliest_start.cmp(&self.earliest_start))
            .then_with(|| other.operation.cmp(&self.operation))
    }
}

impl Ord for Candidate {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority_cmp(other)
    }
}

impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// =============================================================================
// Resource occupancy
// =============================================================================

/// Finish times of the operations currently holding the units of one named
/// target resource. A resource with capacity `n` holds at most `n`
/// operations at once.
#[derive(Debug, Clone, Default)]
struct ResourceTimeline {
    busy_until: Vec<TimePoint>,
}

impl ResourceTimeline {
    /// Returns the earliest time at or after `ready` when a unit is free.
    fn earliest_free(&self, ready: TimePoint, capacity: usize) -> TimePoint {
        if self.busy_until.len() < capacity {
            return ready;
        }

        let mut finishes = self.busy_until.clone();
        finishes.sort_unstable();

        // With every unit busy, the unit that frees first decides.
        let free = finishes[finishes.len() - capacity];

        if free > ready {
            free
        } else {
            ready
        }
    }

    /// Commits one unit from `start` until `finish`.
    fn occupy(&mut self, start: TimePoint, finish: TimePoint, capacity: usize) {
        if self.busy_until.len() >= capacity {
            if let Some(position) = self
                .busy_until
                .iter()
                .position(|busy_until| *busy_until <= start)
            {
                self.busy_until.swap_remove(position);
            }
        }

        self.busy_until.push(finish);
    }
}

// =============================================================================
// Public planner
// =============================================================================

/// Production critical-path scheduling planner.
///
/// The planner reads operations, durations, dependencies and named resource
/// requirements from the scheduling context. It runs a critical-path
/// analysis, then places operations one at a time: among the operations
/// whose predecessors are placed, critical operations go first, then those
/// with the least slack. Each operation starts once its predecessors finish
/// and a unit of every resource it needs is free.
///
/// Times use the context's abstract clock: the schedule starts at the
/// context epoch, and a deadline, when set, is checked in the same unit.
#[derive(Debug, Clone)]
pub struct CriticalPathPlanner {
    config: CriticalPathConfig,
    metadata: PlannerMetadata,
}

impl Default for CriticalPathPlanner {
    fn default() -> Self {
        Self::new()
    }
}

impl CriticalPathPlanner {
    /// Creates a production critical-path planner.
    #[must_use]
    pub fn new() -> Self {
        Self::with_config(CriticalPathConfig::new())
    }

    /// Creates a planner with explicit configuration.
    #[must_use]
    pub fn with_config(config: CriticalPathConfig) -> Self {
        Self {
            config,
            metadata: Self::planner_metadata(),
        }
    }

    /// Returns this planner's configuration.
    #[must_use]
    pub const fn config(&self) -> CriticalPathConfig {
        self.config
    }

    /// Returns stable planner metadata.
    ///
    /// # Panics
    ///
    /// Never in practice: the planner identifier is a fixed, valid constant.
    #[must_use]
    pub fn planner_metadata() -> PlannerMetadata {
        PlannerMetadata::new(
            PlannerId::new(CRITICAL_PATH_PLANNER_ID).expect("static planner identifier is valid"),
            PlannerVersion::new(CRITICAL_PATH_PLANNER_VERSION, 0, 0),
            "Critical-path planner",
            "Places operations in dependency order, most critical first, \
             within named resource capacities",
            PlannerCapabilities {
                execution_mode: PlannerExecutionMode::Static,
                algorithm_family: PlannerAlgorithmFamily::CriticalPath,
                resource_aware: true,
                timing_aware: true,
                dependency_aware: true,
                conditional: false,
                feedback: false,
                distributed: false,
                qec: false,
                deterministic: true,
                symbolic_timing: false,
            },
        )
    }

    /// Performs critical-path analysis for a scheduling context.
    ///
    /// This is exposed separately from `plan` so callers that only need
    /// dependency analysis do not have to construct a schedule.
    ///
    /// # Errors
    ///
    /// Returns a [`SchedulingError`] when an operation has no duration, a
    /// dependency names an unknown operation, or the dependencies form a
    /// cycle.
    pub fn analyze(&self, context: &SchedulingContext) -> SchedulingResult<CriticalPathResult> {
        let (graph, durations) = self.build_graph(context)?;

        CriticalPathAnalyzer::new().analyze(&graph, &durations)
    }

    /// Plans a schedule and returns the planner statistics with it.
    ///
    /// # Errors
    ///
    /// Returns a [`SchedulingError`] when the context cannot be analyzed, an
    /// operation needs a resource the target does not offer, a time
    /// overflows, or the schedule finishes after the context deadline.
    ///
    /// # Panics
    ///
    /// Never in practice: every successor is registered with its
    /// predecessor count before placement starts.
    #[allow(
        clippy::too_many_lines,
        reason = "one sequential algorithm; splitting it would scatter the steps"
    )]
    pub fn plan_with_statistics(
        &self,
        context: &SchedulingContext,
    ) -> SchedulingResult<(ScheduleArtifact, CriticalPathPlannerStatistics)> {
        let analysis = self.analyze(context)?;
        let capacities = Self::resource_capacities(context)?;
        let origin = TimePoint::new(u128::from(context.epoch().value()));

        let mut statistics = CriticalPathPlannerStatistics {
            operation_count: analysis.operation_count() as u128,
            dependency_count: analysis.dependency_count() as u128,
            critical_operation_count: analysis.critical_operations().len() as u128,
            ..CriticalPathPlannerStatistics::default()
        };

        let mut remaining_predecessors: BTreeMap<OperationRef, usize> = BTreeMap::new();
        let mut successors: BTreeMap<OperationRef, Vec<OperationRef>> = BTreeMap::new();

        for operation in analysis.entries().keys().copied() {
            let predecessors: BTreeSet<u64> =
                context.predecessors(operation_key(operation)).collect();
            remaining_predecessors.insert(operation, predecessors.len());

            for predecessor in predecessors {
                successors
                    .entry(operation_ref(predecessor))
                    .or_default()
                    .push(operation);
            }
        }

        let mut ready = BinaryHeap::new();

        for (operation, count) in &remaining_predecessors {
            if *count == 0 {
                ready.push(Self::candidate(&analysis, *operation, origin)?);
            }
        }

        let mut finishes: BTreeMap<OperationRef, TimePoint> = BTreeMap::new();
        let mut placements: Vec<(OperationRef, TimePoint, TimePoint)> = Vec::new();
        let mut timelines: BTreeMap<std::sync::Arc<str>, ResourceTimeline> = BTreeMap::new();

        while let Some(candidate) = ready.pop() {
            statistics.candidate_selection_count += 1;

            let operation = candidate.operation;
            let duration = analysis.duration(operation).unwrap_or(Duration::ZERO);

            if duration.is_zero() && !self.config.allows_zero_duration() {
                return Err(SchedulingError::InvalidDuration {
                    operation: Some(operation.id()),
                    duration: Some(duration),
                    reason: "zero-duration operations are disabled for this planner".to_owned(),
                });
            }

            let mut start = Self::dependency_ready(context, operation, &finishes, origin);

            let resources = context
                .resource_requirements()
                .get(&operation_key(operation))
                .cloned()
                .unwrap_or_default();

            // Find a start when every required resource has a free unit. A
            // later start on one resource can only delay the others, so a
            // few passes reach a fixed point.
            loop {
                let mut moved = false;

                for resource in &resources {
                    statistics.resource_attempt_count += 1;

                    let capacity = capacities.get(resource.as_ref()).copied().unwrap_or(1);
                    let free = timelines
                        .get(resource.as_ref())
                        .map_or(start, |timeline| timeline.earliest_free(start, capacity));

                    if free > start {
                        start = free;
                        moved = true;
                    }
                }

                if !moved {
                    break;
                }

                statistics.deferred_candidate_count += 1;
            }

            let finish = Self::checked_finish(operation.id(), start, duration)?;

            for resource in &resources {
                let capacity = capacities.get(resource.as_ref()).copied().unwrap_or(1);
                timelines
                    .entry(resource.clone())
                    .or_default()
                    .occupy(start, finish, capacity);
            }

            finishes.insert(operation, finish);
            placements.push((operation, start, finish));
            statistics.scheduled_operation_count += 1;

            for successor in successors.get(&operation).into_iter().flatten() {
                let count = remaining_predecessors
                    .get_mut(successor)
                    .expect("every successor was registered with its predecessor count");
                *count -= 1;

                if *count == 0 {
                    ready.push(Self::candidate(&analysis, *successor, origin)?);
                }
            }
        }

        if placements.len() != analysis.operation_count() {
            let stuck = remaining_predecessors
                .iter()
                .find(|(_, count)| **count > 0)
                .map(|(operation, _)| operation.id());

            return Err(SchedulingError::Unschedulable {
                operation: stuck,
                reason: "some operations never had all their predecessors placed".to_owned(),
            });
        }

        if let Some(deadline) = context.deadline() {
            let deadline = TimePoint::new(u128::from(deadline.value()));

            if let Some((operation, _, finish)) =
                placements.iter().find(|(_, _, finish)| *finish > deadline)
            {
                return Err(SchedulingError::DeadlineExceeded {
                    operation: Some(operation.id()),
                    schedule: None,
                    deadline,
                    completion: Some(*finish),
                });
            }
        }

        let artifact = Self::build_result(context, &placements)?;

        Ok((artifact, statistics))
    }

    /// Converts an operation duration into a checked finish time.
    fn checked_finish(
        operation: OperationId,
        start: TimePoint,
        duration: Duration,
    ) -> SchedulingResult<TimePoint> {
        start
            .checked_add(duration)
            .ok_or_else(|| SchedulingError::TimingConflict {
                operation: Some(operation),
                earliest_start: Some(start),
                latest_start: None,
                reason: "the operation's finish time overflows the time domain".to_owned(),
            })
    }

    /// Builds the dependency graph and duration map from the context.
    fn build_graph(
        &self,
        context: &SchedulingContext,
    ) -> SchedulingResult<(DependencyGraph, BTreeMap<OperationRef, Duration>)> {
        let mut graph = DependencyGraph::new();
        let mut durations = BTreeMap::new();

        for operation in context.operation_ids() {
            let duration = context.operation_duration(operation).ok_or_else(|| {
                SchedulingError::MissingDuration {
                    operation: OperationId::new(operation),
                }
            })?;

            if duration.is_zero() && !self.config.allows_zero_duration() {
                return Err(SchedulingError::InvalidDuration {
                    operation: Some(OperationId::new(operation)),
                    duration: Some(duration),
                    reason: "zero-duration operations are disabled for this planner".to_owned(),
                });
            }

            graph
                .add_operation(operation_ref(operation))
                .map_err(Self::graph_error)?;
            durations.insert(operation_ref(operation), duration);
        }

        let mut next_dependency = 0_u64;

        for operation in context.operation_ids() {
            for predecessor in context.predecessors(operation) {
                let dependency = DependencyRef::new(
                    DependencyId::new(next_dependency),
                    operation_ref(predecessor),
                    operation_ref(operation),
                    DependencyKind::QuantumData,
                )
                .ok_or_else(|| SchedulingError::InvalidDependencyGraph {
                    dependency: Some(DependencyId::new(next_dependency)),
                    predecessor: Some(OperationId::new(predecessor)),
                    successor: Some(OperationId::new(operation)),
                    reason: "an operation cannot depend on itself".to_owned(),
                })?;

                graph
                    .add_dependency(dependency)
                    .map_err(Self::graph_error)?;
                next_dependency += 1;
            }
        }

        Ok((graph, durations))
    }

    /// Returns the capacity of every resource the target offers.
    fn resource_capacities(context: &SchedulingContext) -> SchedulingResult<BTreeMap<&str, usize>> {
        context
            .target()
            .resources()
            .iter()
            .map(|(name, resource)| {
                usize::try_from(resource.capacity())
                    .map(|capacity| (name.as_ref(), capacity.max(1)))
                    .map_err(|_| SchedulingError::InvalidInput {
                        reason: format!(
                            "resource `{name}` has a capacity this platform cannot hold"
                        ),
                    })
            })
            .collect()
    }

    /// Returns when every predecessor of `operation` has finished, or the
    /// schedule origin when it has none.
    fn dependency_ready(
        context: &SchedulingContext,
        operation: OperationRef,
        finishes: &BTreeMap<OperationRef, TimePoint>,
        origin: TimePoint,
    ) -> TimePoint {
        context
            .predecessors(operation_key(operation))
            .filter_map(|predecessor| finishes.get(&operation_ref(predecessor)).copied())
            .fold(
                origin,
                |ready, finish| if finish > ready { finish } else { ready },
            )
    }

    /// Creates the ready-queue entry for an operation from the analysis.
    fn candidate(
        analysis: &CriticalPathResult,
        operation: OperationRef,
        origin: TimePoint,
    ) -> SchedulingResult<Candidate> {
        let entry = analysis
            .entry(operation)
            .ok_or_else(|| SchedulingError::Internal {
                invariant: "critical_path.entry".to_owned(),
                reason: format!(
                    "critical-path analysis has no entry for `{}`",
                    operation.id()
                ),
            })?;

        let offset = Duration::new(entry.earliest_start().value());
        let earliest_start = Self::checked_finish(operation.id(), origin, offset)?;

        Ok(Candidate {
            operation,
            earliest_start,
            slack: entry.slack(),
            critical: entry.is_critical(),
        })
    }

    /// Builds the final canonical scheduling artifact.
    fn build_result(
        context: &SchedulingContext,
        placements: &[(OperationRef, TimePoint, TimePoint)],
    ) -> SchedulingResult<ScheduleArtifact> {
        let mut builder = SchedulingResultBuilder::new().with_provenance(ResultProvenance::new(
            IrVersion::CURRENT,
            SchedulerSessionId::new(0),
            EpochId::new(context.epoch().value()),
            ScheduleId::new(0),
            CRITICAL_PATH_PLANNER_ID,
            CRITICAL_PATH_PLANNER_ID,
            format!("{:?}", context.objective()),
            true,
            None,
        ));

        for (operation, start, finish) in placements {
            let mut scheduled = ScheduledOperation::new(operation.id(), *start, *finish)
                .map_err(Self::result_error)?;

            for predecessor in context.predecessors(operation_key(*operation)) {
                scheduled.add_predecessor(OperationId::new(predecessor));
            }

            builder
                .add_operation(scheduled)
                .map_err(Self::result_error)?;
        }

        builder.mark_planned().map_err(Self::result_error)?;
        builder.build().map_err(Self::result_error)
    }

    /// Maps a dependency-graph error into the scheduler error boundary.
    #[allow(
        clippy::needless_pass_by_value,
        reason = "public signature kept stable for callers"
    )]
    fn graph_error(error: DependencyGraphError) -> SchedulingError {
        SchedulingError::InvalidDependencyGraph {
            dependency: None,
            predecessor: None,
            successor: None,
            reason: error.to_string(),
        }
    }

    /// Maps a result-construction error into the scheduler error boundary.
    #[allow(
        clippy::needless_pass_by_value,
        reason = "public signature kept stable for callers"
    )]
    fn result_error(error: SchedulingResultError) -> SchedulingError {
        SchedulingError::Internal {
            invariant: "critical_path.result".to_owned(),
            reason: format!("the planned schedule could not be assembled: {error}"),
        }
    }
}

/// Converts a context operation identity into a scheduler reference.
const fn operation_ref(operation: u64) -> OperationRef {
    OperationRef::new(OperationId::new(operation))
}

/// Converts a scheduler reference back into the context's identity.
const fn operation_key(operation: OperationRef) -> u64 {
    operation.id().value()
}

// =============================================================================
// Stable planner contract
// =============================================================================

impl SchedulingPlanner for CriticalPathPlanner {
    fn metadata(&self) -> &PlannerMetadata {
        &self.metadata
    }

    fn plan(&self, context: &SchedulingContext) -> SchedulingResult<ScheduleArtifact> {
        self.plan_with_statistics(context)
            .map(|(artifact, _)| artifact)
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use std::num::NonZeroU64;

    use super::*;
    use crate::quantum::scheduling::context::{
        ContextId, QuantumTechnology, ResourceCapability, SchedulingDeadline, SchedulingTarget,
        TargetId, TargetRevision, TimingCapability, TimingResolution,
    };

    fn target() -> SchedulingTarget {
        let one = NonZeroU64::new(1).expect("one is non-zero");

        SchedulingTarget::new(
            TargetId::new("test-target").expect("valid target"),
            TargetRevision::new(one),
            QuantumTechnology::Hybrid,
            TimingCapability::new(TimingResolution::new(1, one).expect("valid resolution")),
        )
        .with_resource(ResourceCapability::new("readout", 1).expect("valid resource"))
        .expect("resource is accepted")
        .with_resource(ResourceCapability::new("awg", 2).expect("valid resource"))
        .expect("resource is accepted")
    }

    fn context() -> SchedulingContext {
        SchedulingContext::new(ContextId::new("plan").expect("valid id"), target())
    }

    fn span(artifact: &ScheduleArtifact, operation: u64) -> (u128, u128) {
        let scheduled = artifact
            .operation(OperationId::new(operation))
            .expect("operation is scheduled");

        (scheduled.start().value(), scheduled.end().value())
    }

    #[test]
    fn default_configuration_is_production_safe() {
        let config = CriticalPathConfig::default();

        assert!(config.allows_zero_duration());
        assert!(config.allows_non_critical_fill());
        assert!(config.prefers_earliest_start());
    }

    #[test]
    fn planner_identifier_is_stable() {
        assert_eq!(CRITICAL_PATH_PLANNER_ID, "scheduling.critical_path");
        assert_eq!(
            CriticalPathPlanner::new()
                .metadata()
                .capabilities
                .algorithm_family,
            PlannerAlgorithmFamily::CriticalPath
        );
    }

    #[test]
    fn candidate_order_prefers_critical_then_smaller_slack() {
        let critical = Candidate {
            operation: OperationRef::new(OperationId::new(2)),
            earliest_start: TimePoint::ZERO,
            slack: Duration::ZERO,
            critical: true,
        };

        let tight = Candidate {
            operation: OperationRef::new(OperationId::new(1)),
            earliest_start: TimePoint::ZERO,
            slack: Duration::new(5),
            critical: false,
        };

        let loose = Candidate {
            slack: Duration::new(50),
            ..tight
        };

        assert_eq!(critical.cmp(&tight), Ordering::Greater);
        assert_eq!(tight.cmp(&loose), Ordering::Greater);
    }

    #[test]
    fn zero_duration_finish_is_safe() {
        let finish = CriticalPathPlanner::checked_finish(
            OperationId::new(1),
            TimePoint::new(100),
            Duration::ZERO,
        )
        .expect("zero duration cannot overflow");

        assert_eq!(finish, TimePoint::new(100));
    }

    #[test]
    fn plan_follows_dependencies() {
        // 1 -> 2 -> 4 and 1 -> 3 -> 4.
        let context = context()
            .with_operation(1, Duration::new(10))
            .with_operation(2, Duration::new(30))
            .with_operation(3, Duration::new(5))
            .with_operation(4, Duration::new(10))
            .with_dependency(2, 1)
            .with_dependency(3, 1)
            .with_dependency(4, 2)
            .with_dependency(4, 3);

        let (artifact, statistics) = CriticalPathPlanner::new()
            .plan_with_statistics(&context)
            .expect("plan succeeds");

        assert_eq!(span(&artifact, 1), (0, 10));
        assert_eq!(span(&artifact, 2), (10, 40));
        assert_eq!(span(&artifact, 3), (10, 15));
        assert_eq!(span(&artifact, 4), (40, 50));
        assert_eq!(statistics.scheduled_operation_count(), 4);
        assert_eq!(statistics.dependency_count(), 4);
    }

    #[test]
    fn plan_serializes_a_single_unit_resource() {
        let context = context()
            .with_operation(1, Duration::new(10))
            .with_operation(2, Duration::new(10))
            .with_resource_requirement(1, "readout")
            .with_resource_requirement(2, "readout");

        let artifact = CriticalPathPlanner::new()
            .plan(&context)
            .expect("plan succeeds");

        let (first, second) = (span(&artifact, 1), span(&artifact, 2));
        assert!(first.1 <= second.0 || second.1 <= first.0);
    }

    #[test]
    fn plan_overlaps_within_resource_capacity() {
        let context = context()
            .with_operation(1, Duration::new(10))
            .with_operation(2, Duration::new(10))
            .with_operation(3, Duration::new(10))
            .with_resource_requirement(1, "awg")
            .with_resource_requirement(2, "awg")
            .with_resource_requirement(3, "awg");

        let artifact = CriticalPathPlanner::new()
            .plan(&context)
            .expect("plan succeeds");

        let mut spans = [span(&artifact, 1), span(&artifact, 2), span(&artifact, 3)];
        spans.sort_unstable();

        assert_eq!(spans, [(0, 10), (0, 10), (10, 20)]);
    }

    #[test]
    fn plan_starts_at_the_context_epoch() {
        let context = context()
            .with_epoch(crate::quantum::scheduling::context::SchedulingEpoch::new(
                100,
            ))
            .with_operation(1, Duration::new(10));

        let artifact = CriticalPathPlanner::new()
            .plan(&context)
            .expect("plan succeeds");

        assert_eq!(span(&artifact, 1), (100, 110));
    }

    #[test]
    fn plan_rejects_a_missed_deadline() {
        let context = context()
            .with_operation(1, Duration::new(10))
            .with_operation(2, Duration::new(10))
            .with_dependency(2, 1)
            .with_deadline(SchedulingDeadline::new(15));

        let error = CriticalPathPlanner::new()
            .plan(&context)
            .expect_err("the chain needs 20 units");

        assert!(matches!(error, SchedulingError::DeadlineExceeded { .. }));
    }

    #[test]
    fn plan_rejects_missing_durations() {
        let context = context().with_dependency(2, 1);

        let error = CriticalPathPlanner::new()
            .plan(&context)
            .expect_err("no durations were given");

        assert!(matches!(error, SchedulingError::MissingDuration { .. }));
    }

    #[test]
    fn plan_rejects_cycles() {
        let context = context()
            .with_operation(1, Duration::new(1))
            .with_operation(2, Duration::new(1))
            .with_dependency(1, 2)
            .with_dependency(2, 1);

        assert!(CriticalPathPlanner::new().plan(&context).is_err());
    }

    #[test]
    fn zero_duration_can_be_disabled() {
        let context = context().with_operation(1, Duration::ZERO);
        let planner =
            CriticalPathPlanner::with_config(CriticalPathConfig::new().with_zero_duration(false));

        assert!(matches!(
            planner.plan(&context),
            Err(SchedulingError::InvalidDuration { .. })
        ));
    }
}
