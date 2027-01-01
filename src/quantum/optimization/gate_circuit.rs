//! Gate-level working circuit used by optimization passes.
//!
//! The canonical IR circuit ([`QuantumCircuit`]) stores operations: gates,
//! measurements, resets, barriers, delays, pulses and conditionals, each
//! with a stable operation identity. Optimization passes rewrite runs of
//! unitary gates, so they work on a [`GateCircuit`]: an ordered list of
//! [`Gate`]s over the same qubit and classical namespace, with the source
//! circuit's identity, version, metadata and limits.
//!
//! [`GateCircuitSegments`] converts an IR circuit losslessly:
//!
//! - every maximal run of unitary gate operations becomes one
//!   [`GateCircuit`] that passes may rewrite;
//! - every other operation is kept as it is, as an opaque boundary that no
//!   pass moves a gate across.
//!
//! Treating non-unitary and timing operations as hard boundaries is always
//! sound: a rewrite inside one run never changes what happens before a
//! measurement, reset, barrier, delay or classical branch.
//!
//! This module uses safe Rust only.

use std::fmt;

use crate::quantum::ir::gate::Gate;
use crate::quantum::ir::identity::{CircuitId, IrVersion, OperationId};
use crate::quantum::ir::limits::QuantumIrLimits;
use crate::quantum::ir::model::circuit::{
    CircuitError, CircuitMetadata, CircuitResult, QuantumCircuit,
};
use crate::quantum::ir::operation::{Operation, OperationBody, OperationError};

/// Ordered list of gates over a fixed qubit and classical-bit namespace.
#[derive(Clone, PartialEq, Eq)]
pub struct GateCircuit {
    id: CircuitId,
    version: IrVersion,
    num_qubits: usize,
    num_classical_bits: usize,
    gates: Vec<Gate>,
    limits: QuantumIrLimits,
    metadata: CircuitMetadata,
}

impl fmt::Debug for GateCircuit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GateCircuit")
            .field("id", &self.id)
            .field("num_qubits", &self.num_qubits)
            .field("num_classical_bits", &self.num_classical_bits)
            .field("gates", &self.gates)
            .finish_non_exhaustive()
    }
}

impl GateCircuit {
    /// Creates an empty circuit with the default IR limits.
    ///
    /// # Errors
    ///
    /// Returns a [`CircuitError`] when the namespace exceeds the limits.
    pub fn new(num_qubits: usize, num_classical_bits: usize) -> CircuitResult<Self> {
        Self::with_limits(num_qubits, num_classical_bits, QuantumIrLimits::default())
    }

    /// Creates an empty circuit with explicit limits.
    ///
    /// # Errors
    ///
    /// Returns a [`CircuitError`] when the limits are invalid or the
    /// namespace exceeds them.
    pub fn with_limits(
        num_qubits: usize,
        num_classical_bits: usize,
        limits: QuantumIrLimits,
    ) -> CircuitResult<Self> {
        Self::with_identity(CircuitId::new(0), num_qubits, num_classical_bits, limits)
    }

    /// Creates an empty circuit with an explicit identity and limits.
    ///
    /// # Errors
    ///
    /// Returns a [`CircuitError`] when the limits are invalid or the
    /// namespace exceeds them.
    pub fn with_identity(
        id: CircuitId,
        num_qubits: usize,
        num_classical_bits: usize,
        limits: QuantumIrLimits,
    ) -> CircuitResult<Self> {
        limits.validate()?;
        limits.check_qubits(num_qubits)?;
        limits.check_classical_bits(num_classical_bits)?;

        Ok(Self {
            id,
            version: IrVersion::CURRENT,
            num_qubits,
            num_classical_bits,
            gates: Vec::new(),
            limits,
            metadata: CircuitMetadata::new(),
        })
    }

    /// Creates a circuit from gates with the default IR limits.
    ///
    /// # Errors
    ///
    /// Returns a [`CircuitError`] when a gate is invalid for the namespace or
    /// the gate count exceeds the limits.
    pub fn from_operations(
        num_qubits: usize,
        num_classical_bits: usize,
        gates: Vec<Gate>,
    ) -> CircuitResult<Self> {
        Self::from_operations_with_limits(
            num_qubits,
            num_classical_bits,
            gates,
            QuantumIrLimits::default(),
        )
    }

    /// Creates a circuit from gates with explicit limits.
    ///
    /// # Errors
    ///
    /// Returns a [`CircuitError`] when a gate is invalid for the namespace or
    /// the gate count exceeds the limits.
    pub fn from_operations_with_limits(
        num_qubits: usize,
        num_classical_bits: usize,
        gates: Vec<Gate>,
        limits: QuantumIrLimits,
    ) -> CircuitResult<Self> {
        let mut circuit = Self::with_limits(num_qubits, num_classical_bits, limits)?;

        circuit.limits.check_operations(gates.len())?;

        for (index, gate) in gates.iter().enumerate() {
            circuit.validate_gate_at(index, gate)?;
        }

        circuit.gates = gates;

        Ok(circuit)
    }

    /// Returns the circuit identity.
    #[must_use]
    pub const fn id(&self) -> CircuitId {
        self.id
    }

    /// Sets the circuit identity.
    pub const fn set_id(&mut self, id: CircuitId) {
        self.id = id;
    }

    /// Returns the IR version.
    #[must_use]
    pub const fn version(&self) -> IrVersion {
        self.version
    }

    /// Sets the IR version.
    ///
    /// # Errors
    ///
    /// Returns [`CircuitError::UnsupportedVersion`] when the current
    /// implementation cannot represent `version`.
    pub const fn set_version(&mut self, version: IrVersion) -> CircuitResult<()> {
        if !version.is_supported_by_current() {
            return Err(CircuitError::UnsupportedVersion { version });
        }

        self.version = version;
        Ok(())
    }

    /// Returns the circuit metadata.
    #[must_use]
    pub const fn metadata(&self) -> &CircuitMetadata {
        &self.metadata
    }

    /// Replaces the circuit metadata.
    ///
    /// # Errors
    ///
    /// Returns a [`CircuitError`] when the metadata is invalid.
    pub fn set_metadata(&mut self, metadata: CircuitMetadata) -> CircuitResult<()> {
        metadata.validate()?;
        self.metadata = metadata;
        Ok(())
    }

    /// Returns the resource limits.
    #[must_use]
    pub const fn limits(&self) -> &QuantumIrLimits {
        &self.limits
    }

    /// Returns the number of logical qubits.
    #[must_use]
    pub const fn num_qubits(&self) -> usize {
        self.num_qubits
    }

    /// Returns the number of classical bits.
    #[must_use]
    pub const fn num_classical_bits(&self) -> usize {
        self.num_classical_bits
    }

    /// Returns the number of gates.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.gates.len()
    }

    /// Returns whether the circuit has no gates.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.gates.is_empty()
    }

    /// Returns the gates in program order.
    #[must_use]
    pub fn operations(&self) -> &[Gate] {
        &self.gates
    }

    /// Returns the gate at `index`.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&Gate> {
        self.gates.get(index)
    }

    /// Returns the first gate.
    #[must_use]
    pub fn first(&self) -> Option<&Gate> {
        self.gates.first()
    }

    /// Returns the last gate.
    #[must_use]
    pub fn last(&self) -> Option<&Gate> {
        self.gates.last()
    }

    /// Appends a gate.
    ///
    /// # Errors
    ///
    /// Returns a [`CircuitError`] when the gate is invalid for the namespace
    /// or the gate count would exceed the limits.
    pub fn push(&mut self, gate: Gate) -> CircuitResult<()> {
        let requested = self
            .gates
            .len()
            .checked_add(1)
            .ok_or(CircuitError::OperationCountOverflow)?;

        self.limits.check_operations(requested)?;
        self.validate_gate_at(self.gates.len(), &gate)?;
        self.gates.push(gate);

        Ok(())
    }

    /// Inserts a gate before `index`.
    ///
    /// # Errors
    ///
    /// Returns a [`CircuitError`] when `index` is past the end, the gate is
    /// invalid, or the gate count would exceed the limits.
    pub fn insert(&mut self, index: usize, gate: Gate) -> CircuitResult<()> {
        if index > self.gates.len() {
            return Err(CircuitError::OperationOutOfRange {
                index,
                len: self.gates.len(),
            });
        }

        let requested = self
            .gates
            .len()
            .checked_add(1)
            .ok_or(CircuitError::OperationCountOverflow)?;

        self.limits.check_operations(requested)?;
        self.validate_gate_at(index, &gate)?;
        self.gates.insert(index, gate);

        Ok(())
    }

    /// Removes and returns the gate at `index`.
    ///
    /// # Errors
    ///
    /// Returns [`CircuitError::OperationOutOfRange`] when `index` is past the
    /// end.
    pub fn remove(&mut self, index: usize) -> CircuitResult<Gate> {
        if index >= self.gates.len() {
            return Err(CircuitError::OperationOutOfRange {
                index,
                len: self.gates.len(),
            });
        }

        Ok(self.gates.remove(index))
    }

    /// Replaces the gate at `index` and returns the previous gate.
    ///
    /// # Errors
    ///
    /// Returns a [`CircuitError`] when `index` is past the end or the gate is
    /// invalid for the namespace.
    pub fn replace(&mut self, index: usize, gate: Gate) -> CircuitResult<Gate> {
        if index >= self.gates.len() {
            return Err(CircuitError::OperationOutOfRange {
                index,
                len: self.gates.len(),
            });
        }

        self.validate_gate_at(index, &gate)?;

        Ok(std::mem::replace(&mut self.gates[index], gate))
    }

    /// Removes every gate, keeping the namespace, identity and metadata.
    pub fn clear(&mut self) {
        self.gates.clear();
    }

    /// Takes the gates out, leaving the circuit empty.
    #[must_use]
    pub fn take_operations(&mut self) -> Vec<Gate> {
        std::mem::take(&mut self.gates)
    }

    /// Replaces every gate at once and returns the previous gates.
    ///
    /// Every new gate is checked before anything changes, so on error the
    /// circuit is left exactly as it was.
    ///
    /// # Errors
    ///
    /// Returns a [`CircuitError`] when the gate count exceeds the limits or a
    /// gate is invalid for the namespace.
    pub fn replace_operations(&mut self, gates: Vec<Gate>) -> CircuitResult<Vec<Gate>> {
        self.limits.check_operations(gates.len())?;

        for (index, gate) in gates.iter().enumerate() {
            self.validate_gate_at(index, gate)?;
        }

        Ok(std::mem::replace(&mut self.gates, gates))
    }

    /// Validates the whole circuit.
    ///
    /// # Errors
    ///
    /// Returns a [`CircuitError`] when the limits are violated or any gate is
    /// invalid for the namespace.
    pub fn validate(&self) -> CircuitResult<()> {
        self.limits.validate()?;
        self.limits.check_qubits(self.num_qubits)?;
        self.limits.check_classical_bits(self.num_classical_bits)?;
        self.limits.check_operations(self.gates.len())?;
        self.metadata.validate()?;

        for (index, gate) in self.gates.iter().enumerate() {
            self.validate_gate_at(index, gate)?;
        }

        Ok(())
    }

    /// # Errors
    ///
    /// Returns a [`CircuitError`] in these cases: the operation itself violates its local invariants; A logical qubit referenced by an operation is outside this circuit's logical namespace; an operation references a classical bit outside the circuit namespace; or when `validate` fails.
    #[allow(
        clippy::large_enum_variant,
        reason = "built once per job and moved, never stored in bulk"
    )]
    pub fn validate_gate_at(&self, index: usize, gate: &Gate) -> CircuitResult<()> {
        let operation = OperationId::new(u64::try_from(index).unwrap_or(u64::MAX));

        gate.validate().map_err(|error| {
            CircuitError::InvalidOperation(OperationError::InvalidGate { operation, error })
        })?;

        for &qubit in gate.qubits() {
            if qubit.index() >= self.num_qubits {
                return Err(CircuitError::QubitOutOfRange {
                    qubit,
                    num_qubits: self.num_qubits,
                });
            }
        }

        if let Some(bit) = gate.classical_target() {
            if bit >= self.num_classical_bits {
                return Err(CircuitError::ClassicalBitOutOfRange {
                    bit,
                    num_classical_bits: self.num_classical_bits,
                });
            }
        }

        Ok(())
    }
}

/// One piece of an IR circuit split for gate-level optimization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateCircuitSegment {
    /// A maximal run of unitary gates that passes may rewrite.
    Gates(Box<GateCircuit>),

    /// An operation kept exactly as it was; no gate moves across it.
    Boundary(Operation),
}

/// An IR circuit split into rewritable gate runs and fixed boundaries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateCircuitSegments {
    id: CircuitId,
    version: IrVersion,
    num_qubits: usize,
    num_classical_bits: usize,
    limits: QuantumIrLimits,
    metadata: CircuitMetadata,
    segments: Vec<GateCircuitSegment>,
}

impl GateCircuitSegments {
    /// Splits an IR circuit. Unitary gate operations are grouped into runs;
    /// every other operation becomes a boundary.
    ///
    /// # Errors
    ///
    /// Returns a [`CircuitError`] when a gate run cannot be represented.
    pub fn split(circuit: &QuantumCircuit) -> CircuitResult<Self> {
        let mut segments = Vec::new();
        let mut run: Vec<Gate> = Vec::new();

        let flush = |run: &mut Vec<Gate>, segments: &mut Vec<GateCircuitSegment>| {
            if run.is_empty() {
                return Ok(());
            }

            let mut gates = GateCircuit::from_operations_with_limits(
                circuit.num_qubits(),
                circuit.num_classical_bits(),
                std::mem::take(run),
                *circuit.limits(),
            )?;
            gates.set_id(circuit.id());
            gates.set_version(circuit.version())?;
            gates.set_metadata(circuit.metadata().clone())?;
            segments.push(GateCircuitSegment::Gates(Box::new(gates)));

            Ok::<(), CircuitError>(())
        };

        for operation in circuit.operations() {
            match operation.body() {
                OperationBody::Gate(gate) if gate.is_unitary() => run.push(gate.clone()),
                _ => {
                    flush(&mut run, &mut segments)?;
                    segments.push(GateCircuitSegment::Boundary(operation.clone()));
                }
            }
        }

        flush(&mut run, &mut segments)?;

        Ok(Self {
            id: circuit.id(),
            version: circuit.version(),
            num_qubits: circuit.num_qubits(),
            num_classical_bits: circuit.num_classical_bits(),
            limits: *circuit.limits(),
            metadata: circuit.metadata().clone(),
            segments,
        })
    }

    /// Returns the segments in program order.
    #[must_use]
    pub fn segments(&self) -> &[GateCircuitSegment] {
        &self.segments
    }

    /// Returns the segments mutably, so passes can rewrite gate runs.
    pub fn segments_mut(&mut self) -> &mut [GateCircuitSegment] {
        &mut self.segments
    }

    /// Iterates over the rewritable gate runs.
    pub fn gate_runs_mut(&mut self) -> impl Iterator<Item = &mut GateCircuit> {
        self.segments
            .iter_mut()
            .filter_map(|segment| match segment {
                GateCircuitSegment::Gates(gates) => Some(gates.as_mut()),
                GateCircuitSegment::Boundary(_) => None,
            })
    }

    /// Rebuilds an IR circuit. Boundary operations keep their identities;
    /// gates get fresh identities that do not collide with them.
    ///
    /// # Errors
    ///
    /// Returns a [`CircuitError`] when a run changed its namespace or the
    /// rebuilt circuit is invalid.
    pub fn assemble(&self) -> CircuitResult<QuantumCircuit> {
        let mut circuit = QuantumCircuit::try_new_with_limits(
            self.id,
            self.num_qubits,
            self.num_classical_bits,
            self.limits,
        )?;
        circuit.set_metadata(self.metadata.clone())?;

        // Reserve boundary identities first so freshly allocated gate
        // identities never collide with them.
        let mut boundaries = Vec::new();

        for segment in &self.segments {
            if let GateCircuitSegment::Boundary(operation) = segment {
                boundaries.push(operation.id());
            }
        }

        for segment in &self.segments {
            match segment {
                GateCircuitSegment::Gates(gates) => {
                    if gates.num_qubits() != self.num_qubits
                        || gates.num_classical_bits() != self.num_classical_bits
                    {
                        return Err(CircuitError::InvalidCircuit {
                            message: "an optimized gate run changed the circuit namespace",
                        });
                    }

                    for gate in gates.operations() {
                        let mut id = circuit.allocate_operation_id()?;

                        while boundaries.contains(&id) {
                            id = circuit.allocate_operation_id()?;
                        }

                        circuit.append_operation(
                            Operation::gate(id, gate.clone())
                                .map_err(CircuitError::InvalidOperation)?,
                        )?;
                    }
                }
                GateCircuitSegment::Boundary(operation) => {
                    circuit.append_operation(operation.clone())?;
                }
            }
        }

        circuit.validate()?;

        Ok(circuit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantum::ir::QubitId;

    fn q(index: usize) -> QubitId {
        QubitId::new(index)
    }

    #[test]
    fn editing_keeps_the_namespace_checked() {
        let mut circuit = GateCircuit::new(2, 0).expect("circuit");

        circuit.push(Gate::h(q(0)).expect("h")).expect("push h");
        circuit
            .push(Gate::cx(q(0), q(1)).expect("cx"))
            .expect("push cx");
        assert_eq!(circuit.len(), 2);

        assert!(circuit.push(Gate::x(q(2)).expect("x")).is_err());

        let removed = circuit.remove(0).expect("remove");
        assert_eq!(removed, Gate::h(q(0)).expect("h"));
        assert!(circuit.remove(5).is_err());

        circuit
            .replace(0, Gate::cz(q(0), q(1)).expect("cz"))
            .expect("replace");
        assert_eq!(circuit.operations(), &[Gate::cz(q(0), q(1)).expect("cz")]);

        circuit.clear();
        assert!(circuit.is_empty());
    }

    #[test]
    fn split_and_assemble_round_trip() {
        let mut ir = QuantumCircuit::new(CircuitId::new(7), 2, 1).expect("ir circuit");
        ir.append_gate(Gate::h(q(0)).expect("h")).expect("h");
        ir.append_gate(Gate::cx(q(0), q(1)).expect("cx"))
            .expect("cx");
        ir.append_gate(Gate::measure_to(q(1), 0).expect("measure"))
            .expect("measure");
        ir.append_gate(Gate::x(q(0)).expect("x")).expect("x");

        let segments = GateCircuitSegments::split(&ir).expect("split");
        let kinds: Vec<_> = segments
            .segments()
            .iter()
            .map(|segment| match segment {
                GateCircuitSegment::Gates(gates) => gates.len(),
                GateCircuitSegment::Boundary(_) => 0,
            })
            .collect();
        assert_eq!(kinds, vec![2, 0, 1]);

        let rebuilt = segments.assemble().expect("assemble");
        assert_eq!(rebuilt.len(), ir.len());
        assert_eq!(rebuilt.id(), ir.id());

        let gates: Vec<_> = rebuilt
            .operations()
            .map(|operation| operation.to_gate().expect("gate form"))
            .collect();
        let expected: Vec<_> = ir
            .operations()
            .map(|operation| operation.to_gate().expect("gate form"))
            .collect();
        assert_eq!(gates, expected);
    }

    #[test]
    fn rewritten_runs_reassemble_in_place() {
        let mut ir = QuantumCircuit::new(CircuitId::new(1), 1, 1).expect("ir circuit");
        ir.append_gate(Gate::x(q(0)).expect("x")).expect("x");
        ir.append_gate(Gate::x(q(0)).expect("x")).expect("x");
        ir.append_gate(Gate::measure_to(q(0), 0).expect("measure"))
            .expect("measure");

        let mut segments = GateCircuitSegments::split(&ir).expect("split");

        for run in segments.gate_runs_mut() {
            run.clear();
        }

        let rebuilt = segments.assemble().expect("assemble");
        assert_eq!(rebuilt.len(), 1);
    }
}
