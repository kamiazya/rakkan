//! Packages the WESL modules under src/shaders as the WESL package `rakkan_kernels`, in
//! OUT_DIR/rakkan_kernels.rs, which src/lib.rs includes (feature `shaders`; without it, this
//! script does nothing). Written by hand, adapted from the
//! build script of takakazu's evident-kernels crate.

fn main() {
    println!("cargo::rerun-if-changed=src/shaders");
    #[cfg(feature = "shaders")]
    wesl::PackageBuilder::new("rakkan_kernels")
        .scan_root("src/shaders")
        .expect("failed to scan the WESL modules in src/shaders")
        .validate()
        .expect("a WESL module in src/shaders is not valid")
        .build_artifact()
        .expect("failed to write the WESL package");
}
