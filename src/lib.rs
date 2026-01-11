#[allow(non_upper_case_globals, non_camel_case_types, non_snake_case)]
mod bindings {
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

pub use bindings::*;
use std::ffi::c_void;

#[unsafe(no_mangle)]
extern "C" fn __clear_cache(begin: *const c_void, end: *const c_void) {
    unsafe {
        clear_cache::clear_cache(begin, end);
    }
}
