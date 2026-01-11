use libc::{c_char, c_int, mode_t};
use shadowhook_rs::{shadowhook_get_errno, shadowhook_hook_sym_name, shadowhook_init, shadowhook_mode_t_SHADOWHOOK_MODE_UNIQUE, shadowhook_to_errmsg};
use std::error::Error;
use std::ffi::CStr;
use std::fs::File;
use std::io::Read;
use std::ptr;

type OpenatFn = fn(dirfd: c_int, pathname: *const c_char, flags: c_int, mode: mode_t) -> c_int;

static mut ORIG: *mut OpenatFn = ptr::null_mut();

extern "C" fn my_openat(
    dirfd: c_int,
    pathname: *const c_char,
    flags: c_int,
    mode: mode_t,
) -> c_int {
    println!("my openat: dirfd={dirfd} pathname={pathname:?} flags={flags:b} mode={mode:b}");

    unsafe { (*ORIG)(dirfd, pathname, flags, mode) }
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("main");

    unsafe {
        shadowhook_init(shadowhook_mode_t_SHADOWHOOK_MODE_UNIQUE, false);
        let stub = shadowhook_hook_sym_name(
            c"libc.so".as_ptr(),
            c"__openat".as_ptr(),
            my_openat as _,
            ORIG as _
        );

        let errno = shadowhook_get_errno();

        if stub.is_null() {
            let msg = shadowhook_to_errmsg(errno);
            let msg = CStr::from_ptr(msg).to_string_lossy();
            println!("hook failed: {stub:?}, {errno} - {msg}");
        } else if errno == 1 {
            println!("hook pending")
        }
    }

    let mut mkshrc = String::new();

    File::open("/system/etc/mkshrc")?.read_to_string(&mut mkshrc)?;

    println!("mkshrc content: {mkshrc}");

    Ok(())
}
