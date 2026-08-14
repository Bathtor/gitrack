//! Windows CLI coverage for Git checkout surrogate aliases.

#![cfg(windows)]

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

use serde_json::Value;

const FIRST_ID: &str = "019fff2c-6cd3-7000-8000-000000000001";
const SECOND_ID: &str = "019fff2c-6cd3-7000-8000-000000000002";

#[test]
fn init_requires_acknowledgement_before_writing() {
    let (_temp, workdir) = empty_workdir();

    let output = run_with_input(&workdir, &["--json", "init", "--no-agents"], "n\n");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("creating issues and changing refs are not supported"));
    assert!(stderr.contains("no files were changed"));
    assert!(!workdir.join(".gitrack").exists());
    assert!(!workdir.join("issues").exists());
}

#[test]
fn init_accepts_explicit_acknowledgement() {
    let (_temp, workdir) = empty_workdir();

    let output = run_with_input(&workdir, &["--json", "init", "--no-agents"], "yes\n");

    assert!(output.status.success());
    assert!(workdir.join(".gitrack").join("config.toml").exists());
    assert!(workdir.join("issues").join("issues-by-id").is_dir());
}

#[test]
fn existing_issues_can_be_read_and_updated_without_changing_aliases() {
    let (_temp, workdir) = initialised_workdir();
    write_issue(&workdir, FIRST_ID, "project-first", "First issue");
    write_issue(&workdir, SECOND_ID, "project-second", "Second issue");
    let first_alias = workdir.join("issues").join("project-first.toml");
    let second_alias = workdir.join("issues").join("project-second.toml");
    let first_alias_before = fs::read(&first_alias).expect("read first alias");
    let second_alias_before = fs::read(&second_alias).expect("read second alias");

    let listed = run_success(&workdir, &["--json", "list"]);
    assert!(String::from_utf8_lossy(&listed.stdout).contains("project-first"));

    let updated = run_success(
        &workdir,
        &[
            "--json",
            "update",
            "project-first",
            "--title",
            "Updated on Windows",
        ],
    );
    let updated: Value = serde_json::from_slice(&updated.stdout).expect("parse update JSON");
    assert_eq!(updated["title"], "Updated on Windows");

    run_success(
        &workdir,
        &[
            "--json",
            "link",
            "project-first",
            "project-second",
            "--label",
            "relates to",
        ],
    );
    let linked = run_success(&workdir, &["--json", "show", "project-first"]);
    let linked: Value = serde_json::from_slice(&linked.stdout).expect("parse show JSON");
    assert_eq!(linked["links"][0]["target"]["ref"], "project-second");

    run_success(
        &workdir,
        &[
            "--json",
            "unlink",
            "project-first",
            "project-second",
            "--label",
            "relates to",
        ],
    );
    run_success(
        &workdir,
        &["--json", "comment", "project-first", "Windows note"],
    );

    assert_eq!(
        fs::read(first_alias).expect("read first alias"),
        first_alias_before
    );
    assert_eq!(
        fs::read(second_alias).expect("read second alias"),
        second_alias_before
    );
}

#[test]
fn alias_mutating_commands_fail_before_changing_state() {
    let (_temp, workdir) = initialised_workdir();
    write_issue(&workdir, FIRST_ID, "project-first", "First issue");
    let issue_path = canonical_issue_path(&workdir, FIRST_ID);
    let issue_before = fs::read(&issue_path).expect("read issue before failures");
    let alias_path = workdir.join("issues").join("project-first.toml");
    let alias_before = fs::read(&alias_path).expect("read alias before failures");

    for (args, operation) in [
        (
            vec!["create", "Unsupported issue"],
            "issue creation (`gitrack create`)",
        ),
        (
            vec!["ref", "project-first", "project-renamed"],
            "ref changes (`gitrack ref`)",
        ),
        (
            vec!["update", "project-first", "--ref", "project-renamed"],
            "ref changes (`gitrack update --ref`)",
        ),
    ] {
        let output = run_failure(&workdir, &args);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(operation));
        assert!(stderr.contains("not supported on Windows"));
    }

    assert_eq!(
        fs::read(issue_path).expect("read preserved issue"),
        issue_before
    );
    assert_eq!(
        fs::read(alias_path).expect("read preserved alias"),
        alias_before
    );
    assert!(!workdir.join("issues").join("project-renamed.toml").exists());
    assert_eq!(
        fs::read_dir(workdir.join("issues").join("issues-by-id"))
            .expect("read issue data dir")
            .count(),
        1
    );
}

#[test]
fn windows_help_marks_unsupported_operations_and_omits_beads_import() {
    let (_temp, workdir) = empty_workdir();

    let root_help = run_success(&workdir, &["--help"]);
    let root_help = String::from_utf8_lossy(&root_help.stdout);
    assert!(root_help.contains("Create a new issue (unsupported on Windows)"));
    assert!(root_help.contains("Rename or regenerate an issue ref (unsupported on Windows)"));

    let update_help = run_success(&workdir, &["update", "--help"]);
    let update_help = String::from_utf8_lossy(&update_help.stdout);
    assert!(update_help.contains("Rename the user-visible ref (unsupported on Windows)"));

    let importer = run_failure(&workdir, &["import-beads", "--help"]);
    assert!(String::from_utf8_lossy(&importer.stderr).contains("unrecognized subcommand"));
}

fn empty_workdir() -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().expect("create tempdir");
    let workdir = temp.path().join("project");
    fs::create_dir(&workdir).expect("create project dir");
    fs::create_dir(workdir.join(".git")).expect("create fake git dir");
    (temp, workdir)
}

fn initialised_workdir() -> (tempfile::TempDir, PathBuf) {
    let (temp, workdir) = empty_workdir();
    let output = run_with_input(&workdir, &["--json", "init", "--no-agents"], "y\n");
    assert!(
        output.status.success(),
        "init failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    (temp, workdir)
}

fn write_issue(workdir: &Path, id: &str, reference: &str, title: &str) {
    let issue_path = canonical_issue_path(workdir, id);
    let document = format!(
        "id = \"{id}\"\nref = \"{reference}\"\ntitle = \"{title}\"\nstatus = \"open\"\ntype = \"task\"\npriority = 3\ncreated_at = \"2026-08-14T08:00:00Z\"\nupdated_at = \"2026-08-14T08:00:00Z\"\n"
    );
    fs::write(issue_path, document).expect("write canonical issue");
    let alias_path = workdir.join("issues").join(format!("{reference}.toml"));
    fs::write(alias_path, format!("issues-by-id/{id}.toml")).expect("write alias surrogate");
}

fn canonical_issue_path(workdir: &Path, id: &str) -> PathBuf {
    workdir
        .join("issues")
        .join("issues-by-id")
        .join(format!("{id}.toml"))
}

fn run_success(workdir: &Path, args: &[&str]) -> Output {
    let output = Command::new(env!("CARGO_BIN_EXE_gitrack"))
        .current_dir(workdir)
        .args(args)
        .output()
        .expect("run gitrack");
    assert!(
        output.status.success(),
        "gitrack failed\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn run_failure(workdir: &Path, args: &[&str]) -> Output {
    let output = Command::new(env!("CARGO_BIN_EXE_gitrack"))
        .current_dir(workdir)
        .args(args)
        .output()
        .expect("run gitrack");
    assert!(!output.status.success());
    output
}

fn run_with_input(workdir: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_gitrack"))
        .current_dir(workdir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn gitrack");
    child
        .stdin
        .take()
        .expect("open gitrack stdin")
        .write_all(input.as_bytes())
        .expect("write gitrack stdin");
    child.wait_with_output().expect("wait for gitrack")
}
