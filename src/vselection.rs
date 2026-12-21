//! Bounded, content-typed recursive file selection wire contract shared by
//! TRUEOSFS and its virtual-layer ABI.

use crate::content_identity::ContentTypeId;
use alloc::{string::String, vec::Vec};

pub const DEFAULT_DEPTH: u8 = 8;
pub const MAX_DEPTH: u8 = 64;
pub const ENTRY_CAP: usize = 65_536;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FileSelection {
    /// Sorted paths relative to the requested folder; never filename patterns.
    pub files: Vec<String>,
    /// Some child folders lay below the requested depth.
    pub depth_limited: bool,
    /// A directory listing, traversal budget, or result budget was exhausted.
    pub truncated: bool,
}

#[inline]
pub fn valid_query(content_type: ContentTypeId, max_depth: u8) -> bool {
    content_type != ContentTypeId::NONE && content_type.is_registered() && max_depth <= MAX_DEPTH
}

pub fn valid_relative(path: &str) -> bool {
    !path.is_empty()
        && !path.contains('\0')
        && !path.contains('\\')
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// TFS1: magic, flag byte (depth/truncated), three reserved zeros, count u32,
/// then count repetitions of (UTF-8 relative-path length u16, path bytes).
pub fn encode(selection: &FileSelection) -> Option<Vec<u8>> {
    if selection.files.len() > ENTRY_CAP {
        return None;
    }
    let bytes = selection
        .files
        .iter()
        .try_fold(12usize, |total, path| total.checked_add(2)?.checked_add(path.len()))?;
    if bytes > 16 * 1024 * 1024 {
        return None;
    }
    let mut out = b"TFS1".to_vec();
    out.extend_from_slice(&[
        u8::from(selection.depth_limited) | (u8::from(selection.truncated) << 1),
        0,
        0,
        0,
    ]);
    out.extend_from_slice(&(selection.files.len() as u32).to_le_bytes());
    for path in &selection.files {
        if !valid_relative(path) {
            return None;
        }
        out.extend_from_slice(&u16::try_from(path.len()).ok()?.to_le_bytes());
        out.extend_from_slice(path.as_bytes());
    }
    Some(out)
}

pub fn decode(bytes: &[u8]) -> Option<FileSelection> {
    if bytes.len() < 12 || &bytes[..4] != b"TFS1" || bytes[4] & !3 != 0 || bytes[5..8] != [0; 3] {
        return None;
    }
    let count = u32::from_le_bytes(bytes[8..12].try_into().ok()?) as usize;
    if count > ENTRY_CAP {
        return None;
    }
    let mut result = FileSelection {
        files: Vec::new(),
        depth_limited: bytes[4] & 1 != 0,
        truncated: bytes[4] & 2 != 0,
    };
    let mut rest = &bytes[12..];
    for _ in 0..count {
        let len = u16::from_le_bytes(rest.get(..2)?.try_into().ok()?) as usize;
        rest = &rest[2..];
        let path = core::str::from_utf8(rest.get(..len)?).ok()?;
        if !valid_relative(path) {
            return None;
        }
        result.files.push(String::from(path));
        rest = &rest[len..];
    }
    rest.is_empty().then_some(result)
}
