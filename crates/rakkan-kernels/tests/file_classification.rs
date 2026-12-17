//! Every file of this crate is either generated (its path is listed in
//! `lean/evident-kernels.sha256`) or hand-written (listed in `hand-written.txt`), never both,
//! and every listed file exists. Written by hand.
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The paths of a list: one per line, the last whitespace-separated field (so that both
/// `sha256sum` output and plain paths work), skipping blank lines and `#` comments.
fn paths_of(text: &str) -> impl Iterator<Item = String> + '_ {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.split_whitespace().last().map(str::to_owned))
}

fn listed_paths(text: &str) -> BTreeSet<String> {
    paths_of(text).collect()
}

/// The paths that a list gives more than once, each reported once, in sorted order.
fn repeated_paths(text: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut repeated = BTreeSet::new();
    for path in paths_of(text) {
        if !seen.insert(path.clone()) {
            repeated.insert(path);
        }
    }
    repeated.into_iter().collect()
}

/// The problems of a classification, empty when every file is in exactly one list and every
/// listed file exists.
fn classification_problems(
    files: &BTreeSet<String>,
    generated: &BTreeSet<String>,
    hand_written: &BTreeSet<String>,
) -> Vec<String> {
    let mut problems = Vec::new();
    for f in files {
        if !generated.contains(f) && !hand_written.contains(f) {
            problems.push(format!("unclassified: {f}"));
        }
    }
    for f in generated.intersection(hand_written) {
        problems.push(format!("both generated and hand-written: {f}"));
    }
    for f in generated.union(hand_written) {
        if !files.contains(f) {
            problems.push(format!("listed but missing: {f}"));
        }
    }
    problems
}

fn crate_files(root: &Path, dir: &Path, out: &mut BTreeSet<String>) {
    for entry in fs::read_dir(dir).expect("read the crate directory") {
        let path = entry.expect("read a directory entry").path();
        if path.is_dir() {
            crate_files(root, &path, out);
        } else {
            let relative = path.strip_prefix(root).expect("a path under the crate");
            let parts: Vec<_> = relative
                .iter()
                .map(|p| p.to_str().expect("a UTF-8 path"))
                .collect();
            out.insert(parts.join("/"));
        }
    }
}

#[test]
fn every_file_is_generated_or_hand_written() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |p: &Path| fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let generated_text = read(&root.join("../../lean/evident-kernels.sha256"));
    let hand_written_text = read(&root.join("hand-written.txt"));
    assert_eq!(
        repeated_paths(&generated_text),
        Vec::<String>::new(),
        "lean/evident-kernels.sha256 lists each file once"
    );
    assert_eq!(
        repeated_paths(&hand_written_text),
        Vec::<String>::new(),
        "hand-written.txt lists each file once"
    );
    let generated = listed_paths(&generated_text);
    let hand_written = listed_paths(&hand_written_text);
    let mut files = BTreeSet::new();
    crate_files(root, root, &mut files);
    assert_eq!(
        generated.len(),
        15,
        "lean/evident-kernels.sha256 lists 15 generated files"
    );
    let problems = classification_problems(&files, &generated, &hand_written);
    assert!(
        problems.is_empty(),
        "files of crates/rakkan-kernels:\n{}",
        problems.join("\n")
    );
}

// Negative controls: the classifier reports each kind of problem on synthetic lists.

fn set(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|p| (*p).to_owned()).collect()
}

#[test]
fn classifier_accepts_a_complete_classification() {
    let problems =
        classification_problems(&set(&["a.rs", "b.rs"]), &set(&["a.rs"]), &set(&["b.rs"]));
    assert_eq!(problems, Vec::<String>::new());
}

#[test]
fn classifier_reports_an_unclassified_file() {
    let problems = classification_problems(
        &set(&["a.rs", "b.rs", "new.rs"]),
        &set(&["a.rs"]),
        &set(&["b.rs"]),
    );
    assert_eq!(problems, ["unclassified: new.rs"]);
}

#[test]
fn classifier_reports_a_file_in_both_lists() {
    let problems = classification_problems(
        &set(&["a.rs", "b.rs"]),
        &set(&["a.rs"]),
        &set(&["a.rs", "b.rs"]),
    );
    assert_eq!(problems, ["both generated and hand-written: a.rs"]);
}

#[test]
fn classifier_reports_a_missing_listed_file() {
    let problems = classification_problems(
        &set(&["a.rs"]),
        &set(&["a.rs", "gone.rs"]),
        &set(&["gone2.rs"]),
    );
    assert_eq!(
        problems,
        [
            "listed but missing: gone.rs",
            "listed but missing: gone2.rs"
        ]
    );
}

#[test]
fn list_parser_reads_sha256sum_lines_and_skips_comments() {
    let text = "# comment\n\n0123abcd  src/a.rs\nsrc/b.rs\n";
    assert_eq!(listed_paths(text), set(&["src/a.rs", "src/b.rs"]));
}

#[test]
fn list_parser_reports_a_path_given_twice() {
    let text = "src/a.rs\n0123abcd  src/b.rs\n# src/a.rs\nsrc/b.rs\nsrc/a.rs\nsrc/c.rs\n";
    assert_eq!(repeated_paths(text), ["src/a.rs", "src/b.rs"]);
    assert_eq!(repeated_paths("src/a.rs\nsrc/b.rs\n"), Vec::<String>::new());
}
