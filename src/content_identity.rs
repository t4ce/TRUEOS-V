//! Read-only access to TRUEOS's durable content-identity registry.
//!
//! Applications dispatch on [`ContentTypeId`]. Registry text is descriptive
//! UI metadata only; filenames, MIME strings, and extensions are never native
//! identity authority.

pub use infer::{
    ContentTypeId, ContentTypeInfo, MatcherType, content_type_info, content_types,
    is_registered_content_type,
};

/// Identify an in-memory byte sequence for a VFS write.
///
/// Magic signatures take precedence. Empty or otherwise unrecognised UTF-8 is
/// text; every other unknown sequence is deliberately opaque bytes.
pub fn infer_bytes(bytes: &[u8]) -> ContentTypeId {
    infer::detect_content_type(bytes).unwrap_or_else(|| {
        if core::str::from_utf8(bytes).is_ok() {
            ContentTypeId::UTF8_TEXT
        } else {
            ContentTypeId::BLOB
        }
    })
}

/// Soft compatibility proposal for an untyped foreign file. No filesystem I/O.
/// The final known extension must agree exactly with the complete byte detector.
pub fn infer_named_bytes(path: &str, bytes: &[u8]) -> Option<ContentTypeId> {
    let name = path.rsplit('/').next()?;
    let (_, extension) = name.rsplit_once('.')?;
    let expected = infer::content_type_from_extension(extension)?;
    (expected != ContentTypeId::BLOB && infer::detect_content_type(bytes) == Some(expected))
        .then_some(expected)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_inference_preserves_text_and_binary_fallbacks() {
        for bytes in [
            b"".as_slice(),
            b"hello codex",
            b"fn main() {}\n",
            br#"{"id":1}"#,
        ] {
            assert_eq!(infer_bytes(bytes), ContentTypeId::UTF8_TEXT);
        }
        assert_eq!(infer_bytes(&[0xff, 0xfe, 0xfd]), ContentTypeId::BLOB);
    }

    #[test]
    fn magic_signatures_win_over_text_and_blob_fallbacks() {
        assert_eq!(
            infer_bytes(b"<!doctype html>\n<html><body>hello</body></html>\n"),
            ContentTypeId::HTML,
        );
        assert_eq!(infer_bytes(b"\x89PNG\r\n\x1a\nrest"), ContentTypeId::PNG);
    }
}
