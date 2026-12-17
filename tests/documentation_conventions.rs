//! Enforces the documentation rules from AGENTS.md:
//! - every Markdown file has a `_Last updated: YYYY-MM-DD_` line under its title;
//! - every issue file has a status that matches the folder it lives in.

use std::fs;
use std::path::{Path, PathBuf};

const MARKDOWN_EXTENSION: &str = "md";
const TIMESTAMP_PREFIX: &str = "_Last updated: ";
const TIMESTAMP_SUFFIX: &str = "_";
const TITLE_PREFIX: &str = "# ";
const STATUS_PREFIX: &str = "Status: ";
const REASON_PREFIX: &str = "Reason: ";
const ISSUES_DIRECTORY: &str = "issues";
const OPEN_ISSUES_DIRECTORY: &str = "open";
const CLOSED_ISSUES_DIRECTORY: &str = "closed";
/// Folder index file that explains a folder instead of describing an issue.
const FOLDER_INDEX_FILE_NAME: &str = "README.md";
/// Directories that never contain project documentation.
const SKIPPED_DIRECTORY_NAMES: [&str; 2] = ["target", ".git"];

/// Allowed values of an issue's `Status:` line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IssueStatus {
    Open,
    Done,
    Deferred,
    NotDoing,
}

impl IssueStatus {
    fn from_label(label: &str) -> Option<Self> {
        match label {
            "open" => Some(Self::Open),
            "done" => Some(Self::Done),
            "deferred" => Some(Self::Deferred),
            "not-doing" => Some(Self::NotDoing),
            _ => None,
        }
    }

    fn is_closed(self) -> bool {
        !matches!(self, Self::Open)
    }
}

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn collect_markdown_files(directory: &Path, markdown_files: &mut Vec<PathBuf>) {
    let Ok(directory_entries) = fs::read_dir(directory) else {
        return;
    };
    for directory_entry in directory_entries.flatten() {
        let entry_path = directory_entry.path();
        let entry_name = directory_entry.file_name();
        if entry_path.is_dir() {
            let is_skipped = SKIPPED_DIRECTORY_NAMES
                .iter()
                .any(|skipped_name| entry_name == *skipped_name);
            if !is_skipped {
                collect_markdown_files(&entry_path, markdown_files);
            }
        } else if entry_path
            .extension()
            .is_some_and(|extension| extension == MARKDOWN_EXTENSION)
        {
            markdown_files.push(entry_path);
        }
    }
}

/// True for a string shaped like `YYYY-MM-DD` with a plausible month and day.
fn is_iso_date(candidate_date: &str) -> bool {
    let date_parts: Vec<&str> = candidate_date.split('-').collect();
    let [year, month, day] = date_parts.as_slice() else {
        return false;
    };
    let all_digits = |part: &str| part.chars().all(|character| character.is_ascii_digit());
    let has_expected_lengths = year.len() == 4 && month.len() == 2 && day.len() == 2;
    if !has_expected_lengths || ![year, month, day].iter().all(|part| all_digits(part)) {
        return false;
    }
    let month_number: u32 = month.parse().unwrap_or(0);
    let day_number: u32 = day.parse().unwrap_or(0);
    (1..=12).contains(&month_number) && (1..=31).contains(&day_number)
}

/// Returns an error message when the file lacks a title or timestamp line.
fn check_timestamp(markdown_path: &Path) -> Result<(), String> {
    let file_contents = fs::read_to_string(markdown_path).map_err(|error| error.to_string())?;
    let mut non_empty_lines = file_contents.lines().filter(|line| !line.trim().is_empty());
    let title_line = non_empty_lines.next().unwrap_or_default();
    if !title_line.starts_with(TITLE_PREFIX) {
        return Err("first line must be a `# Title`".to_string());
    }
    let timestamp_line = non_empty_lines.next().unwrap_or_default().trim();
    let timestamp_date = timestamp_line
        .strip_prefix(TIMESTAMP_PREFIX)
        .and_then(|rest| rest.strip_suffix(TIMESTAMP_SUFFIX));
    match timestamp_date {
        Some(date) if is_iso_date(date) => Ok(()),
        _ => Err(format!(
            "line after the title must be `{TIMESTAMP_PREFIX}YYYY-MM-DD{TIMESTAMP_SUFFIX}`, found `{timestamp_line}`"
        )),
    }
}

fn find_prefixed_value<'a>(file_contents: &'a str, prefix: &str) -> Option<&'a str> {
    file_contents
        .lines()
        .find_map(|line| line.trim().strip_prefix(prefix))
        .map(str::trim)
}

#[test]
fn every_markdown_file_has_a_last_updated_timestamp() {
    let mut markdown_files = Vec::new();
    collect_markdown_files(&repository_root(), &mut markdown_files);
    assert!(!markdown_files.is_empty(), "no Markdown files found");
    let violations: Vec<String> = markdown_files
        .iter()
        .filter_map(|markdown_path| {
            check_timestamp(markdown_path)
                .err()
                .map(|message| format!("{}: {message}", markdown_path.display()))
        })
        .collect();
    assert!(
        violations.is_empty(),
        "timestamp rule broken:\n{}",
        violations.join("\n")
    );
}

#[test]
fn issue_status_matches_its_folder() {
    let issues_root = repository_root().join(ISSUES_DIRECTORY);
    let mut violations = Vec::new();
    let mut checked_issue_count = 0;
    for folder_name in [OPEN_ISSUES_DIRECTORY, CLOSED_ISSUES_DIRECTORY] {
        let folder_path = issues_root.join(folder_name);
        assert!(
            folder_path.is_dir(),
            "missing directory {}",
            folder_path.display()
        );
        let mut issue_files = Vec::new();
        collect_markdown_files(&folder_path, &mut issue_files);
        let expects_closed = folder_name == CLOSED_ISSUES_DIRECTORY;
        for issue_path in issue_files {
            if issue_path
                .file_name()
                .is_some_and(|name| name == FOLDER_INDEX_FILE_NAME)
            {
                continue;
            }
            checked_issue_count += 1;
            let file_contents = fs::read_to_string(&issue_path).unwrap();
            let status = find_prefixed_value(&file_contents, STATUS_PREFIX)
                .and_then(IssueStatus::from_label);
            let problem = match status {
                None => Some("missing or unknown `Status:` (open, done, deferred, not-doing)"),
                Some(status) if status.is_closed() != expects_closed => {
                    Some("status does not match its open/closed folder")
                }
                Some(status)
                    if status.is_closed()
                        && find_prefixed_value(&file_contents, REASON_PREFIX)
                            .is_none_or(str::is_empty) =>
                {
                    Some("closed issue needs a `Reason:` line")
                }
                Some(_) => None,
            };
            if let Some(problem) = problem {
                violations.push(format!("{}: {problem}", issue_path.display()));
            }
        }
    }
    assert!(checked_issue_count > 0, "no issue files found");
    assert!(
        violations.is_empty(),
        "issue rule broken:\n{}",
        violations.join("\n")
    );
}

#[test]
fn iso_date_check_accepts_and_rejects_correctly() {
    assert!(is_iso_date("2026-12-17"));
    assert!(!is_iso_date("2026-13-01"));
    assert!(!is_iso_date("17-12-2026"));
    assert!(!is_iso_date("2026-1-01"));
}
