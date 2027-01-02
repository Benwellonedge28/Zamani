#![forbid(unsafe_code)]

//! # Zamani Semantic Domain Validation
//!
//! Path: `src/frontend/semantic/domains/mod.rs`
//! Edition: Rust 2021
//! Minimum Rust version: 1.97
//! Safety: Safe Rust only.
//!
//! ## Purpose
//!
//! Zamani is one language whose computational domains share one semantic
//! foundation. Each submodule validates the facts that are specific to one
//! domain and reuses the shared symbol, type, effect, capability, resource
//! and diagnostic infrastructure instead of building a parallel model.
//!
//! - [`ai`]: AI and machine-learning operations, values and data flow.
//! - [`classical`]: classical declarations and control flow.
//! - [`concurrency`]: tasks, synchronization and shared state.
//! - [`data`]: schemas, fields, dimensions and transformations.
//! - [`distributed`]: nodes, placement and communication.
//! - [`hdl`]: hardware-description constructs.
//! - [`hybrid`]: classical and quantum interaction.
//! - [`quantum`]: quantum registers, gates and measurement.
//! - [`extensions`]: semantic-extension manifests and their ordering.
//! - [`registry`]: registration and lookup of the domains themselves.
//!
//! ## Authority
//!
//! - `grammar/specification/domains.md`
//! - `grammar/specification/extensibility.md`
//! - `grammar/specification/semantic-model.md`

/// AI and machine-learning semantic validation.
pub mod ai;

/// Classical-domain semantic validation.
pub mod classical;

/// Concurrency semantic validation.
pub mod concurrency;

/// Data-domain semantic validation.
pub mod data;

/// Distributed-domain semantic validation.
pub mod distributed;

/// Semantic-extension manifest validation.
pub mod extensions;

/// Hardware-description semantic validation.
pub mod hdl;

/// Hybrid classical-quantum semantic validation.
pub mod hybrid;

/// Quantum-domain semantic validation.
pub mod quantum;

/// Registration and lookup of computational domains.
pub mod registry;
