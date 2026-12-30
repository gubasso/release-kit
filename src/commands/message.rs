//! `rk message`: the content guards over a commit message, a title, or a
//! request body.
//!
//! Two classes of finding are declared in `blocks/message-guards`:
//! attribution an agent left in the text, and a reference to a path the
//! target repository ignores — an internal artifact that would leak into
//! the permanent record. The release bot's request is exempt from the
//! attribution class alone, recognized by exactly the title shape the
//! landed title check admits for the bot; the ignored-path class always
//! runs. The guard file owns the patterns; the matchers here implement
//! them by hand — the binary carries no regex engine — and a unit test
//! pins the file to the set the matchers cover, so a pattern edit and its
//! matcher move together.
//!
//! A third class is a shape rather than a forbidden pattern, so it lives
//! here and not in the guard file: a subject whose scope falls outside
//! [`landing::SCOPE_SHAPE`]. The landed `conventional-pre-commit` hook
//! requires a scope but takes no pattern for it, so without this class a
//! scope the forge's title check rejects passes at the desk.
//!
//! A fourth class is the scope's absence, judged only where the target's
//! record names a release, because the changelog reads the scope. Under
//! `release.mode = "none"` a scope is preferred and not required, so a
//! Conventional Commit header with none passes.
//!
//! A fifth class, also judged only where the record names a release, is
//! a security advisory under a type that releases nothing: a message that
//! names a `RUSTSEC-`, `GHSA-`, or `CVE-` identifier must carry a
//! releasing type, `feat`, `fix`, or `perf`, or mark a breaking change,
//! because a security update always releases. The classifier is
//! [`crate::integrate::release_intent`], the one the release engine reads.
//! A `fixup!`, `squash!`, or `amend!` commit takes no such judgment,
//! because it folds into the commit that carries the type.

use std::io::Read as _;
use std::io::Write as _;

use camino::Utf8Path;
use serde::Serialize;

use crate::cli::message::{MessageArgs, MessageKind};
use crate::diagnostic::{Diagnostic, Reason};
use crate::error::RkError;
use crate::landing;
use crate::output::Output;

/// The guard patterns, verbatim: `blocks/message-guards`.
static GUARDS: &str = include_str!("../../blocks/message-guards");

/// One finding.
#[derive(Debug, Serialize)]
pub(crate) struct Finding {
    /// `attribution`, `internal-path`, `scope-shape`, `scope-missing`, or
    /// `advisory-type`.
    pub(crate) class: &'static str,
    /// The 1-based line the finding sits on.
    pub(crate) line: usize,
    /// What matched.
    pub(crate) detail: String,
}

/// The machine form of a report.
#[derive(Debug, Serialize)]
struct Report {
    /// The shape version of this document.
    schema: &'static str,
    /// What the text was judged as.
    kind: &'static str,
    /// Whether the bot exemption applied to the attribution class.
    exempt: bool,
    /// Every finding, in line order.
    findings: Vec<Finding>,
}

/// Judge the text and report; exit 1 under `--check` when a finding stands.
///
/// # Errors
///
/// Returns [`RkError::CheckFailed`] under `--check` when any finding
/// stands, [`RkError::Io`] when the input cannot be read, and an error
/// when the report cannot serialize.
pub fn run(args: &MessageArgs) -> Result<(), RkError> {
    crate::requirements::require("rk message", &[crate::requirements::Tool::Git])?;
    let text = read_input(args.file.as_deref().map(camino::Utf8Path::as_str))?;
    let out = Output::new(args.json);

    let title = match args.kind {
        MessageKind::Commit | MessageKind::Title => text.lines().next().unwrap_or(""),
        MessageKind::Body => args.title.as_deref().unwrap_or(""),
    };
    let exempt = bot_title(title);
    let judgment = Judgment {
        exempt,
        scope_required: scope_required(&args.target),
    };

    let (findings, no_repo) = judge(&text, args.kind, &args.target, title, judgment);
    if no_repo && !args.json {
        out.warn(format!(
            "{} is not a git repository; only the fixed .draft/ pattern was tested",
            args.target
        ));
    }

    if exempt {
        out.result_line("exempt: the release bot's request, by its title");
    }
    for finding in &findings {
        out.result_line(format!(
            "{}:{} {}",
            finding.class, finding.line, finding.detail
        ));
    }
    if findings.is_empty() {
        out.result_line(format!("clean {}", args.kind.as_str()));
    }
    let count = findings.len();
    out.emit(&Report {
        schema: "rk.message/4",
        kind: args.kind.as_str(),
        exempt,
        findings,
    })?;

    if args.check && count > 0 {
        return Err(RkError::check_failed(
            Diagnostic::new(
                Reason::StateDrift,
                format!(
                    "the {} carries {count} finding{}",
                    args.kind.as_str(),
                    if count == 1 { "" } else { "s" }
                ),
            )
            .expected("no agent attribution, no reference to a git-ignored path, and a scope the title check admits")
            .action("reword the text; the findings above name each line"),
        ));
    }
    Ok(())
}

/// What decides the judgment beside the text itself.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Judgment {
    /// Whether the release bot's exemption applies, by the title.
    pub(crate) exempt: bool,
    /// Whether the subject must name a scope: wherever the target's record
    /// names a release.
    pub(crate) scope_required: bool,
}

/// Whether the target at `target` requires a scope on every subject: its
/// record, or its configuration where no record stands, names a release.
/// A target that states neither is judged as before, by the landed
/// `conventional-pre-commit` hook alone.
///
/// SATISFIES project-profile:a-release-less-landing-carries-no-release-text
fn scope_required(target: &Utf8Path) -> bool {
    let mode = crate::landing::manifest::load(target)
        .ok()
        .flatten()
        .map(|record| record.profile.release.mode)
        .or_else(|| {
            crate::config::load(target.as_std_path())
                .ok()
                .flatten()
                .and_then(|config| config.profile.release.mode)
        });
    mode.is_some_and(|mode| mode != crate::profile::ReleaseMode::None)
}

/// Every finding one text carries, in line order, beside whether the
/// ignore judgment had no repository to ask.
///
/// The one owner of what `rk message --check` judges, so a second caller
/// cannot judge a weaker set. `rk integrate` calls it before writing a
/// trunk commit with `git commit-tree`, which fires no `commit-msg` hook
/// and would otherwise publish a message the landed hook refuses.
pub(crate) fn judge(
    text: &str,
    kind: MessageKind,
    target: &Utf8Path,
    title: &str,
    judgment: Judgment,
) -> (Vec<Finding>, bool) {
    let exempt = judgment.exempt;
    let mut findings = Vec::new();
    let mut no_repo = false;
    for (index, line) in text.lines().enumerate() {
        if !exempt {
            findings.extend(attribution_hits(line).into_iter().map(|detail| Finding {
                class: "attribution",
                line: index + 1,
                detail,
            }));
        }
    }
    // The subject is line 1 of a commit message and of a title; a body's
    // title is context passed beside it, and its findings would carry no
    // line the reader can open.
    if matches!(kind, MessageKind::Commit | MessageKind::Title)
        && !exempt
        && let Some(scope) = misshapen_scope(title)
    {
        findings.push(Finding {
            class: "scope-shape",
            line: 1,
            detail: format!(
                "the scope '{scope}' is outside {}: lowercase letters, digits, and _ . / -",
                landing::SCOPE_SHAPE
            ),
        });
    }
    if matches!(kind, MessageKind::Commit | MessageKind::Title)
        && !exempt
        && judgment.scope_required
        && let Some(kind) = unscoped_type(title)
    {
        findings.push(Finding {
            class: "scope-missing",
            line: 1,
            detail: format!(
                "the subject names no scope after '{kind}', and this target names a release, so every subject reads <type>(<scope>): <description>"
            ),
        });
    }
    // SATISFIES release-engine:an-advisory-takes-a-releasing-type
    // A marked commit folds into the commit that carries the type.
    let marked = matches!(kind, MessageKind::Commit) && is_fold_marker(title);
    if !exempt
        && !marked
        && judgment.scope_required
        && let Some((line, id)) = advisory(text, kind, title)
    {
        // A body is judged under its title, which carries its type.
        let message = match kind {
            MessageKind::Body => [title, text].join("\n"),
            MessageKind::Commit | MessageKind::Title => text.to_owned(),
        };
        if !title.is_empty() && crate::integrate::release_intent(&message).is_none() {
            findings.push(Finding {
                class: "advisory-type",
                line,
                detail: format!(
                    "the message names the security advisory {id}, so its type must release: feat, fix, or perf, or a breaking change; a security update is fix(deps)"
                ),
            });
        }
    }
    let mut seen: std::collections::BTreeSet<(usize, String)> = std::collections::BTreeSet::new();
    match ignored_paths(target, text) {
        IgnoreJudgment::Repo(hits) => {
            for (line, token) in hits {
                findings.push(Finding {
                    class: "internal-path",
                    line,
                    detail: format!("{token} is git-ignored in {target}"),
                });
                seen.insert((line, token));
            }
        }
        IgnoreJudgment::NoRepo => no_repo = true,
    }
    // A fixed-pattern fragment already inside a reported token on the
    // same line — `nested/.draft/plan.md` carrying `.draft/plan.md` — is
    // the same reference, not a second finding.
    findings.extend(
        fixed_draft_hits(text)
            .into_iter()
            .filter(|(line, fragment)| {
                !seen
                    .iter()
                    .any(|(seen_line, token)| seen_line == line && token.contains(fragment))
            })
            .map(|(line, fragment)| Finding {
                class: "internal-path",
                line,
                detail: format!("{fragment} references the internal .draft/ tree"),
            }),
    );
    findings.sort_by_key(|finding| finding.line);
    (findings, no_repo)
}

/// Whether a commit subject marks a correction that
/// `git rebase --autosquash` folds into the commit it corrects.
pub(crate) fn is_fold_marker(subject: &str) -> bool {
    ["fixup! ", "squash! ", "amend! "]
        .iter()
        .any(|marker| subject.starts_with(marker))
}

/// Whether the release bot's exemption applies to one title.
pub(crate) fn exempt_title(title: &str) -> bool {
    bot_title(title)
}

/// The text: stdin for `-` or no file, the file otherwise.
fn read_input(file: Option<&str>) -> Result<String, RkError> {
    match file {
        None | Some("-") => {
            let mut text = String::new();
            std::io::stdin().read_to_string(&mut text)?;
            Ok(text)
        }
        Some(path) => Ok(std::fs::read_to_string(path)?),
    }
}

/// Whether the title is the release bot's, by exactly the shape the
/// landed title check admits for it:
/// `^chore(\((release|master|main)\))?: (release|v).+$`.
fn bot_title(title: &str) -> bool {
    let Some(rest) = title.strip_prefix("chore") else {
        return false;
    };
    let rest = if rest.starts_with('(') {
        let Some(rest) = ["(release)", "(master)", "(main)"]
            .iter()
            .find_map(|scope| rest.strip_prefix(scope))
        else {
            return false;
        };
        rest
    } else {
        rest
    };
    let Some(rest) = rest.strip_prefix(": ") else {
        return false;
    };
    ["release", "v"].iter().any(|stem| {
        rest.strip_suffix('\n')
            .unwrap_or(rest)
            .strip_prefix(stem)
            .is_some_and(|tail| !tail.is_empty())
    })
}

/// The subject's scope where it falls outside [`landing::SCOPE_SHAPE`],
/// or `None`.
///
/// The scope is what sits between the parentheses of a `type(scope):`
/// subject, with the breaking `!` outside them. A subject carrying no
/// scope at all returns `None`: requiring one is the landed
/// `conventional-pre-commit` hook's job, and this class judges the shape
/// of a scope that is there.
fn misshapen_scope(title: &str) -> Option<String> {
    let (kind, rest) = title.split_once('(')?;
    if kind.is_empty() || !kind.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let (scope, rest) = rest.split_once(')')?;
    if !(rest.starts_with(':') || rest.starts_with("!:")) {
        return None;
    }
    (!landing::scope_is_shaped(scope)).then(|| scope.to_owned())
}

/// The type of a Conventional Commit subject that names no scope, or
/// `None`: `fix: drop it` and `feat!: break it` answer, while a scoped
/// subject and a subject that is no Conventional Commit at all do not,
/// because the landed `conventional-pre-commit` hook owns that shape.
fn unscoped_type(title: &str) -> Option<&str> {
    let (head, _) = title.split_once(':')?;
    let kind = head.strip_suffix('!').unwrap_or(head);
    (!kind.is_empty() && kind.chars().all(|c| c.is_ascii_alphabetic())).then_some(kind)
}

/// The first security advisory identifier the text names, as its 1-based
/// line and the identifier: `RUSTSEC-<year>-<four digits>`,
/// `CVE-<year>-<four or more digits>`, or `GHSA-` and three groups of four
/// lowercase letters or digits, each after no ASCII letter or digit. A
/// body's title is judged too, as line 0.
fn advisory(text: &str, kind: MessageKind, title: &str) -> Option<(usize, String)> {
    let titled = matches!(kind, MessageKind::Body)
        .then(|| advisory_in(title).map(|id| (0, id)))
        .flatten();
    titled.or_else(|| {
        text.lines()
            .enumerate()
            .find_map(|(index, line)| advisory_in(line).map(|id| (index + 1, id)))
    })
}

/// The first advisory identifier on one line, as the title checks match
/// it: `(^|[^A-Za-z0-9])(RUSTSEC-[0-9]{4}-[0-9]{4}|CVE-[0-9]{4}-[0-9]{4,}|GHSA(-[0-9a-z]{4}){3})`,
/// implemented by hand.
fn advisory_in(line: &str) -> Option<String> {
    line.char_indices()
        .filter(|(at, _)| {
            !line[..*at]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric())
        })
        .find_map(|(at, _)| {
            let rest = &line[at..];
            numbered(rest, "RUSTSEC-")
                .or_else(|| numbered(rest, "CVE-"))
                .or_else(|| ghsa(rest))
        })
}

/// `<prefix><four digits>-<four or more digits>` at the start of `rest`.
fn numbered(rest: &str, prefix: &str) -> Option<String> {
    let tail = rest.strip_prefix(prefix)?;
    let year = tail.get(..4)?;
    let serial: String = tail
        .get(4..)?
        .strip_prefix('-')?
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    (year.bytes().all(|byte| byte.is_ascii_digit()) && serial.len() >= 4)
        .then(|| format!("{prefix}{year}-{serial}"))
}

/// `GHSA-` and three groups of four lowercase letters or digits at the
/// start of `rest`.
fn ghsa(rest: &str) -> Option<String> {
    let id = rest.strip_prefix("GHSA-")?.get(..14)?;
    let groups: Vec<&str> = id.split('-').collect();
    (groups.len() == 3
        && groups.iter().all(|group| {
            group.len() == 4
                && group
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || byte.is_ascii_lowercase())
        }))
    .then(|| format!("GHSA-{id}"))
}

/// Every attribution match on one line, as the matched fragment.
///
/// Each matcher implements one pattern of the guard file's attribution
/// class by hand, exactly — each bracketed case class expands to its
/// literal variants, never to a broader case-insensitive search — and
/// [`guard_patterns`] with its test holds the two in step.
fn attribution_hits(line: &str) -> Vec<String> {
    let mut hits = Vec::new();
    // [Gg]enerated with \[?Claude
    if [
        "Generated with Claude",
        "generated with Claude",
        "Generated with [Claude",
        "generated with [Claude",
    ]
    .iter()
    .any(|variant| line.contains(variant))
    {
        hits.push("generated-with-claude attribution".to_owned());
    }
    // 🤖 Generated with
    if line.contains("🤖 Generated with") {
        hits.push("robot generated-with attribution".to_owned());
    }
    // [Cc]o-[Aa]uthored-[Bb]y:.*([Cc]laude|[Cc]opilot|Codex|ChatGPT)
    let trailer = [
        "Co-Authored-By:",
        "Co-Authored-by:",
        "Co-authored-By:",
        "Co-authored-by:",
        "co-Authored-By:",
        "co-Authored-by:",
        "co-authored-By:",
        "co-authored-by:",
    ]
    .iter()
    .filter_map(|variant| line.find(variant))
    .min();
    if let Some(at) = trailer {
        let tail = &line[at..];
        if ["Claude", "claude", "Copilot", "copilot", "Codex", "ChatGPT"]
            .iter()
            .any(|agent| tail.contains(agent))
        {
            hits.push("agent co-authored-by trailer".to_owned());
        }
    }
    // noreply@anthropic\.com
    if line.contains("noreply@anthropic.com") {
        hits.push("anthropic noreply address".to_owned());
    }
    hits
}

/// What the ignored-path check could determine.
enum IgnoreJudgment {
    /// The target is a repository; these `(line, token)` pairs are ignored.
    Repo(Vec<(usize, String)>),
    /// No repository at the target; only the fixed pattern judged.
    NoRepo,
}

/// The path-shaped tokens of the text the target's ignore rules reject,
/// degraded to no repository judgment where the target is none. The
/// fixed `.draft/` pattern is not here: it runs unconditionally in
/// [`fixed_draft_hits`], so a decorated reference no clean token carries
/// still answers, repository or not.
fn ignored_paths(target: &Utf8Path, text: &str) -> IgnoreJudgment {
    let candidates: Vec<(usize, String)> = text
        .lines()
        .enumerate()
        .flat_map(|(index, line)| {
            line.split_whitespace()
                .filter_map(path_token)
                .map(move |token| (index + 1, token))
        })
        .collect();
    if candidates.is_empty() {
        return IgnoreJudgment::Repo(Vec::new());
    }
    check_ignore(target, &candidates).map_or(IgnoreJudgment::NoRepo, IgnoreJudgment::Repo)
}

/// Every `(line, fragment)` the fixed internal-path pattern matches:
/// `(^|[^A-Za-z0-9])\.draft/`, implemented exactly — a `.draft/` whose
/// preceding character, where one exists, is not ASCII-alphanumeric —
/// with the fragment read forward to the surrounding whitespace and
/// trimmed of trailing wrappers, so a decorated reference like
/// `path=.draft/plan.md` or a markdown link still answers.
fn fixed_draft_hits(text: &str) -> Vec<(usize, String)> {
    let mut hits = Vec::new();
    for (index, line) in text.lines().enumerate() {
        for (at, _) in line.match_indices(".draft/") {
            let boundary = line[..at]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_ascii_alphanumeric());
            if !boundary {
                continue;
            }
            let tail = &line[at..];
            let end = tail.find(char::is_whitespace).unwrap_or(tail.len());
            let fragment = tail[..end].trim_end_matches(|c: char| "()[]<>`'\".,;:".contains(c));
            hits.push((index + 1, fragment.to_owned()));
        }
    }
    hits
}

/// A whitespace token reduced to its path candidate: wrapping brackets
/// and quotes trimmed from both edges, sentence punctuation only from the
/// end — a leading dot is part of a hidden path — URLs, flags, and
/// variables skipped, and only a token of two or more segments kept,
/// because a bare word is prose, not a reference. A path outside the
/// repository is skipped too: an absolute one, a `$HOME/` one, and a
/// `~/` or `~user/` one. Git reads every candidate as relative to the
/// target, so `~` would be a folder name there, and an ignore rule such
/// as `*~` would match a home path.
fn path_token(token: &str) -> Option<String> {
    let token = token
        .trim_start_matches(|c: char| "()[]<>`'\"".contains(c))
        .trim_end_matches(|c: char| "()[]<>`'\".,;:".contains(c));
    if token.contains("://")
        || token.starts_with('-')
        || token.starts_with('~')
        || token.contains('$')
    {
        return None;
    }
    let (head, tail) = token.split_once('/')?;
    if head.is_empty() || tail.is_empty() {
        return None;
    }
    Some(token.to_owned())
}

/// The candidates the target's git ignores, or `None` where the target is
/// not a repository the check could consult.
///
/// `-z` on both sides: input and output are NUL-delimited, so a non-ASCII
/// path comes back verbatim rather than `core.quotePath`-escaped and the
/// byte comparison holds. The writer is its own thread, because git may
/// fill its stdout pipe while this process is still writing stdin — the
/// buffering deadlock its documentation assigns the caller.
fn check_ignore(target: &Utf8Path, candidates: &[(usize, String)]) -> Option<Vec<(usize, String)>> {
    let mut command = std::process::Command::new(crate::probes::git_bin());
    let mut child = command
        .arg("-C")
        .arg(target.as_std_path())
        .args(["check-ignore", "--stdin", "-z"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let writer = child.stdin.take().map(|mut stdin| {
        let payload: Vec<u8> = candidates
            .iter()
            .flat_map(|(_, token)| token.as_bytes().iter().copied().chain([0]))
            .collect();
        std::thread::spawn(move || {
            let _ = stdin.write_all(&payload);
        })
    });
    let output = child.wait_with_output().ok()?;
    if let Some(writer) = writer {
        let _ = writer.join();
    }
    // 0: some input is ignored; 1: none is. Anything else — 128 for a
    // missing repository above all — is a target the check cannot judge.
    if !matches!(output.status.code(), Some(0 | 1)) {
        return None;
    }
    let ignored: std::collections::BTreeSet<&[u8]> = output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .collect();
    Some(
        candidates
            .iter()
            .filter(|(_, token)| ignored.contains(token.as_bytes()))
            .cloned()
            .collect(),
    )
}

/// The guard file's `(class, pattern)` lines, in order.
#[must_use]
pub fn guard_patterns() -> Vec<(&'static str, &'static str)> {
    let mut class = "";
    let mut patterns = Vec::new();
    for line in GUARDS.lines() {
        if let Some(named) = line.strip_prefix("# class: ") {
            class = named;
        } else if !line.starts_with('#') && !line.is_empty() {
            patterns.push((class, line));
        }
    }
    patterns
}

#[cfg(test)]
mod tests {
    use super::{
        Finding, Judgment, Report, attribution_hits, bot_title, fixed_draft_hits, guard_patterns,
        judge, path_token, unscoped_type,
    };

    /// The complete `rk.message/4` shape, held by snapshot: the class
    /// vocabulary is part of the contract, so the third class moved the
    /// version rather than arriving unannounced, and the fourth,
    /// `scope-missing`, moved it again.
    #[test]
    fn the_message_schema_snapshot_holds() {
        let report = Report {
            schema: "rk.message/4",
            kind: "commit",
            exempt: false,
            findings: vec![
                Finding {
                    class: "scope-shape",
                    line: 1,
                    detail: "the scope 'Specs Ugly' is outside [a-z0-9._/-]+: lowercase letters, digits, and _ . / -".into(),
                },
                Finding {
                    class: "internal-path",
                    line: 3,
                    detail: ".draft/plan.md is git-ignored in .".into(),
                },
            ],
        };
        assert_eq!(
            serde_json::to_string(&report).expect("a report serializes"),
            r#"{"schema":"rk.message/4","kind":"commit","exempt":false,"findings":[{"class":"scope-shape","line":1,"detail":"the scope 'Specs Ugly' is outside [a-z0-9._/-]+: lowercase letters, digits, and _ . / -"},{"class":"internal-path","line":3,"detail":".draft/plan.md is git-ignored in ."}]}"#
        );
    }

    /// The guard file and the hand matchers move together: this is the
    /// exact pattern set the matchers above implement, so an edit to
    /// `blocks/message-guards` fails here until the matcher follows.
    #[test]
    fn the_guard_file_holds_the_patterns_the_matchers_implement() {
        assert_eq!(
            guard_patterns(),
            [
                ("attribution", r"[Gg]enerated with \[?Claude"),
                ("attribution", "🤖 Generated with"),
                (
                    "attribution",
                    r"[Cc]o-[Aa]uthored-[Bb]y:.*([Cc]laude|[Cc]opilot|Codex|ChatGPT)"
                ),
                ("attribution", r"noreply@anthropic\.com"),
                ("internal-path", r"(^|[^A-Za-z0-9])\.draft/"),
            ]
        );
    }

    #[test]
    fn the_attribution_matchers_cover_the_patterns() {
        for line in [
            "Generated with Claude Code",
            "generated with [Claude Code](https://claude.com/claude-code)",
            "🤖 Generated with tooling",
            "Co-Authored-By: Claude <x@y>",
            "co-authored-by: github-copilot",
            "Co-authored-by: Codex",
            "Co-Authored-By: ChatGPT",
            "Signed noreply@anthropic.com",
        ] {
            assert!(!attribution_hits(line).is_empty(), "{line} must match");
        }
        for line in [
            "Generated with release-plz",
            "Co-authored-by: A Person <person@example.com>",
            "the claude skill route",
            "Co-authored-by: Autopilot Team",
            "Xenerated with Claude",
            "CO-AUTHORED-BY: Claude",
        ] {
            assert!(attribution_hits(line).is_empty(), "{line} must not match");
        }
    }

    /// Case transformation never feeds an offset back into the original:
    /// multibyte text before a trailer must match without panicking.
    #[test]
    fn a_multibyte_prefix_neither_panics_nor_hides_the_trailer() {
        // Enough expanding characters that a lowercased offset would
        // fall past the original string's end, not merely drift.
        let line = format!("{} Co-Authored-By: Claude", "İ".repeat(40));
        assert!(!attribution_hits(&line).is_empty());
        assert!(attribution_hits(&format!("{} nothing here", "İ".repeat(40))).is_empty());
    }

    /// The fixed pattern is `(^|[^A-Za-z0-9])\.draft/`, exactly: a
    /// decorated reference answers, an alphanumeric-adjacent one does not.
    #[test]
    fn the_fixed_pattern_matches_decorated_references_only_at_a_boundary() {
        assert_eq!(
            fixed_draft_hits(
                "path=.draft/plan.md
"
            ),
            vec![(1, ".draft/plan.md".to_owned())]
        );
        assert_eq!(
            fixed_draft_hits(
                "a [plan](.draft/plan.md) link
"
            ),
            vec![(1, ".draft/plan.md".to_owned())]
        );
        assert_eq!(
            fixed_draft_hits(
                ".draft/x
"
            ),
            vec![(1, ".draft/x".to_owned())]
        );
        assert!(
            fixed_draft_hits(
                "archived.draft/x
"
            )
            .is_empty()
        );
        assert!(
            fixed_draft_hits(
                "no reference here
"
            )
            .is_empty()
        );
    }

    /// Exactly the landed title check's bot alternative:
    /// `^chore(\((release|master|main)\))?: (release|v).+$`.
    #[test]
    fn the_bot_exemption_is_the_title_checks_bot_alternative() {
        for title in [
            "chore: release v0.2.6",
            "chore(release): v0.3.0",
            "chore(master): release 1.0.0",
            "chore(main): v2",
        ] {
            assert!(bot_title(title), "{title} is the bot's");
        }
        for title in [
            "chore: bump deps",
            "chore(deps): release v1",
            "feat(cli): release v1",
            "chore(release): ",
            "chore(release): v",
            "chore:release v1",
        ] {
            assert!(!bot_title(title), "{title} is not the bot's");
        }
    }

    #[test]
    fn a_path_token_is_two_segments_without_url_flag_or_variable() {
        assert_eq!(
            path_token("(.draft/plan.md)"),
            Some(".draft/plan.md".into())
        );
        assert_eq!(path_token("`src/main.rs`,"), Some("src/main.rs".into()));
        assert_eq!(path_token("https://a.b/c"), None);
        assert_eq!(path_token("--flag/value"), None);
        assert_eq!(path_token("$HOME/x"), None);
        assert_eq!(path_token("~/.config/x/<repo>.env"), None);
        assert_eq!(path_token("`~user/notes/a.md`"), None);
        assert_eq!(path_token("/etc/x/a.conf"), None);
        assert_eq!(path_token("and/or"), Some("and/or".into()));
        assert_eq!(path_token("word"), None);
        assert_eq!(path_token("trailing/"), None);
    }

    /// A header with no scope passes where the record names no release and
    /// refuses where it names one, naming the missing scope. The bot's
    /// request, which names none, stays exempt, and a subject that is no
    /// Conventional Commit is the landed hook's to judge.
    ///
    /// SATISFIES project-profile:a-release-less-landing-carries-no-release-text
    #[test]
    fn workflow_only_a_header_with_no_scope_passes_only_without_a_release() {
        let dir = tempfile::tempdir().expect("a scratch dir exists");
        let target = camino::Utf8Path::from_path(dir.path()).expect("utf-8");
        let judged = |text: &str, scope_required: bool| {
            let title = text.lines().next().unwrap_or("");
            judge(
                text,
                crate::cli::message::MessageKind::Commit,
                target,
                title,
                Judgment {
                    exempt: bot_title(title),
                    scope_required,
                },
            )
            .0
        };
        assert!(judged("fix: drop the stale path\n", false).is_empty());
        let refused = judged("fix: drop the stale path\n", true);
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert_eq!(refused[0].class, "scope-missing");
        assert!(refused[0].detail.contains("names no scope"), "{refused:?}");
        assert!(judged("fix(paths): drop the stale path\n", true).is_empty());
        assert!(judged("chore: release v1.2.0\n", true).is_empty());
        assert_eq!(unscoped_type("feat!: break it"), Some("feat"));
        assert_eq!(unscoped_type("feat(x): add it"), None);
        assert_eq!(unscoped_type("Merge branch 'x' into master"), None);
        assert_eq!(unscoped_type("fixup! feat(x): add it"), None);
        // A misshapen scope is still judged where none is required.
        assert_eq!(
            judged("fix(Bad Scope): mend\n", false)[0].class,
            "scope-shape"
        );
    }
}
