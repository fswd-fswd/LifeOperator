use std::env;
use std::path::PathBuf;
use std::process::Command;

fn find_nvcc() -> Option<PathBuf> {
    if let Ok(cuda_home) = env::var("CUDA_HOME") {
        let p = PathBuf::from(&cuda_home).join("bin").join("nvcc");
        if p.exists() {
            return Some(p);
        }
    }
    let default_p = PathBuf::from("/usr/local/cuda-12.8/bin/nvcc");
    if default_p.exists() {
        return Some(default_p);
    }
    if Command::new("nvcc").arg("--version").output().is_ok() {
        return Some(PathBuf::from("nvcc"));
    }
    None
}

fn main() {
    println!("cargo:rustc-check-cfg=cfg(has_cuda)");
    println!("cargo:rerun-if-changed=cuda/lo_accel.cu");
    println!("cargo:rerun-if-env-changed=CUDA_HOME");

    if env::var("CARGO_FEATURE_CUDA").is_err() {
        return;
    }

    let Some(nvcc) = find_nvcc() else {
        panic!(
            "Feature `cuda` requested for lo-cuda, but `nvcc` was not found in CUDA_HOME or PATH"
        );
    };

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let obj_path = out_dir.join("lo_accel.o");
    let lib_path = out_dir.join("liblo_accel_cuda.a");

    let status = Command::new(&nvcc)
        .args([
            "-O3",
            "-arch=sm_80",
            "-Xcompiler",
            "-fPIC",
            "-c",
            "cuda/lo_accel.cu",
            "-o",
        ])
        .arg(&obj_path)
        .status()
        .expect("Failed to invoke nvcc");

    if !status.success() {
        panic!("nvcc failed to compile cuda/lo_accel.cu");
    }

    let ar_status = Command::new("ar")
        .arg("crs")
        .arg(&lib_path)
        .arg(&obj_path)
        .status()
        .expect("Failed to invoke ar");
    if !ar_status.success() {
        panic!("ar failed to archive liblo_accel_cuda.a");
    }

    let cuda_lib_dir = env::var("CUDA_HOME")
        .map(|h| PathBuf::from(h).join("lib64"))
        .unwrap_or_else(|_| PathBuf::from("/usr/local/cuda-12.8/lib64"));

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-search=native={}", cuda_lib_dir.display());
    println!("cargo:rustc-link-lib=static=lo_accel_cuda");
    println!("cargo:rustc-link-lib=dylib=cudart");
    println!("cargo:rustc-link-lib=dylib=stdc++");
    println!("cargo:rustc-cfg=has_cuda");
}
