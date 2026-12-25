//! The default build of the library crates does not depend on the WESL compiler: `wesl` belongs
//! to the feature `gpu` (`shaders` of `rakkan-kernels`), for the GPU comparison only.
use std::process::Command;

/// The packages whose name starts with `wesl` in the normal and build dependencies that
/// `cargo tree` reports for `args`; dev-dependencies do not reach a user of the crates.
fn wesl_packages(args: &[&str]) -> Vec<String> {
    let output = Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["tree", "--locked", "--edges", "normal,build"])
        .args(["--prefix", "none", "--format", "{p}"])
        .args(args)
        .output()
        .expect("run cargo tree");
    assert!(
        output.status.success(),
        "cargo tree {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let tree = String::from_utf8(output.stdout).expect("UTF-8 output");
    assert!(tree.contains("rakkan-kernels"), "unexpected tree:\n{tree}");
    tree.lines()
        .filter(|line| line.starts_with("wesl"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn default_build_does_not_need_wesl() {
    let library = [
        "-p",
        "rakkan-format",
        "-p",
        "rakkan-embed",
        "-p",
        "rakkan-detect",
    ];
    assert_eq!(wesl_packages(&library), Vec::<String>::new());
    // Negative control: the same check sees wesl when the feature is on.
    let shaders = ["-p", "rakkan-kernels", "--features", "shaders"];
    assert!(!wesl_packages(&shaders).is_empty());
}
