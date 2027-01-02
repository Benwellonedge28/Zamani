//! Resilience serialization: canonical binary decoder.
//!
//! The reading half of [`super::encoder`]; see there for the wire layout.
//!
//! The decoder treats its input as untrusted. Every length is checked against
//! [`DecodeLimits`] and against the bytes actually remaining before anything
//! is allocated, integers are converted with checks, booleans and option tags
//! must be exactly `0` or `1`, strings must be valid UTF-8, and
//! [`Decoder::finish`] rejects unconsumed input.

use crate::quantum::ir::qubit::{PhysicalQubitId, QubitId};

use super::encoder::{
    EncodeLimits, DEFAULT_MAX_COLLECTION_ELEMENTS, DEFAULT_MAX_FIELD_BYTES,
    DEFAULT_MAX_NESTING_DEPTH, DEFAULT_MAX_PAYLOAD_BYTES,
};
use super::schema::SchemaVersion;
use super::{SerializationError, SerializationResult};

// =============================================================================
// Limits
// =============================================================================

/// Resource limits enforced while decoding untrusted bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    clippy::struct_field_names,
    reason = "field names follow the domain vocabulary"
)]
pub struct DecodeLimits {
    max_payload_bytes: u64,
    max_field_bytes: u64,
    max_collection_elements: u64,
    max_nesting_depth: u32,
}

impl Default for DecodeLimits {
    fn default() -> Self {
        Self {
            max_payload_bytes: DEFAULT_MAX_PAYLOAD_BYTES,
            max_field_bytes: DEFAULT_MAX_FIELD_BYTES,
            max_collection_elements: DEFAULT_MAX_COLLECTION_ELEMENTS,
            max_nesting_depth: DEFAULT_MAX_NESTING_DEPTH,
        }
    }
}

impl DecodeLimits {
    /// Decode limits that accept exactly what `limits` lets an encoder write.
    ///
    /// # Errors
    ///
    /// Returns [`SerializationError::InvalidLimits`] when `limits` admits
    /// nothing.
    pub fn from_encode_limits(limits: EncodeLimits) -> SerializationResult<Self> {
        let decode = Self {
            max_payload_bytes: limits.max_payload_bytes(),
            max_field_bytes: limits.max_field_bytes(),
            max_collection_elements: limits.max_collection_elements(),
            max_nesting_depth: limits.max_nesting_depth(),
        };

        decode.validate()?;

        Ok(decode)
    }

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
// Decoder
// =============================================================================

/// Reads canonical primitives from a borrowed payload.
#[derive(Debug, Clone)]
pub struct Decoder<'a> {
    input: &'a [u8],
    position: usize,
    limits: DecodeLimits,
    depth: u32,
}

impl<'a> Decoder<'a> {
    /// Creates a decoder with the default limits.
    #[must_use]
    pub fn new(input: &'a [u8]) -> Self {
        Self::with_limits(input, DecodeLimits::default())
    }

    /// Creates a decoder with explicit limits.
    #[must_use]
    pub const fn with_limits(input: &'a [u8], limits: DecodeLimits) -> Self {
        Self {
            input,
            position: 0,
            limits,
            depth: 0,
        }
    }

    /// Bytes not read yet.
    #[must_use]
    pub const fn remaining(&self) -> usize {
        self.input.len() - self.position
    }

    /// Succeeds only when the whole input was consumed.
    ///
    /// # Errors
    ///
    /// Returns [`SerializationError::UnconsumedPayload`] when bytes remain,
    /// or [`SerializationError::PayloadTooLarge`] when the input itself is
    /// over the payload limit.
    pub fn finish(self) -> SerializationResult<()> {
        self.check_payload_size()?;

        if self.remaining() != 0 {
            return Err(SerializationError::UnconsumedPayload);
        }

        Ok(())
    }

    fn check_payload_size(&self) -> SerializationResult<()> {
        let size =
            u64::try_from(self.input.len()).map_err(|_| SerializationError::IntegerOverflow)?;

        if size > self.limits.max_payload_bytes {
            return Err(SerializationError::PayloadTooLarge {
                size,
                limit: self.limits.max_payload_bytes,
            });
        }

        Ok(())
    }

    fn take(&mut self, count: usize) -> SerializationResult<&'a [u8]> {
        if self.position == 0 {
            self.check_payload_size()?;
        }

        let end = self
            .position
            .checked_add(count)
            .ok_or(SerializationError::IntegerOverflow)?;

        let bytes = self
            .input
            .get(self.position..end)
            .ok_or(SerializationError::TruncatedDocument)?;

        self.position = end;

        Ok(bytes)
    }

    fn array<const N: usize>(&mut self) -> SerializationResult<[u8; N]> {
        let bytes = self.take(N)?;

        // `take` returned exactly N bytes.
        let mut array = [0_u8; N];
        array.copy_from_slice(bytes);

        Ok(array)
    }

    /// Reads a boolean; only `0` and `1` are accepted.
    ///
    /// # Errors
    ///
    /// Returns an error on truncation or any other byte value.
    pub fn read_bool(&mut self) -> SerializationResult<bool> {
        match self.read_u8()? {
            0 => Ok(false),
            1 => Ok(true),
            value => Err(SerializationError::InvalidBoolean { value }),
        }
    }

    /// Reads a `u64` length or index and converts it to `usize`.
    ///
    /// # Errors
    ///
    /// Returns an error on truncation or when the value does not fit in this
    /// host's `usize`.
    pub fn read_usize(&mut self) -> SerializationResult<usize> {
        let value = self.read_u64()?;

        usize::try_from(value).map_err(|_| SerializationError::IntegerOverflow)
    }

    /// Reads a length-prefixed byte string, borrowing from the input.
    ///
    /// # Errors
    ///
    /// Returns an error when the length exceeds the field limit or the bytes
    /// remaining.
    pub fn read_bytes(&mut self) -> SerializationResult<&'a [u8]> {
        let size = self.read_u64()?;

        if size > self.limits.max_field_bytes {
            return Err(SerializationError::FieldTooLarge {
                size,
                limit: self.limits.max_field_bytes,
            });
        }

        let size = usize::try_from(size).map_err(|_| SerializationError::IntegerOverflow)?;

        if size > self.remaining() {
            return Err(SerializationError::TruncatedDocument);
        }

        self.take(size)
    }

    /// Reads a length-prefixed UTF-8 string, borrowing from the input.
    ///
    /// # Errors
    ///
    /// Returns an error like [`Decoder::read_bytes`], or
    /// [`SerializationError::InvalidUtf8`].
    pub fn read_str(&mut self) -> SerializationResult<&'a str> {
        std::str::from_utf8(self.read_bytes()?).map_err(|_| SerializationError::InvalidUtf8)
    }

    /// Reads an optional value written by [`Encoder::write_option`](super::Encoder::write_option).
    ///
    /// # Errors
    ///
    /// Returns an error on an invalid tag, from `decode`, or when the nesting
    /// limit is exceeded.
    pub fn read_option<T, F>(&mut self, decode: F) -> SerializationResult<Option<T>>
    where
        F: FnOnce(&mut Self) -> SerializationResult<T>,
    {
        match self.read_u8()? {
            0 => Ok(None),
            1 => self.nested(decode).map(Some),
            value => Err(SerializationError::InvalidDiscriminant {
                type_name: "Option",
                value: u32::from(value),
            }),
        }
    }

    /// Reads a counted sequence.
    ///
    /// Capacity is reserved only up to what the remaining bytes could hold,
    /// so a forged count cannot force a large allocation.
    ///
    /// # Errors
    ///
    /// Returns an error when the count exceeds the collection limit, from
    /// `decode`, or when the nesting limit is exceeded.
    pub fn read_sequence<T, F>(&mut self, mut decode: F) -> SerializationResult<Vec<T>>
    where
        F: FnMut(&mut Self) -> SerializationResult<T>,
    {
        let count = self.collection_length()?;

        self.nested(|decoder| {
            let mut items = Vec::with_capacity(count.min(decoder.remaining()));

            for _ in 0..count {
                items.push(decode(decoder)?);
            }

            Ok(items)
        })
    }

    /// Reads a counted map as key/value pairs in their encoded order.
    ///
    /// # Errors
    ///
    /// Returns an error like [`Decoder::read_sequence`].
    pub fn read_map<K, V, F>(&mut self, mut decode: F) -> SerializationResult<Vec<(K, V)>>
    where
        F: FnMut(&mut Self) -> SerializationResult<(K, V)>,
    {
        self.read_sequence(|decoder| decode(decoder))
    }

    /// Reads a schema version.
    ///
    /// # Errors
    ///
    /// Returns an error on truncation.
    pub fn read_schema_version(&mut self) -> SerializationResult<SchemaVersion> {
        let major = self.read_u16()?;
        let minor = self.read_u16()?;
        let patch = self.read_u16()?;

        Ok(SchemaVersion::new(major, minor, patch))
    }

    /// Reads a logical qubit identity.
    ///
    /// # Errors
    ///
    /// Returns an error on truncation or when the index does not fit in this
    /// host's `usize`.
    pub fn read_qubit(&mut self) -> SerializationResult<QubitId> {
        self.read_usize().map(QubitId::new)
    }

    /// Reads a physical qubit identity.
    ///
    /// # Errors
    ///
    /// Returns an error on truncation or when the index does not fit in this
    /// host's `usize`.
    pub fn read_physical_qubit(&mut self) -> SerializationResult<PhysicalQubitId> {
        self.read_usize().map(PhysicalQubitId::new)
    }

    fn collection_length(&mut self) -> SerializationResult<usize> {
        let count = self.read_u64()?;

        if count > self.limits.max_collection_elements {
            return Err(SerializationError::CollectionTooLarge {
                count,
                limit: self.limits.max_collection_elements,
            });
        }

        usize::try_from(count).map_err(|_| SerializationError::IntegerOverflow)
    }

    fn nested<T, F>(&mut self, decode: F) -> SerializationResult<T>
    where
        F: FnOnce(&mut Self) -> SerializationResult<T>,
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
        let result = decode(self);
        self.depth -= 1;

        result
    }
}

macro_rules! fixed_width {
    ($($name:ident: $type:ty),* $(,)?) => {
        impl Decoder<'_> {
            $(
                #[doc = concat!("Reads a big-endian `", stringify!($type), "`.")]
                ///
                /// # Errors
                ///
                /// Returns an error on truncation.
                pub fn $name(&mut self) -> SerializationResult<$type> {
                    self.array().map(<$type>::from_be_bytes)
                }
            )*
        }
    };
}

fixed_width!(
    read_u8: u8,
    read_u16: u16,
    read_u32: u32,
    read_u64: u64,
    read_u128: u128,
    read_i8: i8,
    read_i16: i16,
    read_i32: i32,
    read_i64: i64,
    read_i128: i128,
);

#[cfg(test)]
mod tests {
    use super::super::encoder::Encoder;
    use super::*;

    #[test]
    fn primitives_round_trip() {
        let mut encoder = Encoder::default();
        encoder.write_bool(true).expect("fits");
        encoder.write_i64(-5).expect("fits");
        encoder.write_str("qubit").expect("fits");
        encoder.write_qubit(QubitId::new(7)).expect("fits");
        encoder
            .write_option(Some(&3_u16), |encoder, value| encoder.write_u16(*value))
            .expect("fits");
        encoder
            .write_sequence(&[1_u32, 2], |encoder, value| encoder.write_u32(*value))
            .expect("fits");
        let bytes = encoder.into_bytes();

        let mut decoder = Decoder::new(&bytes);
        assert!(decoder.read_bool().expect("bool"));
        assert_eq!(decoder.read_i64().expect("i64"), -5);
        assert_eq!(decoder.read_str().expect("str"), "qubit");
        assert_eq!(decoder.read_qubit().expect("qubit"), QubitId::new(7));
        assert_eq!(
            decoder.read_option(Decoder::read_u16).expect("option"),
            Some(3)
        );
        assert_eq!(
            decoder.read_sequence(Decoder::read_u32).expect("sequence"),
            vec![1, 2]
        );
        decoder.finish().expect("fully consumed");
    }

    #[test]
    fn malformed_boolean_is_rejected() {
        let mut decoder = Decoder::new(&[2]);

        assert_eq!(
            decoder.read_bool(),
            Err(SerializationError::InvalidBoolean { value: 2 })
        );
    }

    #[test]
    fn forged_length_is_rejected_before_allocation() {
        let mut bytes = u64::MAX.to_be_bytes().to_vec();
        bytes.push(0);
        let mut decoder = Decoder::new(&bytes);

        assert!(matches!(
            decoder.read_bytes(),
            Err(SerializationError::FieldTooLarge { .. })
        ));
    }

    #[test]
    fn forged_count_does_not_reserve_beyond_input() {
        let limits = DecodeLimits::default().with_max_collection_elements(u64::MAX);
        let bytes = 1_000_000_u64.to_be_bytes();
        let mut decoder = Decoder::with_limits(&bytes, limits);

        assert_eq!(
            decoder.read_sequence(Decoder::read_u8),
            Err(SerializationError::TruncatedDocument)
        );
    }

    #[test]
    fn invalid_utf8_is_rejected() {
        let mut encoder = Encoder::default();
        encoder.write_bytes(&[0xff]).expect("fits");
        let bytes = encoder.into_bytes();

        assert_eq!(
            Decoder::new(&bytes).read_str(),
            Err(SerializationError::InvalidUtf8)
        );
    }

    #[test]
    fn trailing_bytes_are_rejected() {
        let decoder = Decoder::new(&[0]);

        assert_eq!(decoder.finish(), Err(SerializationError::UnconsumedPayload));
    }
}
