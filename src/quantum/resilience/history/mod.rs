//! Zamani Quantum Resilience — History.
//!
//! Persistent records of executions, incidents and recoveries, used by
//! diagnosis, planning, verification, learning and replay.
//!
//! This file previously held a second copy of the telemetry facade
//! (`telemetry/mod.rs` owns that boundary), which declared modules that do
//! not exist here. Exporting is owned by `telemetry/exporter.rs`; the
//! `history::exporter` path re-exports it so older callers keep working.

#![forbid(unsafe_code)]

/// Execution attempts and their outcomes.
pub mod execution;

/// Persistent incident history.
pub mod incident;

/// Recovery actions and their outcomes.
pub mod recovery;

/// Telemetry export, re-exported from the telemetry boundary that owns it.
pub use crate::quantum::resilience::telemetry::exporter;
