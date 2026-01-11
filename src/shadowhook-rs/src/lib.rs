mod error;

#[allow(non_upper_case_globals, non_camel_case_types, non_snake_case)]
pub mod bindings {
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

use crate::bindings::{
    shadowhook_mode_t, shadowhook_mode_t_SHADOWHOOK_MODE_MULTI,
    shadowhook_mode_t_SHADOWHOOK_MODE_SHARED, shadowhook_mode_t_SHADOWHOOK_MODE_UNIQUE,
};
use crate::error::ShadowHookError;
use memfd::{FileSeal, Memfd, MemfdOptions};
use std::ffi::c_void;
use std::io::{Seek, SeekFrom, Write};
use std::os::fd::AsRawFd;

static DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/build/libshadowhook_nothing.so"));

#[unsafe(no_mangle)]
extern "C" fn __clear_cache(begin: *const c_void, end: *const c_void) {
    unsafe {
        clear_cache::clear_cache(begin, end);
    }
}

#[repr(u32)]
pub enum HookMode {
    Shared = shadowhook_mode_t_SHADOWHOOK_MODE_SHARED,
    Multi = shadowhook_mode_t_SHADOWHOOK_MODE_MULTI,
    Unique = shadowhook_mode_t_SHADOWHOOK_MODE_UNIQUE,
}

fn prepare_memfd() -> anyhow::Result<Memfd> {
    let fd = MemfdOptions::default()
        .allow_sealing(true)
        .create("libshadowhook_nothing.so")?;

    let mut file = fd.as_file();
    file.write_all(DATA)?;
    file.sync_data()?;
    file.seek(SeekFrom::Start(0))?;

    fd.add_seals(&[
        FileSeal::SealGrow,
        FileSeal::SealShrink,
        FileSeal::SealWrite,
        FileSeal::SealSeal,
    ])?;

    Ok(fd)
}

pub fn init(default_mode: HookMode, debuggable: bool) -> Result<(), ShadowHookError> {
    let fd = prepare_memfd()?;

    let errno = unsafe {
        bindings::shadowhook_init(
            default_mode as shadowhook_mode_t,
            debuggable,
            fd.as_raw_fd(),
        )
    };

    ShadowHookError::result(errno)
}
