use anyhow::Result;
use libc::{c_char, c_int, mode_t};
use shadowhook_rs::{
    shadowhook_get_errno, shadowhook_hook_sym_name,
    shadowhook_mode_t_SHADOWHOOK_MODE_UNIQUE, shadowhook_to_errmsg,
};
use std::ffi::CStr;
use std::fs::File;
use std::io::Read;
use std::{mem, ptr};

type OpenatFn = fn(dirfd: c_int, pathname: *const c_char, flags: c_int, mode: mode_t) -> c_int;

static mut ORIG: *const () = ptr::null_mut();

#[allow(static_mut_refs)]
extern "C" fn my_openat(
    dirfd: c_int,
    pathname: *const c_char,
    flags: c_int,
    mode: mode_t,
) -> c_int {
    println!("my_openat: dirfd={dirfd} pathname={pathname:?} flags={flags} mode={mode}");

    let fd = unsafe { (mem::transmute::<_, OpenatFn>(ORIG))(dirfd, pathname, flags, mode) };

    println!("my_openat: result={fd}");

    fd
}

fn print_error() {
    unsafe {
        let errno = shadowhook_get_errno();
        let msg = shadowhook_to_errmsg(errno);
        let msg = CStr::from_ptr(msg).to_string_lossy();
        println!("error {errno}: {msg}");
    }
}

fn main() -> Result<()> {
    println!("main");

    loop {
        unsafe {
            let res = shadowhook_rs::init(shadowhook_mode_t_SHADOWHOOK_MODE_UNIQUE, true)?;

            if res != 0 {
                print_error();
                break;
            }

            #[allow(static_mut_refs)]
            let stub = shadowhook_hook_sym_name(
                c"libc.so".as_ptr(),
                c"__openat".as_ptr(),
                my_openat as _,
                &ORIG as *const _ as _,
            );

            if stub.is_null() {
                print_error();
                break;
            }
        }

        break;
    }

    let mut mkshrc = String::new();

    File::open("/system/etc/mkshrc")?.read_to_string(&mut mkshrc)?;

    println!("mkshrc content: {mkshrc}");

    Ok(())
}
