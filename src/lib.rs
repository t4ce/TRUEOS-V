#![no_std]

extern crate alloc;

#[cfg(feature = "native-c-alloc")]
pub mod native_c_alloc;
#[cfg(feature = "native-c-clock")]
pub mod native_c_clock;

pub mod collections;
pub mod content_identity;
pub mod fmt;
pub mod iter;
/// The shared 6x11 glyph source and its line/quad geometry.
pub use microfont_upstream as microfont;
pub mod vled {
    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub struct Rgb8 {
        pub r: u8,
        pub g: u8,
        pub b: u8,
    }

    impl Rgb8 {
        pub const fn new(r: u8, g: u8, b: u8) -> Self {
            Self { r, g, b }
        }
    }

    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub enum Effect {
        Solid,
        Breathing,
        Rainbow,
        Off,
    }
}

pub mod borrow;
pub mod bp_abi;
pub mod child_hull;
pub mod env;
pub mod ffi;
#[doc(hidden)]
pub mod legacy_fs_abi;
pub mod os_assets;
pub mod qjs_abi;
pub mod spirit_agents;
pub mod sync;
pub mod terminal_style;
pub mod varchive;
pub mod vaudio;
pub mod vbios;
pub mod vcabi;
pub mod vclock;
pub mod vdrag;
pub mod vfetch;
pub mod vfont;
#[doc(hidden)]
pub mod vfs;
pub mod vfs_async;
pub mod vgpu;
pub mod vhyperv_mcp;
pub mod vinput;
#[doc(hidden)]
pub mod vio;
pub mod vkey;
pub mod vlifecycle;
pub mod vlog;
pub mod vmail;
pub mod vmedia;
pub mod vnet;
pub mod vnetfs;
pub mod vpci;
pub mod vprint2d;
pub mod vprinter;
pub mod vrapl;
pub mod vselection;
pub mod vshell;
pub mod vsys;
pub mod vsystem_services;
pub mod vthermal;
#[cfg(feature = "tracing")]
pub mod vtrace;
pub mod vusb;
/// WC3-private 32-bit execution transport. Remains unavailable to unrelated
/// Blueprints until a second real consumer justifies promotion.
#[cfg(feature = "wc3-x86")]
pub mod vx86;
#[doc(hidden)]
pub mod worker_abi;
#[cfg(feature = "wc3-x86")]
#[doc(hidden)]
pub mod xpapp_wc3_abi;
