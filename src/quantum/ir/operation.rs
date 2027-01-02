//! Canonical IR operations.
//!
//! An [`Operation`] is one instruction of the quantum IR: a stable
//! [`OperationId`] plus an [`OperationBody`] that says what the instruction
//! does. Circuits, programs, validation and analysis all speak this one type.
//!
//! # Ownership
//!
//! This module owns operation structure only. Gate semantics belong to
//! `quantum::ir::gate`, measurement semantics to `quantum::ir::measurement`,
//! and the meaning of pulses, waveforms, frames, channels, schedules,
//! resources, capabilities and extensions to the registries that own those
//! identities. An operation records which of them it refers to.
//!
//! # Local validity
//!
//! [`Operation::new`] checks everything that can be checked without the
//! enclosing circuit or program:
//!
//! - gates and measurements pass their own validation;
//! - qubit lists that must not be empty are not empty;
//! - no qubit list names the same qubit twice;
//! - a conditional operation does not target itself.
//!
//! Namespace bounds (is qubit 7 declared?) and cross-operation references
//! (does the conditional's target exist?) are the job of
//! [`OperationSequence::validate`] and the validation layer.

use std::collections::BTreeSet;
use std::fmt;

use crate::quantum::ir::classical::ClassicalBitId;
use crate::quantum::ir::core::identity::{
    CapabilityId, ChannelId, ExtensionId, FrameId, OperationId, PulseId, ResourceId, ScheduleId,
    WaveformId,
};
use crate::quantum::ir::gate::{Gate, GateError, GateKind};
use crate::quantum::ir::measurement::{Measurement, MeasurementError};
use crate::quantum::ir::qubit::QubitId;

// =============================================================================
// Errors
// =============================================================================

/// Result type for operation construction and sequence editing.
pub type OperationResult<T> = Result<T, OperationError>;

/// Why an operation or an operation sequence is not well formed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationError {
    /// The operation's gate failed gate validation.
    InvalidGate {
        /// Operation that holds the gate.
        operation: OperationId,
        /// Gate-level reason.
        error: GateError,
    },

    /// The operation's measurement failed measurement validation.
    InvalidMeasurement {
        /// Operation that holds the measurement.
        operation: OperationId,
        /// Measurement-level reason.
        error: MeasurementError,
    },

    /// An operation that must name qubits names none.
    EmptyQubitList {
        /// Offending operation.
        operation: OperationId,
        /// Operation class, such as `barrier`.
        class: OperationClass,
    },

    /// A qubit list names the same qubit more than once.
    DuplicateQubit {
        /// Offending operation.
        operation: OperationId,
        /// Repeated qubit.
        qubit: QubitId,
    },

    /// A conditional operation names itself as its target.
    SelfConditional {
        /// Offending operation.
        operation: OperationId,
    },

    /// Two operations in one sequence share an identity.
    DuplicateOperation {
        /// Repeated identity.
        operation: OperationId,
    },

    /// A conditional operation targets an identity that is not in the
    /// sequence.
    UnknownTarget {
        /// Conditional operation.
        operation: OperationId,
        /// Missing target.
        target: OperationId,
    },

    /// A sequence position is past the end.
    IndexOutOfRange {
        /// Requested position.
        index: usize,
        /// Sequence length.
        len: usize,
    },
}

impl fmt::Display for OperationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidGate { operation, error } => {
                write!(
                    formatter,
                    "operation {operation} has an invalid gate: {error}"
                )
            }
            Self::InvalidMeasurement { operation, error } => {
                write!(
                    formatter,
                    "operation {operation} has an invalid measurement: {error}"
                )
            }
            Self::EmptyQubitList { operation, class } => {
                write!(
                    formatter,
                    "{class} operation {operation} must name at least one qubit"
                )
            }
            Self::DuplicateQubit { operation, qubit } => {
                write!(formatter, "operation {operation} names qubit {qubit} twice")
            }
            Self::SelfConditional { operation } => {
                write!(
                    formatter,
                    "conditional operation {operation} targets itself"
                )
            }
            Self::DuplicateOperation { operation } => {
                write!(formatter, "operation identity {operation} appears twice")
            }
            Self::UnknownTarget { operation, target } => write!(
                formatter,
                "conditional operation {operation} targets unknown operation {target}"
            ),
            Self::IndexOutOfRange { index, len } => write!(
                formatter,
                "operation position {index} is outside a sequence of {len}"
            ),
        }
    }
}

impl std::error::Error for OperationError {}

// =============================================================================
// Condition
// =============================================================================

/// Classical condition that guards a conditional operation: run the target
/// when `bit` holds `value`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OperationCondition {
    bit: ClassicalBitId,
    value: bool,
}

impl OperationCondition {
    /// Creates a condition on `bit` holding `value`.
    #[must_use]
    pub const fn new(bit: ClassicalBitId, value: bool) -> Self {
        Self { bit, value }
    }

    /// Creates a condition that holds when `bit` is 1.
    #[must_use]
    pub const fn when_true(bit: ClassicalBitId) -> Self {
        Self::new(bit, true)
    }

    /// Creates a condition that holds when `bit` is 0.
    #[must_use]
    pub const fn when_false(bit: ClassicalBitId) -> Self {
        Self::new(bit, false)
    }

    /// Returns the classical bit the condition reads.
    #[must_use]
    pub const fn bit(self) -> ClassicalBitId {
        self.bit
    }

    /// Returns the value the bit must hold.
    #[must_use]
    pub const fn value(self) -> bool {
        self.value
    }

    /// Returns whether the condition holds for a bit holding `observed`.
    #[must_use]
    pub const fn is_satisfied_by(self, observed: bool) -> bool {
        observed == self.value
    }
}

impl fmt::Display for OperationCondition {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "if {} == {}", self.bit, u8::from(self.value))
    }
}

// =============================================================================
// Class
// =============================================================================

/// Coarse kind of an operation, one per [`OperationBody`] variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OperationClass {
    /// Logical gate.
    Gate,
    /// Measurement.
    Measurement,
    /// Qubit reset.
    Reset,
    /// Scheduling barrier.
    Barrier,
    /// Timed delay.
    Delay,
    /// Pulse playback.
    Pulse,
    /// Waveform playback.
    Waveform,
    /// Frame change.
    FrameChange,
    /// Channel operation.
    Channel,
    /// Classical assignment.
    ClassicalAssign,
    /// Classically conditioned operation.
    Conditional,
    /// Qubit allocation.
    Allocation,
    /// Qubit release.
    Release,
    /// Logical-encoding resource operation.
    Logical,
    /// Analog-model resource operation.
    Analog,
    /// Annealing-model resource operation.
    Annealing,
    /// Schedule reference.
    Schedule,
    /// Capability requirement.
    Capability,
    /// Extension-defined operation.
    Extension,
}

impl OperationClass {
    /// Returns the stable lowercase name of the class.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gate => "gate",
            Self::Measurement => "measurement",
            Self::Reset => "reset",
            Self::Barrier => "barrier",
            Self::Delay => "delay",
            Self::Pulse => "pulse",
            Self::Waveform => "waveform",
            Self::FrameChange => "frame change",
            Self::Channel => "channel",
            Self::ClassicalAssign => "classical assignment",
            Self::Conditional => "conditional",
            Self::Allocation => "qubit allocation",
            Self::Release => "qubit release",
            Self::Logical => "logical",
            Self::Analog => "analog",
            Self::Annealing => "annealing",
            Self::Schedule => "schedule",
            Self::Capability => "capability",
            Self::Extension => "extension",
        }
    }

    /// Returns whether operations of this class act on qubit state.
    #[must_use]
    pub const fn is_quantum(self) -> bool {
        matches!(
            self,
            Self::Gate | Self::Measurement | Self::Reset | Self::Allocation | Self::Release
        )
    }
}

impl fmt::Display for OperationClass {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

// =============================================================================
// Body
// =============================================================================

/// What an operation does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationBody {
    /// Apply a logical gate.
    Gate(Gate),
    /// Measure into a classical bit.
    Measurement(Measurement),
    /// Reset one qubit to `|0⟩`.
    Reset {
        /// Qubit to reset.
        qubit: QubitId,
    },
    /// Keep operations from moving across this point on the listed qubits.
    Barrier {
        /// Qubits the barrier spans.
        qubits: Vec<QubitId>,
    },
    /// Idle the listed qubits for the duration a schedule entry defines.
    Delay {
        /// Qubits that idle.
        qubits: Vec<QubitId>,
        /// Schedule entry holding the delay's duration.
        schedule: ScheduleId,
    },
    /// Play a pulse.
    Pulse {
        /// Pulse definition.
        pulse: PulseId,
    },
    /// Play a waveform.
    Waveform {
        /// Waveform definition.
        waveform: WaveformId,
    },
    /// Change a frame (phase or frequency).
    FrameChange {
        /// Frame that changes.
        frame: FrameId,
    },
    /// Operate on a channel.
    Channel {
        /// Channel used.
        channel: ChannelId,
    },
    /// Write a classical bit.
    ClassicalAssign {
        /// Bit written.
        destination: ClassicalBitId,
    },
    /// Run `target` only when `condition` holds.
    Conditional {
        /// Guarding condition.
        condition: OperationCondition,
        /// Operation that runs when the condition holds.
        target: OperationId,
    },
    /// Bring qubits into use.
    AllocateQubits {
        /// Qubits allocated.
        qubits: Vec<QubitId>,
    },
    /// Take qubits out of use.
    ReleaseQubits {
        /// Qubits released.
        qubits: Vec<QubitId>,
    },
    /// Logical-encoding resource operation.
    Logical {
        /// Resource acted on.
        resource: ResourceId,
    },
    /// Analog-model resource operation.
    Analog {
        /// Resource acted on.
        resource: ResourceId,
    },
    /// Annealing-model resource operation.
    Annealing {
        /// Resource acted on.
        resource: ResourceId,
    },
    /// Reference to a schedule.
    Schedule {
        /// Schedule referenced.
        schedule: ScheduleId,
    },
    /// Requirement on a target capability.
    Capability {
        /// Capability required.
        capability: CapabilityId,
    },
    /// Extension-defined operation.
    Extension {
        /// Extension that defines the operation.
        extension: ExtensionId,
    },
}

impl OperationBody {
    /// Returns the body's class.
    #[must_use]
    pub const fn class(&self) -> OperationClass {
        match self {
            Self::Gate(_) => OperationClass::Gate,
            Self::Measurement(_) => OperationClass::Measurement,
            Self::Reset { .. } => OperationClass::Reset,
            Self::Barrier { .. } => OperationClass::Barrier,
            Self::Delay { .. } => OperationClass::Delay,
            Self::Pulse { .. } => OperationClass::Pulse,
            Self::Waveform { .. } => OperationClass::Waveform,
            Self::FrameChange { .. } => OperationClass::FrameChange,
            Self::Channel { .. } => OperationClass::Channel,
            Self::ClassicalAssign { .. } => OperationClass::ClassicalAssign,
            Self::Conditional { .. } => OperationClass::Conditional,
            Self::AllocateQubits { .. } => OperationClass::Allocation,
            Self::ReleaseQubits { .. } => OperationClass::Release,
            Self::Logical { .. } => OperationClass::Logical,
            Self::Analog { .. } => OperationClass::Analog,
            Self::Annealing { .. } => OperationClass::Annealing,
            Self::Schedule { .. } => OperationClass::Schedule,
            Self::Capability { .. } => OperationClass::Capability,
            Self::Extension { .. } => OperationClass::Extension,
        }
    }

    /// Returns the logical qubits the body touches, in operand order.
    #[must_use]
    pub fn qubits_vec(&self) -> Vec<QubitId> {
        match self {
            Self::Gate(gate) => gate.qubits().to_vec(),
            Self::Measurement(measurement) => measurement.qubits(),
            Self::Reset { qubit } => vec![*qubit],
            Self::Barrier { qubits }
            | Self::Delay { qubits, .. }
            | Self::AllocateQubits { qubits }
            | Self::ReleaseQubits { qubits } => qubits.clone(),
            Self::Pulse { .. }
            | Self::Waveform { .. }
            | Self::FrameChange { .. }
            | Self::Channel { .. }
            | Self::ClassicalAssign { .. }
            | Self::Conditional { .. }
            | Self::Logical { .. }
            | Self::Analog { .. }
            | Self::Annealing { .. }
            | Self::Schedule { .. }
            | Self::Capability { .. }
            | Self::Extension { .. } => Vec::new(),
        }
    }

    /// Returns the classical bit indices the body reads or writes, sorted
    /// and without repeats.
    #[must_use]
    pub fn classical_bits_vec(&self) -> Vec<usize> {
        let mut bits = BTreeSet::new();

        match self {
            Self::Gate(gate) => {
                if let Some(target) = gate.classical_target() {
                    bits.insert(target);
                }
            }
            Self::Measurement(measurement) => {
                bits.insert(measurement.classical_bit().index());
            }
            Self::ClassicalAssign { destination } => {
                bits.insert(destination.index());
            }
            Self::Conditional { condition, .. } => {
                bits.insert(condition.bit().index());
            }
            _ => {}
        }

        bits.into_iter().collect()
    }
}

// =============================================================================
// Operation
// =============================================================================

/// One locally valid IR instruction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operation {
    id: OperationId,
    body: OperationBody,
    classical_bits: Vec<usize>,
}

impl Operation {
    /// Creates an operation after checking its local validity (see the
    /// module documentation).
    ///
    /// # Errors
    ///
    /// Returns an [`OperationError`] when the gate or measurement is invalid,
    /// a required qubit list is empty, a qubit list repeats a qubit, or a
    /// conditional targets itself.
    pub fn new(id: OperationId, body: OperationBody) -> OperationResult<Self> {
        let classical_bits = body.classical_bits_vec();
        let operation = Self {
            id,
            body,
            classical_bits,
        };
        operation.validate()?;
        Ok(operation)
    }

    /// Returns a copy, under the same identity, with every qubit operand
    /// relabelled by `map`.
    ///
    /// Gates (with any measurement they carry), measurements, resets,
    /// barriers, delays, allocations and releases are relabelled. Bodies that
    /// name no qubit are kept as they are. A layout or routing pass uses this
    /// to move an operation onto physical qubits.
    ///
    /// # Errors
    ///
    /// Returns an [`OperationError`] when the relabelled operation is
    /// invalid, for example when `map` sends two operands to one qubit.
    pub fn with_qubits_mapped<F>(&self, map: F) -> OperationResult<Self>
    where
        F: Fn(QubitId) -> QubitId,
    {
        let id = self.id;
        let map_list = |qubits: &[QubitId]| qubits.iter().copied().map(&map).collect::<Vec<_>>();

        let body = match &self.body {
            OperationBody::Gate(gate) => {
                let measurement = gate
                    .measurement()
                    .map(|measurement| measurement.with_qubits_mapped(&map))
                    .transpose()
                    .map_err(|error| OperationError::InvalidMeasurement {
                        operation: id,
                        error,
                    })?;

                let mapped = Gate::new(
                    gate.kind(),
                    map_list(gate.qubits()),
                    gate.parameters().to_vec(),
                    gate.classical_target(),
                    measurement,
                )
                .map_err(|error| OperationError::InvalidGate {
                    operation: id,
                    error,
                })?;

                OperationBody::Gate(mapped)
            }
            OperationBody::Measurement(measurement) => {
                OperationBody::Measurement(measurement.with_qubits_mapped(&map).map_err(
                    |error| OperationError::InvalidMeasurement {
                        operation: id,
                        error,
                    },
                )?)
            }
            OperationBody::Reset { qubit } => OperationBody::Reset { qubit: map(*qubit) },
            OperationBody::Barrier { qubits } => OperationBody::Barrier {
                qubits: map_list(qubits),
            },
            OperationBody::Delay { qubits, schedule } => OperationBody::Delay {
                qubits: map_list(qubits),
                schedule: *schedule,
            },
            OperationBody::AllocateQubits { qubits } => OperationBody::AllocateQubits {
                qubits: map_list(qubits),
            },
            OperationBody::ReleaseQubits { qubits } => OperationBody::ReleaseQubits {
                qubits: map_list(qubits),
            },
            other => other.clone(),
        };

        Self::new(id, body)
    }

    /// Returns this operation in gate form, for consumers that read a
    /// circuit as a gate list (hardware adapters, exporters, simulators).
    ///
    /// Gates are returned as they are; measurements, resets and barriers are
    /// returned as the equivalent `measure`, `reset` and `barrier` gates.
    /// Every other body has no gate form and gives `Ok(None)`.
    ///
    /// # Errors
    ///
    /// Returns an [`OperationError`] when the gate form cannot be built.
    pub fn to_gate(&self) -> OperationResult<Option<Gate>> {
        let id = self.id;
        let invalid = |error| OperationError::InvalidGate {
            operation: id,
            error,
        };

        match &self.body {
            OperationBody::Gate(gate) => Ok(Some(gate.clone())),
            OperationBody::Measurement(measurement) => Gate::measure(measurement.clone())
                .map(Some)
                .map_err(invalid),
            OperationBody::Reset { qubit } => Gate::reset(*qubit).map(Some).map_err(invalid),
            OperationBody::Barrier { qubits } => {
                Gate::barrier(qubits.clone()).map(Some).map_err(invalid)
            }
            _ => Ok(None),
        }
    }

    /// Creates a gate operation.
    ///
    /// # Errors
    ///
    /// Returns an [`OperationError`] when the gate is invalid.
    pub fn gate(id: OperationId, gate: Gate) -> OperationResult<Self> {
        Self::new(id, OperationBody::Gate(gate))
    }

    /// Creates a measurement operation.
    ///
    /// # Errors
    ///
    /// Returns an [`OperationError`] when the measurement is invalid.
    pub fn measurement(id: OperationId, measurement: Measurement) -> OperationResult<Self> {
        Self::new(id, OperationBody::Measurement(measurement))
    }

    /// Creates a reset of one qubit.
    ///
    /// # Errors
    ///
    /// This cannot fail today; it returns a result like every constructor.
    pub fn reset(id: OperationId, qubit: QubitId) -> OperationResult<Self> {
        Self::new(id, OperationBody::Reset { qubit })
    }

    /// Creates a barrier over `qubits`.
    ///
    /// # Errors
    ///
    /// Returns an [`OperationError`] when `qubits` is empty or repeats a
    /// qubit.
    pub fn barrier(id: OperationId, qubits: Vec<QubitId>) -> OperationResult<Self> {
        Self::new(id, OperationBody::Barrier { qubits })
    }

    /// Creates a pulse playback.
    ///
    /// # Errors
    ///
    /// This cannot fail today; it returns a result like every constructor.
    pub fn pulse(id: OperationId, pulse: PulseId) -> OperationResult<Self> {
        Self::new(id, OperationBody::Pulse { pulse })
    }

    /// Creates an operation that runs `target` when `condition` holds.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::SelfConditional`] when `target` is `id`.
    pub fn conditional(
        id: OperationId,
        condition: OperationCondition,
        target: OperationId,
    ) -> OperationResult<Self> {
        Self::new(id, OperationBody::Conditional { condition, target })
    }

    /// Returns the stable identity.
    #[must_use]
    pub const fn id(&self) -> OperationId {
        self.id
    }

    /// Returns the body.
    #[must_use]
    pub const fn body(&self) -> &OperationBody {
        &self.body
    }

    /// Returns the class.
    #[must_use]
    pub const fn class(&self) -> OperationClass {
        self.body.class()
    }

    /// Returns the logical qubits touched, in operand order.
    #[must_use]
    pub fn qubits(&self) -> Vec<QubitId> {
        self.body.qubits_vec()
    }

    /// Returns the classical bit indices read or written, sorted and without
    /// repeats.
    #[must_use]
    pub fn classical_bits(&self) -> &[usize] {
        &self.classical_bits
    }

    /// Returns the guarding condition of a conditional operation.
    #[must_use]
    pub const fn condition(&self) -> Option<&OperationCondition> {
        match &self.body {
            OperationBody::Conditional { condition, .. } => Some(condition),
            _ => None,
        }
    }

    /// Returns the gate of a gate operation.
    #[must_use]
    pub const fn as_gate(&self) -> Option<&Gate> {
        match &self.body {
            OperationBody::Gate(gate) => Some(gate),
            _ => None,
        }
    }

    /// Returns the measurement of a measurement operation, including a gate
    /// that carries measurement semantics.
    #[must_use]
    pub const fn as_measurement(&self) -> Option<&Measurement> {
        match &self.body {
            OperationBody::Measurement(measurement) => Some(measurement),
            OperationBody::Gate(gate) => gate.measurement(),
            _ => None,
        }
    }

    /// Returns the gate kind of a gate operation.
    #[must_use]
    pub const fn gate_kind(&self) -> Option<GateKind> {
        match &self.body {
            OperationBody::Gate(gate) => Some(gate.kind()),
            _ => None,
        }
    }

    /// Returns the gate-level kind of the instruction: the gate kind of a
    /// gate, and [`GateKind::Measure`], [`GateKind::Reset`] or
    /// [`GateKind::Barrier`] for those operations. Delays, pulses, waveforms
    /// and conditionals have no gate-level kind.
    #[must_use]
    pub const fn instruction_kind(&self) -> Option<GateKind> {
        match &self.body {
            OperationBody::Gate(gate) => Some(gate.kind()),
            OperationBody::Measurement(_) => Some(GateKind::Measure),
            OperationBody::Reset { .. } => Some(GateKind::Reset),
            OperationBody::Barrier { .. } => Some(GateKind::Barrier),
            _ => None,
        }
    }

    /// Returns how many logical qubits the operation touches.
    #[must_use]
    pub fn qubit_count(&self) -> usize {
        match &self.body {
            OperationBody::Gate(gate) => gate.qubits().len(),
            OperationBody::Reset { .. } => 1,
            OperationBody::Barrier { qubits }
            | OperationBody::Delay { qubits, .. }
            | OperationBody::AllocateQubits { qubits }
            | OperationBody::ReleaseQubits { qubits } => qubits.len(),
            body => body.qubits_vec().len(),
        }
    }

    /// Returns the classical bit written by a measurement or a gate with a
    /// classical destination.
    #[must_use]
    pub const fn classical_target(&self) -> Option<usize> {
        match &self.body {
            OperationBody::Gate(gate) => gate.classical_target(),
            OperationBody::Measurement(measurement) => Some(measurement.classical_bit().index()),
            OperationBody::ClassicalAssign { destination } => Some(destination.index()),
            _ => None,
        }
    }

    /// Returns whether this is a barrier, as a barrier body or a barrier
    /// gate.
    #[must_use]
    pub const fn is_barrier(&self) -> bool {
        match &self.body {
            OperationBody::Barrier { .. } => true,
            OperationBody::Gate(gate) => gate.kind().is_barrier(),
            _ => false,
        }
    }

    /// Returns whether this is a gate with symbolic or numeric parameters.
    #[must_use]
    pub const fn is_parameterized(&self) -> bool {
        match &self.body {
            OperationBody::Gate(gate) => gate.is_parameterized(),
            _ => false,
        }
    }

    /// Returns whether this is a unitary gate.
    #[must_use]
    pub const fn is_unitary(&self) -> bool {
        match &self.body {
            OperationBody::Gate(gate) => gate.is_unitary(),
            _ => false,
        }
    }

    /// Returns whether this is a gate.
    #[must_use]
    pub const fn is_gate(&self) -> bool {
        matches!(self.body, OperationBody::Gate(_))
    }

    /// Returns whether this measures, as a measurement or a measuring gate.
    #[must_use]
    pub const fn is_measurement(&self) -> bool {
        self.as_measurement().is_some()
    }

    /// Returns whether this is a reset, as a reset body or a reset gate.
    #[must_use]
    pub const fn is_reset(&self) -> bool {
        match &self.body {
            OperationBody::Reset { .. } => true,
            OperationBody::Gate(gate) => gate.kind().is_reset(),
            _ => false,
        }
    }

    /// Returns whether this plays a pulse.
    #[must_use]
    pub const fn is_pulse(&self) -> bool {
        matches!(self.body, OperationBody::Pulse { .. })
    }

    /// Returns whether this is conditional.
    #[must_use]
    pub const fn is_conditional(&self) -> bool {
        matches!(self.body, OperationBody::Conditional { .. })
    }

    /// Checks local validity again (see the module documentation).
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Operation::new`].
    pub fn validate(&self) -> OperationResult<()> {
        let id = self.id;

        match &self.body {
            OperationBody::Gate(gate) => {
                gate.validate()
                    .map_err(|error| OperationError::InvalidGate {
                        operation: id,
                        error,
                    })?;
            }
            OperationBody::Measurement(measurement) => {
                measurement.validate_semantics().map_err(|error| {
                    OperationError::InvalidMeasurement {
                        operation: id,
                        error,
                    }
                })?;
            }
            OperationBody::Barrier { qubits }
            | OperationBody::AllocateQubits { qubits }
            | OperationBody::ReleaseQubits { qubits } => {
                if qubits.is_empty() {
                    return Err(OperationError::EmptyQubitList {
                        operation: id,
                        class: self.class(),
                    });
                }
            }
            OperationBody::Conditional { target, .. } if *target == id => {
                return Err(OperationError::SelfConditional { operation: id });
            }
            _ => {}
        }

        let mut seen = BTreeSet::new();
        for qubit in self.qubits() {
            if !seen.insert(qubit) {
                return Err(OperationError::DuplicateQubit {
                    operation: id,
                    qubit,
                });
            }
        }

        Ok(())
    }
}

impl fmt::Display for Operation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}", self.id, self.class())?;

        let qubits = self.qubits();
        if !qubits.is_empty() {
            formatter.write_str(" [")?;
            for (position, qubit) in qubits.iter().enumerate() {
                if position > 0 {
                    formatter.write_str(", ")?;
                }
                write!(formatter, "{qubit}")?;
            }
            formatter.write_str("]")?;
        }

        if let OperationBody::Conditional { condition, target } = &self.body {
            write!(formatter, " {condition} -> {target}")?;
        }

        Ok(())
    }
}

// =============================================================================
// Sequence
// =============================================================================

/// Ordered operations with unique identities.
///
/// Positions give program order; identities stay stable when operations are
/// inserted or replaced.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OperationSequence {
    operations: Vec<Operation>,
    ids: BTreeSet<OperationId>,
}

impl OperationSequence {
    /// Creates an empty sequence.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            operations: Vec::new(),
            ids: BTreeSet::new(),
        }
    }

    /// Returns the number of operations.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.operations.len()
    }

    /// Returns whether the sequence is empty.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.operations.is_empty()
    }

    /// Returns the operation at `index`.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&Operation> {
        self.operations.get(index)
    }

    /// Returns the operation with identity `id`.
    #[must_use]
    pub fn find(&self, id: OperationId) -> Option<&Operation> {
        if self.ids.contains(&id) {
            self.operations
                .iter()
                .find(|operation| operation.id() == id)
        } else {
            None
        }
    }

    /// Returns whether an operation with identity `id` is present.
    #[must_use]
    pub fn contains(&self, id: OperationId) -> bool {
        self.ids.contains(&id)
    }

    /// Iterates in program order.
    pub fn iter(&self) -> std::slice::Iter<'_, Operation> {
        self.operations.iter()
    }

    /// Returns the operations as a slice, in program order.
    #[must_use]
    pub fn as_slice(&self) -> &[Operation] {
        &self.operations
    }

    /// Appends an operation.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::DuplicateOperation`] when its identity is
    /// already present; the sequence is then unchanged.
    pub fn push(&mut self, operation: Operation) -> OperationResult<()> {
        if !self.ids.insert(operation.id()) {
            return Err(OperationError::DuplicateOperation {
                operation: operation.id(),
            });
        }
        self.operations.push(operation);
        Ok(())
    }

    /// Replaces the operation at `index`, returning the old one.
    ///
    /// The replacement may keep the old identity or take a new one that is
    /// not used elsewhere. On error the sequence is unchanged.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::IndexOutOfRange`] for a bad position and
    /// [`OperationError::DuplicateOperation`] when the new identity belongs to
    /// another operation.
    pub fn replace(&mut self, index: usize, replacement: Operation) -> OperationResult<Operation> {
        let len = self.operations.len();
        let old_id = self
            .operations
            .get(index)
            .map(Operation::id)
            .ok_or(OperationError::IndexOutOfRange { index, len })?;
        let new_id = replacement.id();

        if new_id != old_id && self.ids.contains(&new_id) {
            return Err(OperationError::DuplicateOperation { operation: new_id });
        }

        self.ids.remove(&old_id);
        self.ids.insert(new_id);
        Ok(std::mem::replace(&mut self.operations[index], replacement))
    }

    /// Checks every operation, identity uniqueness and that every
    /// conditional targets an operation in the sequence.
    ///
    /// # Errors
    ///
    /// Returns the first [`OperationError`] found, in program order.
    pub fn validate(&self) -> OperationResult<()> {
        let mut seen = BTreeSet::new();

        for operation in &self.operations {
            operation.validate()?;
            if !seen.insert(operation.id()) {
                return Err(OperationError::DuplicateOperation {
                    operation: operation.id(),
                });
            }
        }

        for operation in &self.operations {
            if let OperationBody::Conditional { target, .. } = operation.body() {
                if !seen.contains(target) {
                    return Err(OperationError::UnknownTarget {
                        operation: operation.id(),
                        target: *target,
                    });
                }
            }
        }

        Ok(())
    }

    /// Consumes the sequence, returning its operations in program order.
    #[must_use]
    pub fn into_vec(self) -> Vec<Operation> {
        self.operations
    }
}

impl<'a> IntoIterator for &'a OperationSequence {
    type Item = &'a Operation;
    type IntoIter = std::slice::Iter<'a, Operation>;

    fn into_iter(self) -> Self::IntoIter {
        self.operations.iter()
    }
}

impl TryFrom<Vec<Operation>> for OperationSequence {
    type Error = OperationError;

    fn try_from(operations: Vec<Operation>) -> OperationResult<Self> {
        let mut sequence = Self::new();
        for operation in operations {
            sequence.push(operation)?;
        }
        Ok(sequence)
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn id(value: u64) -> OperationId {
        OperationId::new(value)
    }

    fn q(index: usize) -> QubitId {
        QubitId::new(index)
    }

    fn c(index: usize) -> ClassicalBitId {
        ClassicalBitId::new(index)
    }

    #[test]
    fn gate_operation_reports_its_qubits() {
        let gate = Gate::simple(GateKind::CX, vec![q(0), q(1)]).expect("valid gate");
        let operation = Operation::gate(id(1), gate).expect("valid operation");

        assert_eq!(operation.class(), OperationClass::Gate);
        assert_eq!(operation.qubits(), vec![q(0), q(1)]);
        assert!(operation.classical_bits().is_empty());
        assert!(operation.is_gate());
    }

    #[test]
    fn measurement_records_its_classical_bit() {
        let operation =
            Operation::measurement(id(2), Measurement::new(q(3), c(5))).expect("valid measurement");

        assert!(operation.is_measurement());
        assert_eq!(operation.qubits(), vec![q(3)]);
        assert_eq!(operation.classical_bits(), &[5]);
    }

    #[test]
    fn barrier_needs_distinct_qubits() {
        assert!(matches!(
            Operation::barrier(id(1), Vec::new()),
            Err(OperationError::EmptyQubitList { .. })
        ));
        assert!(matches!(
            Operation::barrier(id(1), vec![q(1), q(1)]),
            Err(OperationError::DuplicateQubit { qubit, .. }) if qubit == q(1)
        ));
        assert!(Operation::barrier(id(1), vec![q(0), q(1)]).is_ok());
    }

    #[test]
    fn conditional_cannot_target_itself() {
        let condition = OperationCondition::when_true(c(0));

        assert!(matches!(
            Operation::conditional(id(4), condition, id(4)),
            Err(OperationError::SelfConditional { .. })
        ));

        let operation = Operation::conditional(id(4), condition, id(3)).expect("valid conditional");
        assert_eq!(operation.condition(), Some(&condition));
        assert_eq!(operation.classical_bits(), &[0]);
    }

    #[test]
    fn condition_reports_bit_and_value() {
        let condition = OperationCondition::when_false(c(2));

        assert_eq!(condition.bit(), c(2));
        assert!(!condition.value());
        assert!(condition.is_satisfied_by(false));
        assert!(!condition.is_satisfied_by(true));
    }

    #[test]
    fn sequence_rejects_duplicate_ids_and_keeps_state() {
        let mut sequence = OperationSequence::new();
        sequence
            .push(Operation::reset(id(1), q(0)).expect("reset"))
            .expect("first push");

        assert!(matches!(
            sequence.push(Operation::reset(id(1), q(1)).expect("reset")),
            Err(OperationError::DuplicateOperation { .. })
        ));
        assert_eq!(sequence.len(), 1);
    }

    #[test]
    fn replace_is_atomic() {
        let mut sequence = OperationSequence::try_from(vec![
            Operation::reset(id(1), q(0)).expect("reset"),
            Operation::reset(id(2), q(1)).expect("reset"),
        ])
        .expect("distinct ids");

        assert!(matches!(
            sequence.replace(1, Operation::reset(id(1), q(2)).expect("reset")),
            Err(OperationError::DuplicateOperation { .. })
        ));
        assert_eq!(sequence.get(1).map(Operation::id), Some(id(2)));

        let old = sequence
            .replace(1, Operation::reset(id(9), q(2)).expect("reset"))
            .expect("fresh id");
        assert_eq!(old.id(), id(2));
        assert!(sequence.contains(id(9)));
        assert!(!sequence.contains(id(2)));

        assert!(matches!(
            sequence.replace(5, Operation::reset(id(7), q(0)).expect("reset")),
            Err(OperationError::IndexOutOfRange { index: 5, len: 2 })
        ));
    }

    #[test]
    fn sequence_validation_checks_conditional_targets() {
        let condition = OperationCondition::when_true(c(0));
        let mut sequence = OperationSequence::new();
        sequence
            .push(Operation::conditional(id(2), condition, id(1)).expect("conditional"))
            .expect("push");

        assert!(matches!(
            sequence.validate(),
            Err(OperationError::UnknownTarget { .. })
        ));

        sequence
            .push(Operation::reset(id(1), q(0)).expect("reset"))
            .expect("push");
        assert!(sequence.validate().is_ok());
    }

    #[test]
    fn display_names_class_qubits_and_condition() {
        let operation = Operation::barrier(id(3), vec![q(0), q(2)]).expect("barrier");
        let text = operation.to_string();

        assert!(text.contains("barrier"));
        assert!(text.contains(&q(2).to_string()));
    }
}
