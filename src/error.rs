//! Error types for the Git-native issue tracker.

use std::path::PathBuf;

use snafu::Snafu;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum Error {
    #[snafu(display("not inside a Git working tree from {}", start.display()))]
    NotGitRepository { start: PathBuf },

    #[snafu(display("issue store is already initialised at {}", path.display()))]
    AlreadyInitialised { path: PathBuf },

    #[snafu(display("issue store is not initialised; run `gitrack init` first in {}", root.display()))]
    MissingStore { root: PathBuf },

    #[snafu(display("failed to create directory {}: {source}", path.display()))]
    CreateDir {
        path: PathBuf,
        source: std::io::Error,
    },

    #[snafu(display("failed to determine current directory: {source}"))]
    CurrentDir { source: std::io::Error },

    #[snafu(display("failed to canonicalise {}: {source}", path.display()))]
    CanonicalisePath {
        path: PathBuf,
        source: std::io::Error,
    },

    #[snafu(display("failed to read directory {}: {source}", path.display()))]
    ReadDir {
        path: PathBuf,
        source: std::io::Error,
    },

    #[snafu(display("failed to read {}: {source}", path.display()))]
    ReadFile {
        path: PathBuf,
        source: std::io::Error,
    },

    #[snafu(display("failed to read metadata for {}: {source}", path.display()))]
    ReadMetadata {
        path: PathBuf,
        source: std::io::Error,
    },

    #[snafu(display("failed to read symlink {}: {source}", path.display()))]
    ReadLink {
        path: PathBuf,
        source: std::io::Error,
    },

    #[snafu(display("failed to write {}: {source}", path.display()))]
    WriteFile {
        path: PathBuf,
        source: std::io::Error,
    },

    #[snafu(display("failed to remove {}: {source}", path.display()))]
    RemoveFile {
        path: PathBuf,
        source: std::io::Error,
    },

    #[snafu(display(
        "failed to create symlink {} -> {}: {source}",
        path.display(),
        target.display()
    ))]
    CreateSymlink {
        path: PathBuf,
        target: PathBuf,
        source: std::io::Error,
    },

    #[snafu(display(
        "symlink ref aliases are not supported on this platform: {} -> {}",
        path.display(),
        target.display()
    ))]
    UnsupportedSymlink { path: PathBuf, target: PathBuf },

    #[snafu(display(
        "{operation} is not supported on Windows because gitrack cannot create the required symlink ref aliases; use a symlink-capable checkout"
    ))]
    UnsupportedWindowsOperation { operation: &'static str },

    #[snafu(display("failed to read the Windows initialisation acknowledgement: {source}"))]
    ReadStdin { source: std::io::Error },

    #[snafu(display("failed to write the Windows initialisation warning: {source}"))]
    WriteStderr { source: std::io::Error },

    #[snafu(display("Windows initialisation was not acknowledged; no files were changed"))]
    WindowsInitNotAcknowledged,

    #[snafu(display("failed to parse TOML from {}: {source}", path.display()))]
    ParseToml {
        path: PathBuf,
        source: Box<dyn std::error::Error + Send + Sync>,
    },

    #[snafu(display("failed to serialise TOML: {source}"))]
    SerialiseToml { source: toml::ser::Error },

    #[snafu(display("failed to serialise JSON: {source}"))]
    SerialiseJson { source: serde_json::Error },

    #[snafu(display("failed to write to stdout: {source}"))]
    WriteStdout { source: std::io::Error },

    #[snafu(display("invalid AGENTS.md at {}: {reason}", path.display()))]
    InvalidAgentsFile { path: PathBuf, reason: String },

    #[snafu(display("failed to format timestamp: {source}"))]
    FormatTime { source: time::error::Format },

    #[snafu(display("invalid ref `{reference}`: {reason}"))]
    InvalidRef {
        reference: String,
        reason: &'static str,
    },

    #[snafu(display("invalid issue directory `{path}`: {reason}"))]
    InvalidIssueDir { path: String, reason: &'static str },

    #[snafu(display("invalid issue kind `{kind}`: {reason}"))]
    InvalidIssueKind { kind: String, reason: &'static str },

    #[snafu(display("invalid issue file name {}: {reason}", path.display()))]
    InvalidIssueFileName { path: PathBuf, reason: &'static str },

    #[snafu(display(
        "issue file {} is named for UUID {file_id}, but contains issue UUID {issue_id}",
        path.display()
    ))]
    IssueFileNameMismatch {
        path: PathBuf,
        file_id: uuid::Uuid,
        issue_id: uuid::Uuid,
    },

    #[snafu(display(
        "duplicate issue UUID {id} in {} and {}",
        first_path.display(),
        duplicate_path.display()
    ))]
    DuplicateIssueId {
        id: uuid::Uuid,
        first_path: PathBuf,
        duplicate_path: PathBuf,
    },

    #[snafu(display(
        "duplicate issue ref `{reference}` for issue UUIDs {first_id} and {duplicate_id}; resolve by running `gitrack ref <uuid> <new-ref>` with one of those UUIDs"
    ))]
    DuplicateIssueRef {
        reference: String,
        first_id: uuid::Uuid,
        duplicate_id: uuid::Uuid,
    },

    #[snafu(display("missing ref alias `{reference}` at {}", path.display()))]
    MissingRefAlias { reference: String, path: PathBuf },

    #[snafu(display("invalid ref alias {}: {reason}", path.display()))]
    InvalidRefAlias { path: PathBuf, reason: String },

    #[snafu(display(
        "ref alias {} points to {}, but expected {}",
        path.display(),
        actual.display(),
        expected.display()
    ))]
    RefAliasTargetMismatch {
        path: PathBuf,
        expected: PathBuf,
        actual: PathBuf,
    },

    #[snafu(display("ref `{reference}` is already used by another issue"))]
    RefExists { reference: String },

    #[snafu(display("issue `{reference}` was not found"))]
    IssueNotFound { reference: String },

    #[snafu(display("issue ref `{reference}` is ambiguous; matching UUIDs: {matches}"))]
    AmbiguousIssue { reference: String, matches: String },

    #[snafu(display("issue `{issue}` cannot depend on itself"))]
    SelfDependency { issue: String },

    #[snafu(display("issue `{issue}` depends on missing blocker UUID {blocker}"))]
    MissingDependency { issue: String, blocker: uuid::Uuid },

    #[snafu(display("issue `{issue}` has invalid relationship field `{field}`: {reason}"))]
    InvalidRelationship {
        issue: String,
        field: &'static str,
        reason: String,
    },

    #[snafu(display("invalid relationship command: {reason}"))]
    InvalidRelationshipCommand { reason: String },

    #[snafu(display(
        "issue `{issue}` relationship field `{field}` references missing issue UUID {target}"
    ))]
    MissingRelationshipTarget {
        issue: String,
        field: &'static str,
        target: uuid::Uuid,
    },

    #[snafu(display(
        "issue `{issue}` relationship field `{field}` references {target}, but target field `{target_field}` does not mirror it"
    ))]
    RelationshipMirrorMismatch {
        issue: String,
        field: &'static str,
        target: uuid::Uuid,
        target_field: &'static str,
    },

    #[snafu(display(
        "issue `{issue}` has a parent/child hierarchy cycle through issue UUID {ancestor}"
    ))]
    HierarchyCycle { issue: String, ancestor: uuid::Uuid },

    #[snafu(display("invalid status `{status}`; expected one of: open, in-progress, closed"))]
    InvalidStatus { status: String },

    #[snafu(display(
        "issue `{reference}` has resolved status `{status}`; reopen it before claiming"
    ))]
    ResolvedIssue { reference: String, status: String },

    /// A close was requested while at least one direct child was unfinished.
    #[snafu(display(
        "cannot close `{parent}` while it has unfinished children ({children}). Close them, use --recursive, or unlink children that belong elsewhere."
    ))]
    UnfinishedChildren { parent: String, children: String },

    /// A status change or proposed child link would put unfinished work under a closed parent.
    #[snafu(display(
        "child `{child}` cannot be unfinished under closed parent `{parent}`. Reopen the parent first."
    ))]
    ClosedParent { parent: String, child: String },

    #[snafu(display("import failed: {reason}"))]
    Import { reason: String },
}
