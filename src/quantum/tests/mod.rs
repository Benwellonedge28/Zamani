//! Quantum frontend integration tests.
//!
//! Each file exercises the public frontend boundary end to end:
//! OpenQASM import, cross-format round trips, and hostile-input security.

mod quantum_frontend_openqasm;
mod quantum_frontend_roundtrip;
mod quantum_frontend_security;
