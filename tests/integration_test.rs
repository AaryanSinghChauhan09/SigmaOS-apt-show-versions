//! Integration tests for the `apt-show-versions` CLI — AAA pattern.
//! Uses fixture dpkg status + APT `Packages` index files.

use std::path::PathBuf;
use std::process::Command;

const STATUS: &str = "Package: bash\n\
Status: install ok installed\n\
Priority: required\n\
Section: shells\n\
Installed-Size: 100\n\
Maintainer: Someone <s@example.com>\n\
Architecture: amd64\n\
Version: 5.2.15-1\n\
Description: GNU Bourne Again shell\n\
\n\
Package: vim\n\
Status: install ok installed\n\
Priority: optional\n\
Section: editors\n\
Installed-Size: 200\n\
Maintainer: Someone <s@example.com>\n\
Architecture: amd64\n\
Version: 2:9.0-1\n\
Description: Vi IMproved editor\n\
\n";

const PACKAGES: &str = "Package: bash\n\
Version: 5.2.15-2\n\
Architecture: amd64\n\
Description: GNU Bourne Again shell\n\
\n\
Package: vim\n\
Version: 2:9.0-1\n\
Architecture: amd64\n\
Description: Vi IMproved editor\n\
\n";

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_apt-show-versions"))
}

fn fixtures(tag: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("aptshowver-it-{}-{}", tag, std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let status = dir.join("status");
    std::fs::write(&status, STATUS).unwrap();
    let lists = dir.join("lists");
    std::fs::create_dir_all(&lists).unwrap();
    std::fs::write(lists.join("Packages"), PACKAGES).unwrap();
    (status, lists)
}

fn run(args: &[&str]) -> std::process::Output {
    bin().args(args).output().unwrap()
}

fn stdout(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn reports_installed_and_candidate() {
    // Arrange
    let (status, lists) = fixtures("report");
    let s = status.to_str().unwrap();
    let l = lists.to_str().unwrap();

    // Act
    let out = stdout(&run(&["--status", s, "--lists", l]));

    // Assert: bash has newer candidate; vim candidate == installed
    assert!(out.contains("bash=5.2.15-1,5.2.15-2"), "{out}");
    assert!(out.contains("vim=2:9.0-1"), "{out}");
    assert!(!out.contains("vim=2:9.0-1,"), "{out}");
}

#[test]
fn upgradable_filter_shows_only_upgrades() {
    // Arrange
    let (status, lists) = fixtures("upgradable");
    let s = status.to_str().unwrap();
    let l = lists.to_str().unwrap();

    // Act
    let out = stdout(&run(&["--status", s, "--lists", l, "-u"]));

    // Assert
    assert!(out.contains("bash="), "{out}");
    assert!(!out.contains("vim="), "{out}");
}

#[test]
fn no_lists_means_candidate_equals_installed() {
    // Arrange
    let (status, _) = fixtures("nolists");
    let s = status.to_str().unwrap();

    // Act
    let out = stdout(&run(&["--status", s, "--no-lists"]));

    // Assert: every line is pkg=ver with no candidate part
    for line in out.lines() {
        assert!(!line.contains(','), "unexpected candidate in {line}");
    }
    assert!(out.contains("bash=5.2.15-1"), "{out}");
}

#[test]
fn help_exits_zero_on_stdout() {
    let o = run(&["--help"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(stdout(&o).contains("usage: apt-show-versions"));
    assert!(o.stderr.is_empty());
}

#[test]
fn usage_errors_exit_nonzero() {
    // missing value for --status / --lists
    assert_eq!(run(&["--status"]).status.code(), Some(2));
    assert_eq!(run(&["--lists"]).status.code(), Some(2));
    // unknown option
    assert_eq!(run(&["--bogus"]).status.code(), Some(2));
    // positional arg rejected
    assert_eq!(run(&["extra"]).status.code(), Some(2));
}
