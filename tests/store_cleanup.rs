//! A test's store is removed when the test ends. This is the only test of its binary, and it counts only the folders of its own process (`c1ft-store-<pid>-<n>`): it used to count every
//! `c1ft-store-*` of the shared temp folder, which other tests of the same binary (and other processes) make and remove at the same time, so it failed now and then (macOS, chedim/c1ft#7).
use c1ft::format::parse;
use c1ft::run::run_test;
use std::path::Path;

fn mine() -> usize {
    let prefix = format!("c1ft-store-{}-", std::process::id());
    std::fs::read_dir(std::env::temp_dir()).unwrap().filter(|e| e.as_ref().map_or(false, |e| e.file_name().to_string_lossy().starts_with(&prefix))).count()
}

#[test]
fn a_store_is_removed_when_the_test_ends() {
    let before = mine();
    let ts = parse("t.c1ft", "test t\nstore\ngiven Note:a {\"n\": 1}\nrestart\nexists Note:a\n").unwrap();
    run_test(&ts[0], Path::new(".")).unwrap();
    assert_eq!(mine(), before, "a test left its store behind");
}
