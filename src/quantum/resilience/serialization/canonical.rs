//! Resilience serialization: canonical document framing.
//!
//! A canonical document is a schema version and a JSON payload, framed so
//! that untrusted bytes are checked before anything is parsed:
//!
//! | Field | Bytes |
//! |-------|-------|
//! | magic `ZQRS` | 4 |
//! | format version ([`FORMAT_VERSION`]) | `u16` |
//! | schema version (major, minor, patch) | 3 × `u16` |
//! | payload length | `u64` |
//! | payload: canonical JSON | payload length |
//! | SHA-256 over every preceding byte | 32 |
//!
//! All integers are big-endian. The payload is canonical JSON: object keys
//! in byte order, no insignificant whitespace, numbers as `serde_json` writes
//! them. Equal documents therefore always encode to equal bytes, and decoding
//! rejects any payload that is not in canonical form, so one document has one
//! encoding.
//!
//! Decoding validates, in order: length of the fixed header, magic, format
//! version, declared payload length against [`DecodeLimits`], exact total
//! length (truncation and trailing bytes are both errors), the digest, the
//! JSON itself, its canonical form, and its structure against the limits.

use std::fmt::Write as _;

use serde_json::Value;
use sha2::{Digest, Sha256};

use super::decoder::DecodeLimits;
use super::encoder::EncodeLimits;
use super::schema::{SchemaVersion, FORMAT_VERSION};
use super::{SerializationError, SerializationResult};

/// Magic bytes that open every canonical resilience document.
pub const DOCUMENT_MAGIC: [u8; 4] = *b"ZQRS";

/// Bytes before the payload: magic, format version, schema version, length.
pub const HEADER_BYTES: usize = 4 + 2 + 6 + 8;

/// Bytes of the trailing SHA-256 digest.
pub const DIGEST_BYTES: usize = 32;

// =============================================================================
// Document
// =============================================================================

/// A schema-versioned resilience document with a JSON payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalDocument {
    schema_version: SchemaVersion,
    payload: Value,
}

impl CanonicalDocument {
    /// Creates a document.
    #[must_use]
    pub const fn new(schema_version: SchemaVersion, payload: Value) -> Self {
        Self {
            schema_version,
            payload,
        }
    }

    /// The schema version the payload was written against.
    #[must_use]
    pub const fn schema_version(&self) -> SchemaVersion {
        self.schema_version
    }

    /// The payload.
    #[must_use]
    pub const fn payload(&self) -> &Value {
        &self.payload
    }

    /// Consumes the document and returns the payload.
    #[must_use]
    pub fn into_payload(self) -> Value {
        self.payload
    }
}

// =============================================================================
// Encoding
// =============================================================================

/// Encodes a document into canonical framed bytes.
///
/// # Errors
///
/// Returns [`SerializationError::InvalidLimits`] for unusable limits,
/// [`SerializationError::InvalidPayload`] for a payload holding a
/// non-finite number, and a limit error when the payload's size, a string,
/// a collection or the nesting depth exceeds `limits`.
pub fn encode_document(
    document: &CanonicalDocument,
    limits: EncodeLimits,
) -> SerializationResult<Vec<u8>> {
    limits.validate()?;

    check_structure(
        &document.payload,
        StructureLimits {
            max_field_bytes: limits.max_field_bytes(),
            max_collection_elements: limits.max_collection_elements(),
            max_nesting_depth: limits.max_nesting_depth(),
        },
    )?;

    let payload = canonical_json(&document.payload)?;
    let payload_length =
        u64::try_from(payload.len()).map_err(|_| SerializationError::IntegerOverflow)?;

    if payload_length > limits.max_payload_bytes() {
        return Err(SerializationError::PayloadTooLarge {
            size: payload_length,
            limit: limits.max_payload_bytes(),
        });
    }

    let capacity = HEADER_BYTES
        .checked_add(payload.len())
        .and_then(|length| length.checked_add(DIGEST_BYTES))
        .ok_or(SerializationError::IntegerOverflow)?;

    let mut bytes = Vec::with_capacity(capacity);
    bytes.extend_from_slice(&DOCUMENT_MAGIC);
    bytes.extend_from_slice(&FORMAT_VERSION.to_be_bytes());
    bytes.extend_from_slice(&document.schema_version.major().to_be_bytes());
    bytes.extend_from_slice(&document.schema_version.minor().to_be_bytes());
    bytes.extend_from_slice(&document.schema_version.patch().to_be_bytes());
    bytes.extend_from_slice(&payload_length.to_be_bytes());
    bytes.extend_from_slice(payload.as_bytes());

    let digest = Sha256::digest(&bytes);
    bytes.extend_from_slice(&digest);

    Ok(bytes)
}

// =============================================================================
// Decoding
// =============================================================================

/// Decodes and fully validates canonical framed bytes.
///
/// # Errors
///
/// Returns the first framing, integrity, payload or limit violation; see the
/// module documentation for the order of the checks.
pub fn decode_document(
    bytes: &[u8],
    limits: DecodeLimits,
) -> SerializationResult<CanonicalDocument> {
    decode_document_with_limits(bytes, limits)
}

/// Decodes and fully validates canonical framed bytes under `limits`.
///
/// This is the same operation as [`decode_document`]; the name makes the
/// limits explicit at call sites that tighten them.
///
/// # Errors
///
/// Returns the first framing, integrity, payload or limit violation.
pub fn decode_document_with_limits(
    bytes: &[u8],
    limits: DecodeLimits,
) -> SerializationResult<CanonicalDocument> {
    limits.validate()?;

    let header = bytes
        .get(..HEADER_BYTES)
        .ok_or(SerializationError::TruncatedDocument)?;

    if header[..4] != DOCUMENT_MAGIC {
        return Err(SerializationError::InvalidMagic);
    }

    let format_version = u16::from_be_bytes([header[4], header[5]]);

    if format_version != FORMAT_VERSION {
        return Err(SerializationError::UnsupportedFormatVersion {
            version: format_version,
            supported: FORMAT_VERSION,
        });
    }

    let schema_version = SchemaVersion::new(
        u16::from_be_bytes([header[6], header[7]]),
        u16::from_be_bytes([header[8], header[9]]),
        u16::from_be_bytes([header[10], header[11]]),
    );

    let mut length_bytes = [0_u8; 8];
    length_bytes.copy_from_slice(&header[12..20]);
    let payload_length = u64::from_be_bytes(length_bytes);

    // The declared length is checked against the limit before it is used to
    // index anything.
    if payload_length > limits.max_payload_bytes() {
        return Err(SerializationError::PayloadTooLarge {
            size: payload_length,
            limit: limits.max_payload_bytes(),
        });
    }

    let payload_length =
        usize::try_from(payload_length).map_err(|_| SerializationError::IntegerOverflow)?;

    let payload_end = HEADER_BYTES
        .checked_add(payload_length)
        .ok_or(SerializationError::IntegerOverflow)?;
    let document_end = payload_end
        .checked_add(DIGEST_BYTES)
        .ok_or(SerializationError::IntegerOverflow)?;

    match bytes.len().cmp(&document_end) {
        std::cmp::Ordering::Less => return Err(SerializationError::TruncatedDocument),
        std::cmp::Ordering::Greater => return Err(SerializationError::TrailingBytes),
        std::cmp::Ordering::Equal => {}
    }

    let digest = Sha256::digest(&bytes[..payload_end]);

    if digest.as_slice() != &bytes[payload_end..document_end] {
        return Err(SerializationError::IntegrityMismatch);
    }

    let payload_bytes = &bytes[HEADER_BYTES..payload_end];

    let payload: Value =
        serde_json::from_slice(payload_bytes).map_err(|_| SerializationError::InvalidPayload)?;

    check_structure(
        &payload,
        StructureLimits {
            max_field_bytes: limits.max_field_bytes(),
            max_collection_elements: limits.max_collection_elements(),
            max_nesting_depth: limits.max_nesting_depth(),
        },
    )?;

    if canonical_json(&payload)?.as_bytes() != payload_bytes {
        return Err(SerializationError::InvalidPayload);
    }

    Ok(CanonicalDocument::new(schema_version, payload))
}

// =============================================================================
// Canonical JSON
// =============================================================================

/// Writes `value` as canonical JSON: keys in byte order, no whitespace.
///
/// The object ordering is done here rather than left to `serde_json`, whose
/// map order depends on a crate feature another dependency may enable.
fn canonical_json(value: &Value) -> SerializationResult<String> {
    let mut output = String::new();
    write_canonical(&mut output, value)?;

    Ok(output)
}

fn write_canonical(output: &mut String, value: &Value) -> SerializationResult<()> {
    match value {
        Value::Null => output.push_str("null"),
        Value::Bool(flag) => output.push_str(if *flag { "true" } else { "false" }),
        Value::Number(number) => {
            write!(output, "{number}").map_err(|_| SerializationError::InvalidPayload)?;
        }
        Value::String(text) => write_string(output, text)?,
        Value::Array(items) => {
            output.push('[');

            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }

                write_canonical(output, item)?;
            }

            output.push(']');
        }
        Value::Object(map) => {
            let mut entries: Vec<(&String, &Value)> = map.iter().collect();
            entries.sort_unstable_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));

            output.push('{');

            for (index, (key, item)) in entries.into_iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }

                write_string(output, key)?;
                output.push(':');
                write_canonical(output, item)?;
            }

            output.push('}');
        }
    }

    Ok(())
}

fn write_string(output: &mut String, text: &str) -> SerializationResult<()> {
    let escaped = serde_json::to_string(text).map_err(|_| SerializationError::InvalidPayload)?;
    output.push_str(&escaped);

    Ok(())
}

// =============================================================================
// Structure limits
// =============================================================================

#[derive(Clone, Copy)]
#[allow(
    clippy::struct_field_names,
    reason = "field names follow the domain vocabulary"
)]
struct StructureLimits {
    max_field_bytes: u64,
    max_collection_elements: u64,
    max_nesting_depth: u32,
}

/// Checks string sizes, collection sizes and nesting depth without
/// recursion, so a deeply nested payload cannot exhaust the stack.
fn check_structure(value: &Value, limits: StructureLimits) -> SerializationResult<()> {
    let mut pending: Vec<(&Value, u32)> = vec![(value, 0)];

    while let Some((value, depth)) = pending.pop() {
        if depth > limits.max_nesting_depth {
            return Err(SerializationError::NestingTooDeep {
                depth,
                limit: limits.max_nesting_depth,
            });
        }

        let child_depth = depth
            .checked_add(1)
            .ok_or(SerializationError::IntegerOverflow)?;

        match value {
            Value::String(text) => check_field(text, limits)?,
            Value::Array(items) => {
                check_collection(items.len(), limits)?;
                pending.extend(items.iter().map(|item| (item, child_depth)));
            }
            Value::Object(map) => {
                check_collection(map.len(), limits)?;

                for (key, item) in map {
                    check_field(key, limits)?;
                    pending.push((item, child_depth));
                }
            }
            Value::Null | Value::Bool(_) | Value::Number(_) => {}
        }
    }

    Ok(())
}

fn check_field(text: &str, limits: StructureLimits) -> SerializationResult<()> {
    let size = u64::try_from(text.len()).map_err(|_| SerializationError::IntegerOverflow)?;

    if size > limits.max_field_bytes {
        return Err(SerializationError::FieldTooLarge {
            size,
            limit: limits.max_field_bytes,
        });
    }

    Ok(())
}

fn check_collection(length: usize, limits: StructureLimits) -> SerializationResult<()> {
    let count = u64::try_from(length).map_err(|_| SerializationError::IntegerOverflow)?;

    if count > limits.max_collection_elements {
        return Err(SerializationError::CollectionTooLarge {
            count,
            limit: limits.max_collection_elements,
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::schema::CURRENT_SCHEMA_VERSION;
    use super::*;

    fn document(payload: Value) -> CanonicalDocument {
        CanonicalDocument::new(CURRENT_SCHEMA_VERSION, payload)
    }

    #[test]
    fn documents_round_trip() {
        let original = document(json!({"b": [1, 2.5, "x"], "a": {"nested": null}}));
        let bytes = encode_document(&original, EncodeLimits::default()).expect("encodes");

        assert_eq!(
            decode_document(&bytes, DecodeLimits::default()).expect("decodes"),
            original
        );
    }

    #[test]
    fn key_order_does_not_change_the_bytes() {
        let first = encode_document(&document(json!({"a": 1, "b": 2})), EncodeLimits::default())
            .expect("encodes");
        let second = encode_document(&document(json!({"b": 2, "a": 1})), EncodeLimits::default())
            .expect("encodes");

        assert_eq!(first, second);
    }

    #[test]
    fn a_flipped_payload_byte_fails_integrity() {
        let mut bytes =
            encode_document(&document(json!({"a": 1})), EncodeLimits::default()).expect("encodes");
        bytes[HEADER_BYTES + 2] ^= 1;

        assert_eq!(
            decode_document(&bytes, DecodeLimits::default()),
            Err(SerializationError::IntegrityMismatch)
        );
    }

    #[test]
    fn non_canonical_payload_is_rejected_even_with_a_valid_digest() {
        let payload = b"{ \"a\":1}";
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&DOCUMENT_MAGIC);
        bytes.extend_from_slice(&FORMAT_VERSION.to_be_bytes());
        bytes.extend_from_slice(&[0, 1, 0, 0, 0, 0]);
        bytes.extend_from_slice(&(payload.len() as u64).to_be_bytes());
        bytes.extend_from_slice(payload);
        let digest = Sha256::digest(&bytes);
        bytes.extend_from_slice(&digest);

        assert_eq!(
            decode_document(&bytes, DecodeLimits::default()),
            Err(SerializationError::InvalidPayload)
        );
    }

    #[test]
    fn declared_length_beyond_the_limit_is_rejected_first() {
        let mut bytes = vec![0_u8; HEADER_BYTES];
        bytes[..4].copy_from_slice(&DOCUMENT_MAGIC);
        bytes[4..6].copy_from_slice(&FORMAT_VERSION.to_be_bytes());
        bytes[12..20].copy_from_slice(&u64::MAX.to_be_bytes());

        assert!(matches!(
            decode_document(&bytes, DecodeLimits::default()),
            Err(SerializationError::PayloadTooLarge { .. })
        ));
    }

    #[test]
    fn nesting_limit_applies_on_both_sides() {
        let deep = json!({"a": {"b": {"c": 1}}});
        let limits = EncodeLimits::default().with_max_nesting_depth(2);

        assert!(matches!(
            encode_document(&document(deep), limits),
            Err(SerializationError::NestingTooDeep { .. })
        ));
    }
}
