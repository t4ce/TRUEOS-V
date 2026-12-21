//! Read-only OS display assets, copied from the kernel's single image registry.
//! Embedded images are encoded JPEG/PNG. Firmware BGRT is optional RGBA8.

use alloc::{boxed::Box, vec::Vec};

pub const FORMAT_JPEG: u32 = 1;
pub const FORMAT_RGBA8: u32 = 2;
pub const FORMAT_PNG: u32 = 3;
const READ_CHUNK_BYTES: usize = 16 * 1024;
const MAX_SOURCE_BYTES: usize = 64 * 1024 * 1024;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Info {
    pub format: u32,
    pub width: u32,
    pub height: u32,
    pub byte_len: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Asset {
    Logo,
    IntelGraphics,
}

/// Complete directly embedded image inventory; excludes firmware and derived views.
pub const EMBEDDED: [Asset; 2] = [Asset::Logo, Asset::IntelGraphics];

impl Asset {
    pub const fn source(self) -> &'static str {
        match self {
            Self::Logo => "kernel:logo",
            Self::IntelGraphics => "kernel:intel-graphics",
        }
    }
}

/// Caller-owned bytes; no pointer or mutable lease into kernel asset storage.
pub struct Data {
    pub info: Info,
    pub bytes: Box<[u8]>,
}

fn read_source(name: &str) -> Result<Data, i32> {
    if name.is_empty() {
        return Err(-3);
    }

    let mut raw_info = crate::bp_abi::TrueosImageSourceInfo {
        format: 0,
        width: 0,
        height: 0,
        byte_len: 0,
    };
    let status = unsafe {
        crate::bp_abi::trueos_cabi_image_source_info(name.as_ptr(), name.len(), &mut raw_info)
    };
    if status != 0 {
        return Err(status);
    }
    let info = Info {
        format: raw_info.format,
        width: raw_info.width,
        height: raw_info.height,
        byte_len: raw_info.byte_len,
    };
    let byte_len = info.byte_len as usize;
    if byte_len == 0 || byte_len > MAX_SOURCE_BYTES {
        return Err(-3);
    }

    let mut bytes = alloc::vec![0; byte_len];
    let mut offset = 0usize;
    while offset < bytes.len() {
        let end = core::cmp::min(offset.saturating_add(READ_CHUNK_BYTES), bytes.len());
        let copied = unsafe {
            crate::bp_abi::trueos_cabi_image_source_read(
                name.as_ptr(),
                name.len(),
                offset,
                bytes[offset..end].as_mut_ptr(),
                end - offset,
            )
        };
        if copied <= 0 {
            return Err(if copied < 0 { copied as i32 } else { -7 });
        }
        let copied = copied as usize;
        if copied > end - offset {
            return Err(-7);
        }
        offset += copied;
    }
    Ok(Data {
        info,
        bytes: bytes.into_boxed_slice(),
    })
}

pub fn read(asset: Asset) -> Result<Data, i32> {
    read_source(asset.source())
}

/// Firmware logo is opt-in and may be absent on this machine.
pub fn bgrt() -> Result<Option<Data>, i32> {
    match read_source("kernel:bgrt") {
        Ok(data) => Ok(Some(data)),
        Err(-3) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Convenience JPEG buffer for image decoders.
pub fn logo_jpeg() -> Result<Vec<u8>, i32> {
    let data = read(Asset::Logo)?;
    if data.info.format != FORMAT_JPEG {
        return Err(-3);
    }
    Ok(data.bytes.into_vec())
}
