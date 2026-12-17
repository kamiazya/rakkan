//! Helpers of the tests (`src/<domain>/<model>/tests.rs`). Written by hand, adapted from
//! takakazu's evident-kernels crate.
use std::borrow::Cow;

use wesl::resolver::PackageResolver;
use wesl::syntax::{ModulePath, PathOrigin};

/// How a function gives its result words. Every model here gives one u32.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// One u32 result.
    Value,
}

/// A function of a model: its name, the number of its u32 arguments, which are the first
/// columns of a row of test vectors, the first column of its expected result, the number of
/// words of the result (the columns from `expected` on), and how it gives them.
#[derive(Clone, Copy)]
pub(crate) struct Function {
    pub name: &'static str,
    pub arity: usize,
    pub expected: usize,
    pub words: usize,
    pub kind: Kind,
}

/// The rows of test vectors printed by a Lean generator: one row per line of `width` numbers
/// in base `radix` separated by single spaces; lines that start with `#` are comments.
/// Panics on a malformed line, and when there is no row.
pub(crate) fn rows(text: &str, radix: u32, width: usize) -> Vec<Vec<u32>> {
    let mut rows = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.starts_with('#') {
            continue;
        }
        let row: Vec<u32> = line
            .split(' ')
            .map(|f| {
                u32::from_str_radix(f, radix)
                    .unwrap_or_else(|e| panic!("vectors line {}: {f:?}: {e}", n + 1))
            })
            .collect();
        assert_eq!(row.len(), width, "vectors line {}: {line:?}", n + 1);
        rows.push(row);
    }
    assert!(!rows.is_empty(), "no test vectors");
    rows
}

/// Checks the Rust function `rust` of `f`, which returns the words of the result, on every
/// row.
pub(crate) fn check_rust(rows: &[Vec<u32>], f: Function, rust: impl Fn(&[u32]) -> Vec<u32>) {
    for (n, row) in rows.iter().enumerate() {
        let args = &row[..f.arity];
        assert_eq!(
            rust(args),
            &row[f.expected..f.expected + f.words],
            "{} ({:?}) on vector {n}, arguments {args:#010x?}",
            f.name,
            f.kind
        );
    }
}

/// Resolves the main module to `entry`, and every other module from the WESL package of
/// this crate.
struct EntryResolver<'a> {
    entry: &'a str,
    packages: PackageResolver,
}

impl wesl::Resolver for EntryResolver<'_> {
    fn resolve_source<'b>(
        &'b self,
        path: &ModulePath,
    ) -> Result<Cow<'b, str>, wesl::error::ResolveError> {
        if path.origin == PathOrigin::Absolute && path.components.is_empty() {
            Ok(Cow::Borrowed(self.entry))
        } else {
            self.packages.resolve_source(path)
        }
    }
}

/// Links the WESL module `entry`, which imports from the package `rakkan_kernels`, with the
/// wesl compiler (default `CompileOptions`) against [`crate::shaders::PACKAGE`], checks that
/// naga parses and validates the linked WGSL (`ValidationFlags::all()`, no optional
/// capabilities), and returns it.
pub(crate) fn link(entry: &str) -> String {
    let mut packages = PackageResolver::new();
    packages.add_package(&crate::shaders::PACKAGE);
    let wgsl = wesl::Compiler::new_with_resolver(
        wesl::CompileOptions::default(),
        EntryResolver { entry, packages },
    )
    .compile_root()
    .unwrap_or_else(|e| panic!("wesl failed to link the entry:\n{e}\n{entry}"))
    .to_string();
    let module = naga::front::wgsl::parse_str(&wgsl).unwrap_or_else(|e| {
        panic!(
            "naga cannot parse the linked WGSL:\n{}",
            e.emit_to_string(&wgsl)
        )
    });
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("naga rejects the linked WGSL:\n{}", e.emit_to_string(&wgsl)));
    wgsl
}
