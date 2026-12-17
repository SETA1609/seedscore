//! Enforces the documentation rules from AGENTS.md:
//! - every Markdown file has a `_Last updated: YYYY-MM-DDTHH:MM:SSZ_` (UTC) line under its title;
//! - an issue's folder (open/closed) is its only status; closed issues give a Reason;
//! - every issue is named `ROLE_SNN_INN` with a known role and an existing story;
//! - a branch has at most one plan, at `docs/plan.md`.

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
const STORIES_DIRECTORY: &str = "stories";
const ROLES_DOCUMENT_PATH: &str = "docs/roles.md";
const ROADMAP_DOCUMENT_PATH: &str = "docs/roadmap.md";
/// The old per-change plan folder, replaced by the single `docs/plan.md`.
const RETIRED_PLANS_DIRECTORY_PATH: &str = "docs/plans";
const ISSUE_ID_SEPARATOR: char = '_';
const ISSUE_SLUG_SEPARATOR: char = '-';
const STORY_PREFIX: char = 'S';
const ISSUE_NUMBER_PREFIX: char = 'I';
/// Digits in a story or issue number, as in `S01` or `I01`.
const SEQUENCE_NUMBER_DIGITS: usize = 2;
/// Directories that never contain project documentation.
const SKIPPED_DIRECTORY_NAMES: [&str; 2] = ["target", ".git"];

/// Separates the closing kind from the explanation in a `Reason:` line,
/// as in `Reason: done - delivered in PR 1`.
const REASON_KIND_SEPARATOR: char = ' ';

/// Why a closed issue was closed: the first word of its `Reason:` line.
/// Whether an issue is open or closed comes only from its folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClosingKind {
    Done,
    Deferred,
    NotDoing,
}

impl ClosingKind {
    fn from_label(label: &str) -> Option<Self> {
        match label {
            "done" => Some(Self::Done),
            "deferred" => Some(Self::Deferred),
            "not-doing" => Some(Self::NotDoing),
            _ => None,
        }
    }
}

/// The folder an issue lives in; this alone decides whether it is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IssueFolder {
    Open,
    Closed,
}

impl IssueFolder {
    fn directory_name(self) -> &'static str {
        match self {
            Self::Open => OPEN_ISSUES_DIRECTORY,
            Self::Closed => CLOSED_ISSUES_DIRECTORY,
        }
    }
}

/// Checks one issue against the folder rules. Returns a problem, if any.
fn check_issue_against_folder(
    issue_folder: IssueFolder,
    file_contents: &str,
) -> Option<&'static str> {
    let has_status_line = find_prefixed_value(file_contents, STATUS_PREFIX).is_some();
    let reason_value = find_prefixed_value(file_contents, REASON_PREFIX);
    let closing_kind = reason_value.and_then(|reason| {
        ClosingKind::from_label(
            reason
                .split(REASON_KIND_SEPARATOR)
                .next()
                .unwrap_or_default(),
        )
    });
    match (issue_folder, has_status_line, reason_value, closing_kind) {
        (_, true, _, _) => Some("remove the `Status:` line; the folder is the status"),
        (IssueFolder::Open, false, Some(_), _) => Some("open issue must not have a `Reason:` line"),
        (IssueFolder::Open, false, None, _) => None,
        (IssueFolder::Closed, false, None, _) => Some("closed issue needs a `Reason:` line"),
        (IssueFolder::Closed, false, Some(_), None) => {
            Some("`Reason:` must start with done, deferred or not-doing")
        }
        (IssueFolder::Closed, false, Some(_), Some(_)) => None,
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

/// Separates the date from the time in an ISO 8601 timestamp.
const DATE_TIME_SEPARATOR: char = 'T';
/// ISO 8601 suffix meaning the time is in UTC.
const UTC_SUFFIX: char = 'Z';
/// The timestamp format shown in error messages.
const UTC_TIMESTAMP_FORMAT: &str = "YYYY-MM-DDTHH:MM:SSZ";

/// True for a UTC timestamp shaped like `2026-12-17T13:25:00Z`.
fn is_utc_timestamp(candidate_timestamp: &str) -> bool {
    let Some(without_utc_suffix) = candidate_timestamp.strip_suffix(UTC_SUFFIX) else {
        return false;
    };
    let Some((date_part, time_part)) = without_utc_suffix.split_once(DATE_TIME_SEPARATOR) else {
        return false;
    };
    is_iso_date(date_part) && is_time_of_day(time_part)
}

/// True for a string shaped like `HH:MM:SS` within a 24-hour day.
fn is_time_of_day(candidate_time: &str) -> bool {
    let time_parts: Vec<&str> = candidate_time.split(':').collect();
    let [hours, minutes, seconds] = time_parts.as_slice() else {
        return false;
    };
    let parse_two_digits = |part: &str| {
        (part.len() == 2 && part.chars().all(|character| character.is_ascii_digit()))
            .then(|| part.parse::<u32>().ok())
            .flatten()
    };
    match (
        parse_two_digits(hours),
        parse_two_digits(minutes),
        parse_two_digits(seconds),
    ) {
        (Some(hour_number), Some(minute_number), Some(second_number)) => {
            hour_number < 24 && minute_number < 60 && second_number < 60
        }
        _ => false,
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
    let timestamp_value = timestamp_line
        .strip_prefix(TIMESTAMP_PREFIX)
        .and_then(|rest| rest.strip_suffix(TIMESTAMP_SUFFIX));
    match timestamp_value {
        Some(timestamp) if is_utc_timestamp(timestamp) => Ok(()),
        _ => Err(format!(
            "line after the title must be `{TIMESTAMP_PREFIX}{UTC_TIMESTAMP_FORMAT}{TIMESTAMP_SUFFIX}` (UTC), found `{timestamp_line}`"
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
fn issue_folder_is_the_only_status() {
    let issues_root = repository_root().join(ISSUES_DIRECTORY);
    let mut violations = Vec::new();
    let mut checked_issue_count = 0;
    for issue_folder in [IssueFolder::Open, IssueFolder::Closed] {
        let folder_path = issues_root.join(issue_folder.directory_name());
        assert!(
            folder_path.is_dir(),
            "missing directory {}",
            folder_path.display()
        );
        let mut issue_files = Vec::new();
        collect_markdown_files(&folder_path, &mut issue_files);
        issue_files.retain(|issue_path| !issue_path.ends_with(FOLDER_INDEX_FILE_NAME));
        for issue_path in issue_files {
            checked_issue_count += 1;
            let file_contents = fs::read_to_string(&issue_path).unwrap();
            if let Some(problem) = check_issue_against_folder(issue_folder, &file_contents) {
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
fn issue_folder_rules() {
    let closed_done = "Reason: done - delivered";
    assert_eq!(
        check_issue_against_folder(IssueFolder::Closed, closed_done),
        None
    );
    assert_eq!(
        check_issue_against_folder(IssueFolder::Closed, "Reason: deferred - later"),
        None
    );
    assert_eq!(
        check_issue_against_folder(IssueFolder::Closed, "Reason: not-doing - dropped"),
        None
    );
    assert!(check_issue_against_folder(IssueFolder::Closed, "Reason: finished").is_some());
    assert!(check_issue_against_folder(IssueFolder::Closed, "").is_some());
    assert!(check_issue_against_folder(IssueFolder::Open, closed_done).is_some());
    assert!(check_issue_against_folder(IssueFolder::Open, "Status: open").is_some());
    assert_eq!(
        check_issue_against_folder(IssueFolder::Open, "## Problem"),
        None
    );
}

#[test]
fn iso_date_check_accepts_and_rejects_correctly() {
    assert!(is_iso_date("2026-12-17"));
    assert!(!is_iso_date("2026-13-01"));
    assert!(!is_iso_date("17-12-2026"));
    assert!(!is_iso_date("2026-1-01"));
}

#[test]
fn utc_timestamp_check_accepts_and_rejects_correctly() {
    assert!(is_utc_timestamp("2026-12-17T13:25:00Z"));
    assert!(!is_utc_timestamp("2026-12-17"));
    assert!(!is_utc_timestamp("2026-12-17T13:25:00"));
    assert!(!is_utc_timestamp("2026-12-17T13:25:00+01:00"));
    assert!(!is_utc_timestamp("2026-12-17T24:00:00Z"));
    assert!(!is_utc_timestamp("2026-12-17T13:25Z"));
}

/// An issue identifier such as `DE_S01_I01`: owning role, story, issue.
#[derive(Debug, Clone, PartialEq, Eq)]
struct IssueId {
    role_code: String,
    story_code: String,
    issue_code: String,
}

impl IssueId {
    fn full_id(&self) -> String {
        format!(
            "{}{ISSUE_ID_SEPARATOR}{}{ISSUE_ID_SEPARATOR}{}",
            self.role_code, self.story_code, self.issue_code
        )
    }
}

/// True for codes like `S01` or `I07`: one prefix letter and two digits.
fn is_sequence_code(candidate_code: &str, expected_prefix: char) -> bool {
    let mut characters = candidate_code.chars();
    characters.next() == Some(expected_prefix)
        && candidate_code.len() == 1 + SEQUENCE_NUMBER_DIGITS
        && characters.all(|character| character.is_ascii_digit())
}

/// Parses a file stem like `DE_S01_I01-short-title` into its issue ID.
fn parse_issue_file_stem(file_stem: &str) -> Option<IssueId> {
    let (id_part, slug_part) = file_stem.split_once(ISSUE_SLUG_SEPARATOR)?;
    let slug_is_valid = !slug_part.is_empty()
        && slug_part.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == ISSUE_SLUG_SEPARATOR
        });
    let id_parts: Vec<&str> = id_part.split(ISSUE_ID_SEPARATOR).collect();
    let [role_code, story_code, issue_code] = id_parts.as_slice() else {
        return None;
    };
    let role_is_valid = !role_code.is_empty()
        && role_code
            .chars()
            .all(|character| character.is_ascii_uppercase());
    let codes_are_valid = role_is_valid
        && is_sequence_code(story_code, STORY_PREFIX)
        && is_sequence_code(issue_code, ISSUE_NUMBER_PREFIX);
    (slug_is_valid && codes_are_valid).then(|| IssueId {
        role_code: role_code.to_string(),
        story_code: story_code.to_string(),
        issue_code: issue_code.to_string(),
    })
}

/// Role codes from the first column of the table in `docs/roles.md`.
fn read_known_role_codes() -> Vec<String> {
    let roles_document = fs::read_to_string(repository_root().join(ROLES_DOCUMENT_PATH))
        .expect("docs/roles.md must exist");
    roles_document
        .lines()
        .filter_map(|line| line.trim().strip_prefix('|'))
        .filter_map(|table_row| table_row.split('|').next())
        .map(|first_cell| first_cell.trim().trim_matches('`').to_string())
        .filter(|cell| {
            !cell.is_empty() && cell.chars().all(|character| character.is_ascii_uppercase())
        })
        .collect()
}

/// One story file from `stories/`.
struct StoryFile {
    /// Story code such as `S01`, taken from the file name.
    story_code: String,
    file_name: String,
    file_contents: String,
}

fn read_story_files() -> Vec<StoryFile> {
    let mut story_paths = Vec::new();
    collect_markdown_files(&repository_root().join(STORIES_DIRECTORY), &mut story_paths);
    story_paths
        .into_iter()
        .filter(|story_path| !story_path.ends_with(FOLDER_INDEX_FILE_NAME))
        .map(|story_path| {
            let file_name = story_path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string();
            let story_code = file_name
                .split(ISSUE_SLUG_SEPARATOR)
                .next()
                .unwrap_or_default()
                .to_string();
            StoryFile {
                story_code,
                file_contents: fs::read_to_string(&story_path).unwrap(),
                file_name,
            }
        })
        .collect()
}

fn collect_issue_files() -> Vec<PathBuf> {
    let issues_root = repository_root().join(ISSUES_DIRECTORY);
    let mut issue_files = Vec::new();
    for folder_name in [OPEN_ISSUES_DIRECTORY, CLOSED_ISSUES_DIRECTORY] {
        collect_markdown_files(&issues_root.join(folder_name), &mut issue_files);
    }
    issue_files.retain(|issue_path| !issue_path.ends_with(FOLDER_INDEX_FILE_NAME));
    issue_files
}

#[test]
fn issues_follow_role_story_issue_scheme() {
    let known_role_codes = read_known_role_codes();
    assert!(
        !known_role_codes.is_empty(),
        "no roles found in docs/roles.md"
    );
    let story_files = read_story_files();
    let mut seen_story_issue_pairs = Vec::new();
    let mut violations = Vec::new();
    let issue_files = collect_issue_files();
    assert!(!issue_files.is_empty(), "no issue files found");
    for issue_path in issue_files {
        let file_stem = issue_path
            .file_stem()
            .unwrap()
            .to_string_lossy()
            .to_string();
        let mut report =
            |problem: String| violations.push(format!("{}: {problem}", issue_path.display()));
        let Some(issue_id) = parse_issue_file_stem(&file_stem) else {
            report("file name must be ROLE_SNN_INN-short-title.md".to_string());
            continue;
        };
        let full_id = issue_id.full_id();
        if !known_role_codes.contains(&issue_id.role_code) {
            report(format!(
                "role {} is not listed in {ROLES_DOCUMENT_PATH}",
                issue_id.role_code
            ));
        }
        let file_contents = fs::read_to_string(&issue_path).unwrap();
        let expected_title_start = format!("{TITLE_PREFIX}{full_id}: ");
        if !file_contents.starts_with(&expected_title_start) {
            report(format!("title must start with `{expected_title_start}`"));
        }
        match story_files
            .iter()
            .find(|story_file| story_file.story_code == issue_id.story_code)
        {
            None => report(format!(
                "no story file {STORIES_DIRECTORY}/{}-*.md",
                issue_id.story_code
            )),
            Some(story_file) if !story_file.file_contents.contains(&full_id) => report(format!(
                "story {} does not list {full_id}",
                issue_id.story_code
            )),
            Some(_) => {}
        }
        let story_issue_pair = (issue_id.story_code.clone(), issue_id.issue_code.clone());
        if seen_story_issue_pairs.contains(&story_issue_pair) {
            report(format!(
                "{}_{} is used by more than one issue",
                story_issue_pair.0, story_issue_pair.1
            ));
        }
        seen_story_issue_pairs.push(story_issue_pair);
    }
    assert!(
        violations.is_empty(),
        "issue ID rule broken:\n{}",
        violations.join("\n")
    );
}

#[test]
fn every_story_is_on_the_roadmap() {
    let roadmap_document =
        fs::read_to_string(repository_root().join(ROADMAP_DOCUMENT_PATH)).unwrap();
    let story_files = read_story_files();
    assert!(
        !story_files.is_empty(),
        "no story files found in {STORIES_DIRECTORY}/"
    );
    let missing_story_files: Vec<&String> = story_files
        .iter()
        .filter(|story_file| !roadmap_document.contains(story_file.file_name.as_str()))
        .map(|story_file| &story_file.file_name)
        .collect();
    assert!(
        missing_story_files.is_empty(),
        "stories missing from roadmap: {missing_story_files:?}"
    );
}

#[test]
fn branch_has_at_most_one_plan() {
    let retired_plans_directory = repository_root().join(RETIRED_PLANS_DIRECTORY_PATH);
    assert!(
        !retired_plans_directory.exists(),
        "use the single docs/plan.md; remove {RETIRED_PLANS_DIRECTORY_PATH}/"
    );
}

#[test]
fn issue_file_stem_parsing() {
    let parsed_issue_id = parse_issue_file_stem("DE_S01_I01-load-data").unwrap();
    assert_eq!(parsed_issue_id.full_id(), "DE_S01_I01");
    assert!(parse_issue_file_stem("0001-engine-foundation").is_none());
    assert!(parse_issue_file_stem("de_S01_I01-lowercase-role").is_none());
    assert!(parse_issue_file_stem("DE_S1_I01-short-story").is_none());
    assert!(parse_issue_file_stem("DE_S01_I01").is_none());
    assert!(parse_issue_file_stem("DE_S01_I01-Upper-Slug").is_none());
}
