//! Zamani Quantum Scheduling — Shared placement engine
//!
//! Path:
//!     src/quantum/scheduling/planners/placement.rs
//!
//! # Purpose
//!
//! One list-scheduling engine that every context-driven planner and
//! algorithm shares. It reads operations, durations, dependencies and named
//! resource requirements from a [`SchedulingContext`], analyzes the
//! dependency graph, and places operations one at a time:
//!
//! ```text
//! context ──► dependency graph + durations ──► critical-path analysis
//!                                                   │
//!                         ready queue (priority rule)
//!                                                   │
//!                place at the earliest time when every predecessor has
//!                finished and every named resource has a free unit
//! ```
//!
//! Planners choose a [`PlacementPriority`] and a [`PlacementDirection`]:
//!
//! - forward placement starts each operation as early as it can (ASAP);
//! - backward placement schedules the reversed graph and mirrors the
//!   result in time, so each operation starts as late as it can (ALAP)
//!   without stretching the schedule. Resource capacity is symmetric under
//!   that mirroring, so the mirrored schedule stays within capacity.
//!
//! Times use the context's abstract clock: the schedule starts at the
//! context epoch, and a deadline, when set, is checked in the same unit.

#![forbid(unsafe_code)]
#![allow(
    clippy::result_large_err,
    reason = "scheduling errors carry the operations, dependencies and times involved by value so diagnostics can name them; they are returned only on the failure path"
)]

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::sync::Arc;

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

// =============================================================================
// Public options
// =============================================================================

/// How the ready queue chooses among operations whose predecessors are
/// placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PlacementPriority {
    /// Critical operations first, then those with the least slack, then the
    /// earliest analysis start, then the smallest operation identity.
    #[default]
    CriticalPath,

    /// The earliest analysis start first, then the smallest identity.
    EarliestStart,

    /// The smallest operation identity first.
    OperationOrder,
}

/// Which way operations are placed in time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PlacementDirection {
    /// Each operation starts as early as it can.
    #[default]
    Forward,

    /// Each operation starts as late as it can without stretching the
    /// schedule.
    Backward,
}

/// Options for one placement run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlacementOptions {
    /// Ready-queue priority rule.
    pub priority: PlacementPriority,

    /// Placement direction.
    pub direction: PlacementDirection,

    /// Whether zero-duration operations are accepted.
    pub allow_zero_duration: bool,
}

impl Default for PlacementOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl PlacementOptions {
    /// Creates forward critical-path placement that accepts zero durations.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            priority: PlacementPriority::CriticalPath,
            direction: PlacementDirection::Forward,
            allow_zero_duration: true,
        }
    }

    /// Sets the priority rule.
    #[must_use]
    pub const fn with_priority(mut self, priority: PlacementPriority) -> Self {
        self.priority = priority;
        self
    }

    /// Sets the placement direction.
    #[must_use]
    pub const fn with_direction(mut self, direction: PlacementDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Accepts or rejects zero-duration operations.
    #[must_use]
    pub const fn with_zero_duration(mut self, allow: bool) -> Self {
        self.allow_zero_duration = allow;
        self
    }
}

/// Counters collected during one placement run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(
    clippy::struct_field_names,
    reason = "field names follow the domain vocabulary"
)]
pub struct PlacementStatistics {
    /// Operations analyzed.
    pub operation_count: u128,

    /// Dependency edges analyzed.
    pub dependency_count: u128,

    /// Operations on a critical path.
    pub critical_operation_count: u128,

    /// Operations placed.
    pub scheduled_operation_count: u128,

    /// Candidates taken from the ready queue.
    pub candidate_selection_count: u128,

    /// Resource-availability checks made.
    pub resource_attempt_count: u128,

    /// Times a candidate's start moved later to wait for a resource.
    pub deferred_candidate_count: u128,
}

/// One placed operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Placement {
    /// Placed operation.
    pub operation: OperationRef,

    /// Start time.
    pub start: TimePoint,

    /// Finish time.
    pub finish: TimePoint,
}

// =============================================================================
// Engine
// =============================================================================

/// Places every operation of the context and returns the placements in
/// placement order with the run's statistics.
///
/// # Errors
///
/// Returns a [`SchedulingError`] when an operation has no duration, a
/// zero duration is rejected, the dependencies form a cycle, a resource
/// capacity cannot be represented, a time overflows, or the schedule
/// finishes after the context deadline.
#[allow(
    clippy::too_many_lines,
    reason = "one sequential algorithm; splitting it would scatter the steps"
)]
pub fn place(
    context: &SchedulingContext,
    options: PlacementOptions,
) -> SchedulingResult<(Vec<Placement>, PlacementStatistics)> {
    let predecessors = adjacency(context, options.direction);
    let (graph, durations) = build_graph(context, &predecessors, options)?;
    let analysis = CriticalPathAnalyzer::new().analyze(&graph, &durations)?;
    let capacities = resource_capacities(context)?;
    let origin = TimePoint::new(u128::from(context.epoch().value()));

    let mut statistics = PlacementStatistics {
        operation_count: analysis.operation_count() as u128,
        dependency_count: analysis.dependency_count() as u128,
        critical_operation_count: analysis.critical_operations().len() as u128,
        ..PlacementStatistics::default()
    };

    let mut remaining: BTreeMap<u64, usize> = BTreeMap::new();
    let mut successors: BTreeMap<u64, Vec<u64>> = BTreeMap::new();

    for operation in durations.keys().map(|operation| key(*operation)) {
        let own = predecessors.get(&operation).map_or(0, BTreeSet::len);
        remaining.insert(operation, own);

        for predecessor in predecessors.get(&operation).into_iter().flatten() {
            successors.entry(*predecessor).or_default().push(operation);
        }
    }

    let mut ready = BinaryHeap::new();

    for (operation, count) in &remaining {
        if *count == 0 {
            ready.push(candidate(&analysis, *operation, options.priority)?);
        }
    }

    let mut finishes: BTreeMap<u64, TimePoint> = BTreeMap::new();
    let mut placements = Vec::with_capacity(remaining.len());
    let mut timelines: BTreeMap<Arc<str>, ResourceTimeline> = BTreeMap::new();

    while let Some(next) = ready.pop() {
        statistics.candidate_selection_count += 1;

        let operation = key(next.operation);
        let duration = durations
            .get(&next.operation)
            .copied()
            .unwrap_or(Duration::ZERO);

        let mut start = predecessors
            .get(&operation)
            .into_iter()
            .flatten()
            .filter_map(|predecessor| finishes.get(predecessor).copied())
            .fold(origin, max_time);

        let resources = context
            .resource_requirements()
            .get(&operation)
            .cloned()
            .unwrap_or_default();

        // A later start for one resource can only delay the others, so a
        // few passes reach a start where every resource has a free unit.
        loop {
            let mut moved = false;

            for resource in &resources {
                statistics.resource_attempt_count += 1;

                let capacity = capacities.get(resource).copied().unwrap_or(1);
                let free = timelines
                    .get(resource)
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

        let finish = checked_finish(next.operation.id(), start, duration)?;

        for resource in &resources {
            let capacity = capacities.get(resource).copied().unwrap_or(1);
            timelines
                .entry(resource.clone())
                .or_default()
                .occupy(start, finish, capacity);
        }

        finishes.insert(operation, finish);
        placements.push(Placement {
            operation: next.operation,
            start,
            finish,
        });
        statistics.scheduled_operation_count += 1;

        for successor in successors.get(&operation).into_iter().flatten() {
            if let Some(count) = remaining.get_mut(successor) {
                *count -= 1;

                if *count == 0 {
                    ready.push(candidate(&analysis, *successor, options.priority)?);
                }
            }
        }
    }

    if placements.len() != remaining.len() {
        let stuck = remaining
            .iter()
            .find(|(_, count)| **count > 0)
            .map(|(operation, _)| OperationId::new(*operation));

        return Err(SchedulingError::Unschedulable {
            operation: stuck,
            reason: "some operations never had all their predecessors placed".to_owned(),
        });
    }

    if options.direction == PlacementDirection::Backward {
        mirror(&mut placements, origin)?;
    }

    if let Some(deadline) = context.deadline() {
        let deadline = TimePoint::new(u128::from(deadline.value()));

        if let Some(late) = placements
            .iter()
            .find(|placement| placement.finish > deadline)
        {
            return Err(SchedulingError::DeadlineExceeded {
                operation: Some(late.operation.id()),
                schedule: None,
                deadline,
                completion: Some(late.finish),
            });
        }
    }

    Ok((placements, statistics))
}

/// Builds the canonical scheduling result for placements made from
/// `context`, recording `strategy` in its provenance.
///
/// # Errors
///
/// Returns a [`SchedulingError`] when a placement cannot form a valid
/// scheduled operation or the result cannot be assembled.
pub fn build_result(
    context: &SchedulingContext,
    placements: &[Placement],
    strategy: &str,
) -> SchedulingResult<ScheduleArtifact> {
    let mut builder = SchedulingResultBuilder::new().with_provenance(ResultProvenance::new(
        IrVersion::CURRENT,
        SchedulerSessionId::new(0),
        EpochId::new(context.epoch().value()),
        ScheduleId::new(0),
        strategy,
        strategy,
        format!("{:?}", context.objective()),
        true,
        None,
    ));

    for placement in placements {
        let mut scheduled =
            ScheduledOperation::new(placement.operation.id(), placement.start, placement.finish)
                .map_err(result_error)?;

        for predecessor in context.predecessors(key(placement.operation)) {
            scheduled.add_predecessor(OperationId::new(predecessor));
        }

        builder.add_operation(scheduled).map_err(result_error)?;
    }

    builder.mark_planned().map_err(result_error)?;
    builder.build().map_err(result_error)
}

/// Places every operation and builds the scheduling result in one step.
///
/// # Errors
///
/// Returns a [`SchedulingError`] when placement or result assembly fails.
pub fn schedule(
    context: &SchedulingContext,
    options: PlacementOptions,
    strategy: &str,
) -> SchedulingResult<(ScheduleArtifact, PlacementStatistics)> {
    let (placements, statistics) = place(context, options)?;
    let artifact = build_result(context, &placements, strategy)?;

    Ok((artifact, statistics))
}

/// Runs the critical-path analysis of the context's dependency graph.
///
/// # Errors
///
/// Returns a [`SchedulingError`] when an operation has no duration, a zero
/// duration is rejected, or the dependencies form a cycle.
pub fn analyze(
    context: &SchedulingContext,
    allow_zero_duration: bool,
) -> SchedulingResult<CriticalPathResult> {
    let predecessors = adjacency(context, PlacementDirection::Forward);
    let options = PlacementOptions::new().with_zero_duration(allow_zero_duration);
    let (graph, durations) = build_graph(context, &predecessors, options)?;

    CriticalPathAnalyzer::new().analyze(&graph, &durations)
}

/// Converts an operation duration into a checked finish time.
pub(crate) fn checked_finish(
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

// =============================================================================
// Internals
// =============================================================================

/// Ready-queue entry. The greatest entry is placed next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Candidate {
    operation: OperationRef,
    earliest_start: TimePoint,
    slack: Duration,
    critical: bool,
    priority: PlacementPriority,
}

impl Ord for Candidate {
    fn cmp(&self, other: &Self) -> Ordering {
        let by_identity = || other.operation.cmp(&self.operation);
        let by_start = || other.earliest_start.cmp(&self.earliest_start);

        match self.priority {
            PlacementPriority::CriticalPath => self
                .critical
                .cmp(&other.critical)
                .then_with(|| other.slack.cmp(&self.slack))
                .then_with(by_start)
                .then_with(by_identity),
            PlacementPriority::EarliestStart => by_start().then_with(by_identity),
            PlacementPriority::OperationOrder => by_identity(),
        }
    }
}

impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Finish times of the operations holding the units of one resource.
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

        // With every unit busy, the unit that frees first decides.
        let free = self.busy_until.iter().copied().min().unwrap_or(ready);

        max_time(ready, free)
    }

    /// Commits one unit from `start` until `finish`, reusing a unit that is
    /// free by `start` when every unit is in use.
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

const fn max_time(left: TimePoint, right: TimePoint) -> TimePoint {
    if right.value() > left.value() {
        right
    } else {
        left
    }
}

const fn reference(operation: u64) -> OperationRef {
    OperationRef::new(OperationId::new(operation))
}

const fn key(operation: OperationRef) -> u64 {
    operation.id().value()
}

/// Returns each operation's predecessors, reversed for backward placement.
fn adjacency(
    context: &SchedulingContext,
    direction: PlacementDirection,
) -> BTreeMap<u64, BTreeSet<u64>> {
    let mut predecessors: BTreeMap<u64, BTreeSet<u64>> = BTreeMap::new();

    for operation in context.operation_ids() {
        predecessors.entry(operation).or_default();

        for predecessor in context.predecessors(operation) {
            match direction {
                PlacementDirection::Forward => {
                    predecessors
                        .entry(operation)
                        .or_default()
                        .insert(predecessor);
                }
                PlacementDirection::Backward => {
                    predecessors
                        .entry(predecessor)
                        .or_default()
                        .insert(operation);
                }
            }
        }
    }

    predecessors
}

/// Builds the dependency graph and duration map.
fn build_graph(
    context: &SchedulingContext,
    predecessors: &BTreeMap<u64, BTreeSet<u64>>,
    options: PlacementOptions,
) -> SchedulingResult<(DependencyGraph, BTreeMap<OperationRef, Duration>)> {
    let mut graph = DependencyGraph::new();
    let mut durations = BTreeMap::new();

    for operation in predecessors.keys().copied() {
        let duration = context.operation_duration(operation).ok_or_else(|| {
            SchedulingError::MissingDuration {
                operation: OperationId::new(operation),
            }
        })?;

        if duration.is_zero() && !options.allow_zero_duration {
            return Err(SchedulingError::InvalidDuration {
                operation: Some(OperationId::new(operation)),
                duration: Some(duration),
                reason: "zero-duration operations are disabled for this planner".to_owned(),
            });
        }

        graph
            .add_operation(reference(operation))
            .map_err(graph_error)?;
        durations.insert(reference(operation), duration);
    }

    let mut next_dependency = 0_u64;

    for (operation, before) in predecessors {
        for predecessor in before {
            let id = DependencyId::new(next_dependency);
            let dependency = DependencyRef::new(
                id,
                reference(*predecessor),
                reference(*operation),
                DependencyKind::QuantumData,
            )
            .ok_or_else(|| SchedulingError::InvalidDependencyGraph {
                dependency: Some(id),
                predecessor: Some(OperationId::new(*predecessor)),
                successor: Some(OperationId::new(*operation)),
                reason: "an operation cannot depend on itself".to_owned(),
            })?;

            graph.add_dependency(dependency).map_err(graph_error)?;
            next_dependency += 1;
        }
    }

    Ok((graph, durations))
}

/// Returns the capacity of every resource the target offers.
fn resource_capacities(context: &SchedulingContext) -> SchedulingResult<BTreeMap<Arc<str>, usize>> {
    context
        .target()
        .resources()
        .iter()
        .map(|(name, resource)| {
            usize::try_from(resource.capacity())
                .map(|capacity| (name.clone(), capacity.max(1)))
                .map_err(|_| SchedulingError::InvalidInput {
                    reason: format!("resource `{name}` has a capacity this platform cannot hold"),
                })
        })
        .collect()
}

/// Creates the ready-queue entry for an operation from the analysis.
fn candidate(
    analysis: &CriticalPathResult,
    operation: u64,
    priority: PlacementPriority,
) -> SchedulingResult<Candidate> {
    let operation = reference(operation);
    let entry = analysis
        .entry(operation)
        .ok_or_else(|| SchedulingError::Internal {
            invariant: "placement.analysis_entry".to_owned(),
            reason: format!(
                "critical-path analysis has no entry for `{}`",
                operation.id()
            ),
        })?;

    Ok(Candidate {
        operation,
        earliest_start: entry.earliest_start(),
        slack: entry.slack(),
        critical: entry.is_critical(),
        priority,
    })
}

/// Mirrors backward placements in time so the schedule starts at `origin`.
fn mirror(placements: &mut [Placement], origin: TimePoint) -> SchedulingResult<()> {
    let end = placements
        .iter()
        .map(|placement| placement.finish)
        .fold(origin, max_time);

    for placement in placements.iter_mut() {
        // In the reversed schedule an operation occupies [s, f); mirrored
        // around the makespan it occupies [end - f, end - s), shifted so
        // the schedule starts at the origin.
        let from_end = end.value() - placement.finish.value();
        let length = placement.finish.value() - placement.start.value();
        let start = checked_finish(placement.operation.id(), origin, Duration::new(from_end))?;

        placement.start = start;
        placement.finish = checked_finish(placement.operation.id(), start, Duration::new(length))?;
    }

    placements.sort_by_key(|placement| (placement.start, placement.operation));
    Ok(())
}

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

#[allow(
    clippy::needless_pass_by_value,
    reason = "public signature kept stable for callers"
)]
fn result_error(error: SchedulingResultError) -> SchedulingError {
    SchedulingError::Internal {
        invariant: "placement.result".to_owned(),
        reason: format!("the planned schedule could not be assembled: {error}"),
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> SchedulingContext {
        test_support::diamond_context()
    }

    fn spans(placements: &[Placement]) -> BTreeMap<u64, (u128, u128)> {
        placements
            .iter()
            .map(|placement| {
                (
                    key(placement.operation),
                    (placement.start.value(), placement.finish.value()),
                )
            })
            .collect()
    }

    #[test]
    fn forward_placement_starts_operations_as_early_as_possible() {
        let (placements, _) = place(&context(), PlacementOptions::new()).expect("placement works");
        let spans = spans(&placements);

        assert_eq!(spans[&1], (0, 10));
        assert_eq!(spans[&3], (10, 15));
        assert_eq!(spans[&4], (40, 50));
        assert_eq!(spans[&5], (0, 5));
    }

    #[test]
    fn backward_placement_starts_operations_as_late_as_possible() {
        let options = PlacementOptions::new().with_direction(PlacementDirection::Backward);
        let (placements, _) = place(&context(), options).expect("placement works");
        let spans = spans(&placements);

        // The makespan stays 50; slack operations move to the end.
        assert_eq!(spans[&1], (0, 10));
        assert_eq!(spans[&2], (10, 40));
        assert_eq!(spans[&3], (35, 40));
        assert_eq!(spans[&4], (40, 50));
        assert_eq!(spans[&5], (45, 50));
    }

    #[test]
    fn backward_placement_respects_dependencies_and_resources() {
        let context = context()
            .with_resource_requirement(3, "readout")
            .with_resource_requirement(5, "readout");
        let options = PlacementOptions::new().with_direction(PlacementDirection::Backward);
        let (placements, _) = place(&context, options).expect("placement works");
        let spans = spans(&placements);

        for (operation, predecessor) in [(2, 1), (3, 1), (4, 2), (4, 3)] {
            assert!(spans[&predecessor].1 <= spans[&operation].0);
        }

        let (three, five) = (spans[&3], spans[&5]);
        assert!(three.1 <= five.0 || five.1 <= three.0);
    }

    #[test]
    fn priority_rules_order_candidates() {
        let base = Candidate {
            operation: reference(2),
            earliest_start: TimePoint::new(5),
            slack: Duration::new(5),
            critical: false,
            priority: PlacementPriority::CriticalPath,
        };
        let critical = Candidate {
            operation: reference(3),
            critical: true,
            slack: Duration::ZERO,
            earliest_start: TimePoint::new(9),
            ..base
        };

        assert_eq!(critical.cmp(&base), Ordering::Greater);

        let early = Candidate {
            priority: PlacementPriority::EarliestStart,
            ..base
        };
        let late = Candidate {
            priority: PlacementPriority::EarliestStart,
            ..critical
        };
        assert_eq!(early.cmp(&late), Ordering::Greater);

        let low = Candidate {
            priority: PlacementPriority::OperationOrder,
            ..base
        };
        let high = Candidate {
            priority: PlacementPriority::OperationOrder,
            ..critical
        };
        assert_eq!(low.cmp(&high), Ordering::Greater);
    }

    #[test]
    fn timeline_waits_for_the_first_free_unit() {
        let mut timeline = ResourceTimeline::default();
        timeline.occupy(TimePoint::new(0), TimePoint::new(10), 2);
        timeline.occupy(TimePoint::new(0), TimePoint::new(20), 2);

        assert_eq!(
            timeline.earliest_free(TimePoint::new(0), 2),
            TimePoint::new(10)
        );
        assert_eq!(
            timeline.earliest_free(TimePoint::new(15), 2),
            TimePoint::new(15)
        );
        assert_eq!(
            timeline.earliest_free(TimePoint::new(0), 3),
            TimePoint::new(0)
        );
    }

    #[test]
    fn result_lists_every_operation_with_its_predecessors() {
        let (artifact, statistics) =
            schedule(&context(), PlacementOptions::new(), "test").expect("schedule works");

        assert_eq!(artifact.operations().len(), 5);
        assert_eq!(statistics.scheduled_operation_count, 5);
        assert_eq!(artifact.end_time(), TimePoint::new(50));
    }
}

/// Shared fixtures for planner and algorithm tests.
#[cfg(test)]
pub(crate) mod test_support {
    use std::num::NonZeroU64;

    use crate::quantum::scheduling::context::{
        ContextId, QuantumTechnology, ResourceCapability, SchedulingContext, SchedulingTarget,
        TargetId, TargetRevision, TimingCapability, TimingResolution,
    };
    use crate::quantum::scheduling::types::Duration;

    /// Five operations: 1 -> 2 -> 4 and 1 -> 3 -> 4 (durations 10, 30, 5,
    /// 10), plus 5 (duration 5) on its own. The target offers a one-unit
    /// `readout` resource.
    pub fn diamond_context() -> SchedulingContext {
        let one = NonZeroU64::new(1).expect("one is non-zero");
        let target = SchedulingTarget::new(
            TargetId::new("placement").expect("valid target"),
            TargetRevision::new(one),
            QuantumTechnology::Hybrid,
            TimingCapability::new(TimingResolution::new(1, one).expect("valid resolution")),
        )
        .with_resource(ResourceCapability::new("readout", 1).expect("valid resource"))
        .expect("resource is accepted");

        SchedulingContext::new(ContextId::new("placement").expect("valid id"), target)
            // 1 -> 2 -> 4, 1 -> 3 -> 4, and 5 on its own.
            .with_operation(1, Duration::new(10))
            .with_operation(2, Duration::new(30))
            .with_operation(3, Duration::new(5))
            .with_operation(4, Duration::new(10))
            .with_operation(5, Duration::new(5))
            .with_dependency(2, 1)
            .with_dependency(3, 1)
            .with_dependency(4, 2)
            .with_dependency(4, 3)
    }

    /// Returns the start and finish of one operation in a result.
    pub fn span(
        artifact: &crate::quantum::scheduling::result::SchedulingResult,
        operation: u64,
    ) -> (u128, u128) {
        let scheduled = artifact
            .operation(crate::quantum::ir::core::identity::OperationId::new(
                operation,
            ))
            .expect("operation is scheduled");

        (scheduled.start().value(), scheduled.end().value())
    }
}
