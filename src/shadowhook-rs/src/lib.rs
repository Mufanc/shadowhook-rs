#[allow(non_upper_case_globals, non_camel_case_types, non_snake_case)]
mod bindings {
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

use anyhow::Result;
pub use bindings::*;
use libc::c_int;
use memfd::{FileSeal, MemfdOptions};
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

pub fn init(default_mode: shadowhook_mode_t, debuggable: bool) -> Result<c_int> {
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

    // Todo:
    let code = unsafe { shadowhook_init(default_mode, debuggable, fd.as_raw_fd()) };

    Ok(code)
}
