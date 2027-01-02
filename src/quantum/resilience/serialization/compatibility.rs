//! Resilience serialization: schema compatibility.
//!
//! Decides whether a payload written against one schema version can be read
//! by code that understands another. This is only about resilience schema
//! semantics; binary framing, Quantum IR, compiler and hardware compatibility
//! are checked elsewhere.
//!
//! The rules follow semantic versioning:
//!
//! - major version zero is unstable and never compatible;
//! - different major versions are incompatible;
//! - a reader understands every minor version up to its own, because minor
//!   versions only add optional information;
//! - a payload from a newer minor version may carry fields the reader cannot
//!   interpret, so it is refused rather than silently reinterpreted;
//! - patch versions never change meaning.

use std::fmt;

use super::schema::SchemaVersion;
use super::SerializationError;

/// How a written schema version relates to a reader's version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Compatibility {
    /// The versions are identical.
    Exact,

    /// Same major and minor version; only the patch differs.
    PatchDifference,

    /// The payload uses an older minor version of the reader's major version,
    /// whose meaning the reader fully understands.
    OlderMinor,
}

impl Compatibility {
    /// Whether the payload can be decoded without any migration.
    #[must_use]
    pub const fn is_direct(self) -> bool {
        matches!(self, Self::Exact | Self::PatchDifference | Self::OlderMinor)
    }
}

/// Why a written schema version cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompatibilityError {
    /// One side uses reserved major version zero.
    UnstableVersion {
        /// The unstable version.
        version: SchemaVersion,
    },

    /// The major versions differ.
    MajorMismatch {
        /// Version the payload was written with.
        written: SchemaVersion,
        /// Version the reader understands.
        reader: SchemaVersion,
    },

    /// The payload comes from a newer minor version than the reader's.
    NewerMinor {
        /// Version the payload was written with.
        written: SchemaVersion,
        /// Version the reader understands.
        reader: SchemaVersion,
    },
}

impl fmt::Display for CompatibilityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnstableVersion { version } => {
                write!(formatter, "schema version {version} is unstable (major version zero)")
            }
            Self::MajorMismatch { written, reader } => write!(
                formatter,
                "schema version {written} has a different major version than reader version {reader}"
            ),
            Self::NewerMinor { written, reader } => write!(
                formatter,
                "schema version {written} is newer than reader version {reader}"
            ),
        }
    }
}

impl std::error::Error for CompatibilityError {}

impl From<CompatibilityError> for SerializationError {
    fn from(error: CompatibilityError) -> Self {
        match error {
            CompatibilityError::UnstableVersion { version } => {
                Self::UnsupportedSchemaVersion { version }
            }
            CompatibilityError::MajorMismatch { written, .. }
            | CompatibilityError::NewerMinor { written, .. } => {
                Self::UnsupportedSchemaVersion { version: written }
            }
        }
    }
}

/// Decides whether a payload written with `written` can be read by a reader
/// that understands `reader`.
///
/// # Errors
///
/// Returns a [`CompatibilityError`] when the payload must not be decoded.
pub const fn check_compatibility(
    written: SchemaVersion,
    reader: SchemaVersion,
) -> Result<Compatibility, CompatibilityError> {
    if written.major() == 0 {
        return Err(CompatibilityError::UnstableVersion { version: written });
    }

    if reader.major() == 0 {
        return Err(CompatibilityError::UnstableVersion { version: reader });
    }

    if written.major() != reader.major() {
        return Err(CompatibilityError::MajorMismatch { written, reader });
    }

    if written.minor() > reader.minor() {
        return Err(CompatibilityError::NewerMinor { written, reader });
    }

    if written.minor() < reader.minor() {
        return Ok(Compatibility::OlderMinor);
    }

    if written.patch() == reader.patch() {
        Ok(Compatibility::Exact)
    } else {
        Ok(Compatibility::PatchDifference)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn version(major: u16, minor: u16, patch: u16) -> SchemaVersion {
        SchemaVersion::new(major, minor, patch)
    }

    #[test]
    fn identical_versions_are_exact() {
        assert_eq!(
            check_compatibility(version(1, 2, 3), version(1, 2, 3)),
            Ok(Compatibility::Exact)
        );
    }

    #[test]
    fn patch_and_older_minor_are_readable() {
        assert_eq!(
            check_compatibility(version(1, 2, 0), version(1, 2, 9)),
            Ok(Compatibility::PatchDifference)
        );
        assert_eq!(
            check_compatibility(version(1, 1, 7), version(1, 2, 0)),
            Ok(Compatibility::OlderMinor)
        );
    }

    #[test]
    fn newer_minor_and_other_major_are_refused() {
        assert!(matches!(
            check_compatibility(version(1, 3, 0), version(1, 2, 0)),
            Err(CompatibilityError::NewerMinor { .. })
        ));
        assert!(matches!(
            check_compatibility(version(2, 0, 0), version(1, 0, 0)),
            Err(CompatibilityError::MajorMismatch { .. })
        ));
    }

    #[test]
    fn major_zero_is_never_compatible() {
        assert!(matches!(
            check_compatibility(version(0, 1, 0), version(0, 1, 0)),
            Err(CompatibilityError::UnstableVersion { .. })
        ));
    }
}
