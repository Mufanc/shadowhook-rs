use bindgen::Builder;
use cmake::Config;
use std::env;
use std::env::consts::OS;
use std::error::Error;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let ndk_root = &PathBuf::from(env::var("ANDROID_NDK")?);
    let target_sdk = &env::var("TARGET_SDK")?;
    let host_tag = &format!("{}-x86_64", if OS == "macos" { "darwin" } else { OS });

    unsafe {
        env::set_var(
            "PATH",
            format!("{}:{}", env::var("PATH")?, env::var("PATH_EX")?),
        );
        env::set_var("HOST_TAG", host_tag);
    }

    let mut config = Config::new("shadowhook/src");

    config
        .generator("Ninja")
        .define("ANDROID_ABI", "arm64-v8a")
        .define("ANDROID_PLATFORM", format!("android-{target_sdk}"))
        .define("ANDROID_NDK", ndk_root)
        .define(
            "CMAKE_TOOLCHAIN_FILE",
            ndk_root.join("build/cmake/android.toolchain.cmake"),
        )
        .define("CMAKE_BUILD_TYPE", env::var("PROFILE")?)
        .build_target("shadowhook_libs");

    let dst = config.build();

    println!(
        "cargo:rustc-link-search=native={}",
        dst.join("build").display()
    );
    println!("cargo:rustc-link-lib=static=shadowhook");

    let platform_include_dir = ndk_root
        .join("toolchains/llvm/prebuilt")
        .join(host_tag)
        .join("sysroot/usr/include");

    let bindings = Builder::default()
        .header("shadowhook/src/include/shadowhook.h")
        .clang_arg("-Ishadowhook/src/include")
        .clang_arg(format!("-I{}", platform_include_dir.display()))
        .clang_arg(format!(
            "-I{}",
            platform_include_dir.join("aarch64-linux-android").display()
        ))
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate bindings");

    let output_dir = PathBuf::from(env::var("OUT_DIR")?);

    bindings.write_to_file(output_dir.join("bindings.rs"))?;

    Ok(())
}
