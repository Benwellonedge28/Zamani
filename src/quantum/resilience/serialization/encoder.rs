//! Resilience serialization: canonical binary encoder.
//!
//! The encoder writes the deterministic primitive layout that
//! [`ResilienceEncode`](super::ResilienceEncode) implementations build their
//! payloads from. It is the writing half of [`super::decoder`].
//!
//! # Wire layout
//!
//! Every value is written big-endian with no padding:
//!
//! | Value | Bytes |
//! |-------|-------|
//! | `bool` | one byte, `0` or `1` |
//! | fixed-width integers | their width, big-endian |
//! | lengths and `usize` indices | `u64` |
//! | byte strings and UTF-8 strings | `u64` length, then the bytes |
//! | `Option<T>` | tag byte `0` (absent) or `1` then `T` |
//! | sequences and maps | `u64` element count, then the elements |
//! | [`SchemaVersion`] | major, minor and patch as `u16` |
//! | [`QubitId`], [`PhysicalQubitId`] | index as `u64` |
//!
//! Machine-sized values are always widened to `u64`, so the bytes never
//! depend on the host's pointer width, and no pointer address is written.
//!
//! # Limits
//!
//! [`EncodeLimits`] bounds the total payload, each field, each collection and
//! the nesting depth. Exceeding any of them is an error; nothing is truncated.

use crate::quantum::ir::qubit::{PhysicalQubitId, QubitId};

use super::schema::SchemaVersion;
use super::{SerializationError, SerializationResult};

// =============================================================================
// Limits
// =============================================================================

/// Default total payload limit: 64 MiB.
pub const DEFAULT_MAX_PAYLOAD_BYTES: u64 = 64 * 1024 * 1024;

/// Default single-field limit: 16 MiB.
pub const DEFAULT_MAX_FIELD_BYTES: u64 = 16 * 1024 * 1024;

/// Default collection-element limit.
pub const DEFAULT_MAX_COLLECTION_ELEMENTS: u64 = 1 << 24;

/// Default nesting-depth limit.
pub const DEFAULT_MAX_NESTING_DEPTH: u32 = 64;

/// Resource limits enforced while encoding.
///
/// Limits are policy, not architecture: they bound what one document may
/// cost, and callers raise them for larger workloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    clippy::struct_field_names,
    reason = "field names follow the domain vocabulary"
)]
pub struct EncodeLimits {
    max_payload_bytes: u64,
    max_field_bytes: u64,
    max_collection_elements: u64,
    max_nesting_depth: u32,
}

impl Default for EncodeLimits {
    fn default() -> Self {
        Self {
            max_payload_bytes: DEFAULT_MAX_PAYLOAD_BYTES,
            max_field_bytes: DEFAULT_MAX_FIELD_BYTES,
            max_collection_elements: DEFAULT_MAX_COLLECTION_ELEMENTS,
            max_nesting_depth: DEFAULT_MAX_NESTING_DEPTH,
        }
    }
}

impl EncodeLimits {
    /// Sets the total payload limit, in bytes.
    #[must_use]
    pub const fn with_max_payload_bytes(mut self, value: u64) -> Self {
        self.max_payload_bytes = value;
        self
    }

    /// Sets the single-field limit, in bytes.
    #[must_use]
    pub const fn with_max_field_bytes(mut self, value: u64) -> Self {
        self.max_field_bytes = value;
        self
    }

    /// Sets the collection-element limit.
    #[must_use]
    pub const fn with_max_collection_elements(mut self, value: u64) -> Self {
        self.max_collection_elements = value;
        self
    }

    /// Sets the nesting-depth limit.
    #[must_use]
    pub const fn with_max_nesting_depth(mut self, value: u32) -> Self {
        self.max_nesting_depth = value;
        self
    }

    /// The total payload limit, in bytes.
    #[must_use]
    pub const fn max_payload_bytes(self) -> u64 {
        self.max_payload_bytes
    }

    /// The single-field limit, in bytes.
    #[must_use]
    pub const fn max_field_bytes(self) -> u64 {
        self.max_field_bytes
    }

    /// The collection-element limit.
    #[must_use]
    pub const fn max_collection_elements(self) -> u64 {
        self.max_collection_elements
    }

    /// The nesting-depth limit.
    #[must_use]
    pub const fn max_nesting_depth(self) -> u32 {
        self.max_nesting_depth
    }

    /// Checks that every limit admits at least something.
    ///
    /// # Errors
    ///
    /// Returns [`SerializationError::InvalidLimits`] when a limit is zero.
    pub const fn validate(self) -> SerializationResult<()> {
        if self.max_payload_bytes == 0
            || self.max_field_bytes == 0
            || self.max_collection_elements == 0
            || self.max_nesting_depth == 0
        {
            return Err(SerializationError::InvalidLimits);
        }

        Ok(())
    }
}

// =============================================================================
// Encoder
// =============================================================================

/// Writes canonical primitives into an owned buffer.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Encoder {
    bytes: Vec<u8>,
    limits: EncodeLimits,
    depth: u32,
}

impl Encoder {
    /// Creates an encoder with explicit limits.
    ///
    /// # Errors
    ///
    /// Returns [`SerializationError::InvalidLimits`] when the limits admit
    /// nothing (see [`EncodeLimits::validate`]).
    pub fn with_limits(limits: EncodeLimits) -> SerializationResult<Self> {
        limits.validate()?;

        Ok(Self {
            bytes: Vec::new(),
            limits,
            depth: 0,
        })
    }

    /// The limits in force.
    #[must_use]
    pub const fn limits(&self) -> EncodeLimits {
        self.limits
    }

    /// Bytes written so far.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.bytes.len()
    }

    /// Whether nothing has been written.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Finishes encoding and returns the payload.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    fn push(&mut self, bytes: &[u8]) -> SerializationResult<()> {
        let size = u64::try_from(self.bytes.len())
            .ok()
            .and_then(|current| current.checked_add(u64::try_from(bytes.len()).ok()?))
            .ok_or(SerializationError::IntegerOverflow)?;

        if size > self.limits.max_payload_bytes {
            return Err(SerializationError::PayloadTooLarge {
                size,
                limit: self.limits.max_payload_bytes,
            });
        }

        self.bytes.extend_from_slice(bytes);

        Ok(())
    }

    /// Writes a boolean.
    ///
    /// # Errors
    ///
    /// Returns an error when the payload limit would be exceeded.
    pub fn write_bool(&mut self, value: bool) -> SerializationResult<()> {
        self.push(&[u8::from(value)])
    }

    /// Writes a length or machine-sized index as `u64`.
    ///
    /// # Errors
    ///
    /// Returns an error when the value does not fit in `u64` or the payload
    /// limit would be exceeded.
    pub fn write_usize(&mut self, value: usize) -> SerializationResult<()> {
        let value = u64::try_from(value).map_err(|_| SerializationError::IntegerOverflow)?;

        self.write_u64(value)
    }

    /// Writes a length-prefixed byte string.
    ///
    /// # Errors
    ///
    /// Returns an error when the field or payload limit would be exceeded.
    pub fn write_bytes(&mut self, value: &[u8]) -> SerializationResult<()> {
        let size = u64::try_from(value.len()).map_err(|_| SerializationError::IntegerOverflow)?;

        if size > self.limits.max_field_bytes {
            return Err(SerializationError::FieldTooLarge {
                size,
                limit: self.limits.max_field_bytes,
            });
        }

        self.write_u64(size)?;
        self.push(value)
    }

    /// Writes a length-prefixed UTF-8 string.
    ///
    /// # Errors
    ///
    /// Returns an error when the field or payload limit would be exceeded.
    pub fn write_str(&mut self, value: &str) -> SerializationResult<()> {
        self.write_bytes(value.as_bytes())
    }

    /// Writes an optional value: a tag byte, then the value when present.
    ///
    /// # Errors
    ///
    /// Returns an error from `encode` or when a limit would be exceeded.
    pub fn write_option<T, F>(&mut self, value: Option<&T>, encode: F) -> SerializationResult<()>
    where
        T: ?Sized,
        F: FnOnce(&mut Self, &T) -> SerializationResult<()>,
    {
        match value {
            None => self.push(&[0]),
            Some(value) => {
                self.push(&[1])?;
                self.nested(|encoder| encode(encoder, value))
            }
        }
    }

    /// Writes a counted sequence.
    ///
    /// # Errors
    ///
    /// Returns an error from `encode`, or when the collection, nesting or
    /// payload limit would be exceeded.
    pub fn write_sequence<T, F>(&mut self, items: &[T], mut encode: F) -> SerializationResult<()>
    where
        F: FnMut(&mut Self, &T) -> SerializationResult<()>,
    {
        self.collection_length(items.len())?;

        self.nested(|encoder| {
            for item in items {
                encode(encoder, item)?;
            }

            Ok(())
        })
    }

    /// Writes a counted map from entries already in their semantic order.
    ///
    /// The caller owns the ordering: iterate a `BTreeMap`, or sort first, so
    /// equal maps always produce equal bytes.
    ///
    /// # Errors
    ///
    /// Returns an error from `encode`, or when a limit would be exceeded.
    pub fn write_map<'e, K, V, I, F>(
        &mut self,
        entries: I,
        mut encode: F,
    ) -> SerializationResult<()>
    where
        K: 'e,
        V: 'e,
        I: ExactSizeIterator<Item = (&'e K, &'e V)>,
        F: FnMut(&mut Self, &K, &V) -> SerializationResult<()>,
    {
        self.collection_length(entries.len())?;

        self.nested(|encoder| {
            for (key, value) in entries {
                encode(encoder, key, value)?;
            }

            Ok(())
        })
    }

    /// Writes a schema version as three `u16` values.
    ///
    /// # Errors
    ///
    /// Returns an error when the payload limit would be exceeded.
    pub fn write_schema_version(&mut self, version: SchemaVersion) -> SerializationResult<()> {
        self.write_u16(version.major())?;
        self.write_u16(version.minor())?;
        self.write_u16(version.patch())
    }

    /// Writes a logical qubit identity as its `u64` index.
    ///
    /// # Errors
    ///
    /// Returns an error when the index does not fit in `u64` or the payload
    /// limit would be exceeded.
    pub fn write_qubit(&mut self, qubit: QubitId) -> SerializationResult<()> {
        self.write_usize(qubit.index())
    }

    /// Writes a physical qubit identity as its `u64` index.
    ///
    /// # Errors
    ///
    /// Returns an error when the index does not fit in `u64` or the payload
    /// limit would be exceeded.
    pub fn write_physical_qubit(&mut self, qubit: PhysicalQubitId) -> SerializationResult<()> {
        self.write_usize(qubit.index())
    }

    fn collection_length(&mut self, length: usize) -> SerializationResult<()> {
        let count = u64::try_from(length).map_err(|_| SerializationError::IntegerOverflow)?;

        if count > self.limits.max_collection_elements {
            return Err(SerializationError::CollectionTooLarge {
                count,
                limit: self.limits.max_collection_elements,
            });
        }

        self.write_u64(count)
    }

    fn nested<F>(&mut self, encode: F) -> SerializationResult<()>
    where
        F: FnOnce(&mut Self) -> SerializationResult<()>,
    {
        let depth = self
            .depth
            .checked_add(1)
            .ok_or(SerializationError::IntegerOverflow)?;

        if depth > self.limits.max_nesting_depth {
            return Err(SerializationError::NestingTooDeep {
                depth,
                limit: self.limits.max_nesting_depth,
            });
        }

        self.depth = depth;
        let result = encode(self);
        self.depth -= 1;

        result
    }
}

macro_rules! fixed_width {
    ($($name:ident: $type:ty),* $(,)?) => {
        impl Encoder {
            $(
                #[doc = concat!("Writes a big-endian `", stringify!($type), "`.")]
                ///
                /// # Errors
                ///
                /// Returns an error when the payload limit would be exceeded.
                pub fn $name(&mut self, value: $type) -> SerializationResult<()> {
                    self.push(&value.to_be_bytes())
                }
            )*
        }
    };
}

fixed_width!(
    write_u8: u8,
    write_u16: u16,
    write_u32: u32,
    write_u64: u64,
    write_u128: u128,
    write_i8: i8,
    write_i16: i16,
    write_i32: i32,
    write_i64: i64,
    write_i128: i128,
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers_are_big_endian_and_host_independent() {
        let mut encoder = Encoder::default();
        encoder.write_u16(0x0102).expect("fits");
        encoder.write_usize(3).expect("fits");

        assert_eq!(encoder.into_bytes(), vec![1, 2, 0, 0, 0, 0, 0, 0, 0, 3]);
    }

    #[test]
    fn strings_are_length_prefixed() {
        let mut encoder = Encoder::default();
        encoder.write_str("ab").expect("fits");

        assert_eq!(
            encoder.into_bytes(),
            vec![0, 0, 0, 0, 0, 0, 0, 2, b'a', b'b']
        );
    }

    #[test]
    fn payload_limit_is_enforced_without_truncation() {
        let limits = EncodeLimits::default().with_max_payload_bytes(4);
        let mut encoder = Encoder::with_limits(limits).expect("valid limits");

        assert!(matches!(
            encoder.write_u64(1),
            Err(SerializationError::PayloadTooLarge { size: 8, limit: 4 })
        ));
        assert!(encoder.is_empty());
    }

    #[test]
    fn nesting_limit_is_enforced() {
        let limits = EncodeLimits::default().with_max_nesting_depth(1);
        let mut encoder = Encoder::with_limits(limits).expect("valid limits");
        let nested = vec![vec![1_u8]];

        let result = encoder.write_sequence(&nested, |encoder, inner| {
            encoder.write_sequence(inner, |encoder, value| encoder.write_u8(*value))
        });

        assert!(matches!(
            result,
            Err(SerializationError::NestingTooDeep { depth: 2, limit: 1 })
        ));
    }

    #[test]
    fn zero_limits_are_rejected() {
        assert!(Encoder::with_limits(EncodeLimits::default().with_max_payload_bytes(0)).is_err());
    }
}
