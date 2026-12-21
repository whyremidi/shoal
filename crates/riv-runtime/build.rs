use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=RIVE_STACK_RUNTIME_OUT");
    println!("cargo:rerun-if-changed=native/rive_stack_runtime.cpp");
    println!("cargo:rerun-if-changed=native/rive_stack_runtime_stub.cpp");

    let out = env::var("RIVE_STACK_RUNTIME_OUT")
        .ok()
        .map(PathBuf::from)
        .or_else(find_runtime_out);

    if let Some(runtime_out) = out {
        if runtime_out.join("librive.a").exists() {
            compile_linked(&runtime_out);
            return;
        }
    }
    compile_stub();
}

fn find_runtime_out() -> Option<PathBuf> {
    let candidates = [PathBuf::from("/tmp/rive-runtime/tests/out/release")];
    candidates.into_iter().find(|p| p.join("librive.a").exists())
}

fn compile_stub() {
    cc::Build::new()
        .cpp(true)
        .file("native/rive_stack_runtime_stub.cpp")
        .compile("rive_stack_runtime");
    println!("cargo:warning=MIT runtime libraries were not found; riv-runtime is a stub and playback is unavailable");
}

fn compile_linked(runtime_out: &PathBuf) {
    let vendor =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../vendor/rive-runtime");
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .compiler("clang++")
        .std("c++17")
        .flag("-flto")
        .file("native/rive_stack_runtime.cpp")
        .file(vendor.join("utils/no_op_factory.cpp"))
        .define("WITH_RIVE_TEXT", None)
        .define("WITH_RIVE_LAYOUT", None)
        .define("WITH_RIVE_AUDIO", None)
        .define("WITH_RIVE_SCRIPTING", None)
        .define("WITH_RIVE_SCRIPTING_LUAU", None)
        .define("EXTERNAL_RIVE_AUDIO_ENGINE", None)
        .define("RIVE_CANVAS", None)
        .define("RIVE_ORE", None)
        .define("ORE_BACKEND_GL", None)
        .define("WITH_RIVE_TOOLS", None)
        .define("RIVE_DESKTOP_GL", None)
        .define("YOGA_EXPORT", Some(""))
        .include(vendor.join("include"))
        .include(&vendor)
        .include(vendor.join("renderer/include"))
        .include(vendor.join("renderer"))
        .include(vendor.join("renderer/glad"))
        .include(vendor.join("renderer/glad/include"))
        .include(vendor.join("renderer/src"))
        .include(runtime_out.join("include"))
        .flag_if_supported("-fno-exceptions")
        .flag_if_supported("-fno-rtti")
        .flag_if_supported("-Wno-unused-parameter");
    build.compile("rive_stack_runtime");

    println!("cargo:rustc-link-search=native={}", runtime_out.display());
    for lib in [
        "rive_pls_renderer",
        "rive",
        "rive_decoders",
        "rive_harfbuzz",
        "rive_sheenbidi",
        "rive_yoga",
        "libpng",
        "libjpeg",
        "libwebp",
        "zlib",
        "miniaudio",
        "luau_vm",
        "luau_compiler",
        "glfw3",
    ] {
        if runtime_out.join(format!("lib{lib}.a")).exists() {
            println!("cargo:rustc-link-lib=static={lib}");
        }
    }
    println!("cargo:rustc-link-arg=-flto");
    println!("cargo:rustc-link-lib=stdc++");
    println!("cargo:rustc-link-lib=GL");
    println!("cargo:rustc-link-lib=EGL");
    println!("cargo:rustc-link-lib=X11");
    println!("cargo:rustc-link-lib=pthread");
    println!("cargo:rustc-link-lib=dl");
}
