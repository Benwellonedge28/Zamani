//! Zamani Quantum Resilience — History.
//!
//! Persistent records of executions, incidents and recoveries, used by
//! diagnosis, planning, verification, learning and replay.
//!
//! This file previously held a second copy of the telemetry facade
//! (`telemetry/mod.rs` owns that boundary), which declared modules that do
//! not exist here. `exporter.rs` in this directory is an identical copy of
//! `telemetry/exporter.rs` and is therefore not declared again.

#![forbid(unsafe_code)]

/// Execution attempts and their outcomes.
#[cfg(feature = "full")]
pub mod execution;

/// Persistent incident history.
#[cfg(feature = "full")]
pub mod incident;

/// Recovery actions and their outcomes.
#[cfg(feature = "full")]
pub mod recovery;

/// src/quantum/resilience/telemetry/exporter.rs.
#[cfg(feature = "full")]
pub mod exporter;
