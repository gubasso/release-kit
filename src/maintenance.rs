//! The shared process-side discipline of local-resource cleanup.
//!
//! `rk branches prune` and `rk worktree prune` retire the same resource
//! pair — a branch, and the worktree that seats one — so the deletion
//! discipline, and the observation of the proof no record holds, have one
//! implementation here, and exactly two callers invoke
//! it: `crate::commands::branches` and `crate::commands::worktree`. The
//! module spawns git, which is why it sits beside the pure `branches` and
//! `worktree` modules rather than inside either: both declare themselves
//! parsing and classification only. The report-closing rule the two prune
//! verbs share lives here too, so the pair cannot fork.

use std::path::PathBuf;

use camino::Utf8Path;

use crate::branches::{Branch, Class};
use crate::detect::Forge;
use crate::error::RkError;
use crate::output::Output;

/// The outcome of deleting one branch at a verified tip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Deletion {
    /// The ref and its configuration section are gone.
    Deleted,
    /// The ref is gone and a `branch.<name>` configuration section
    /// survives; something is still owed, and the detail names the move.
    ConfigSurvived {
        /// What survived and the command that clears it.
        detail: String,
    },
    /// The compare-and-swap refused: the tip moved, or git did not run.
    Refused {
        /// Git's own reason, last line.
        detail: String,
    },
}

/// Delete one branch whose tip verification authorized, compare-and-swap.
///
/// `git update-ref -d` carries the verified tip, so a ref that moved
/// after verification is refused, never lost. A deleted ref then drops
/// its `branch.<name>` configuration section — what `git branch -d`
/// would have removed beside it — so a later branch under the reused
/// name inherits nothing stale.
#[must_use]
pub fn delete_branch(target: &Utf8Path, branch: &str, verified_tip: &str) -> Deletion {
    let ref_name = format!("refs/heads/{branch}");
    let deleted = match git(target, &["update-ref", "-d", &ref_name, verified_tip]) {
        Ok(output) => output,
        Err(detail) => return Deletion::Refused { detail },
    };
    if !deleted.status.success() {
        return Deletion::Refused {
            detail: last_line(&deleted.stderr),
        };
    }
    // A section that was never written makes the removal fail, which is
    // the common clean case; entries that survive the attempt are the
    // reportable residue.
    let section = format!("branch.{branch}");
    let survives = match git(target, &["config", "--remove-section", &section]) {
        Ok(removed) if removed.status.success() => false,
        Ok(_) => {
            // Enumerate rather than pattern-match: a branch name can carry
            // regex metacharacters, so the filter is an exact prefix test
            // over the fixed-pattern listing.
            let prefix = format!("branch.{branch}.");
            match git(target, &["config", "--get-regexp", "^branch\\."]) {
                Ok(leftover) => {
                    leftover.status.success()
                        && String::from_utf8_lossy(&leftover.stdout)
                            .lines()
                            .any(|line| line.starts_with(&prefix))
                }
                Err(_) => true,
            }
        }
        Err(_) => true,
    };
    if survives {
        return Deletion::ConfigSurvived {
            detail: format!(
                "the branch configuration survives: git config --remove-section branch.{branch}"
            ),
        };
    }
    Deletion::Deleted
}

/// The variables a running git hook exports; a child inheriting them
/// would resolve the hook's repository instead of the `-C` target, so
/// every git this crate spawns against a named target scrubs them.
pub(crate) const GIT_HOOK_VARS: [&str; 4] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
];

/// Run one git command against the target; a spawn failure is the detail.
fn git(target: &Utf8Path, args: &[&str]) -> Result<std::process::Output, String> {
    let mut command = std::process::Command::new(crate::probes::git_bin());
    for var in GIT_HOOK_VARS {
        command.env_remove(var);
    }
    command
        .arg("-C")
        .arg(target.as_std_path())
        .args(args)
        .output()
        .map_err(|source| format!("git did not run: {source}"))
}

/// The clone's local integration ledger, keeping only the entries the
/// trunk actually carries.
///
/// Both prune verbs read this, so the read has one owner beside the
/// deletion discipline they already share. A clone that never integrated
/// locally, a git that cannot answer, and a ledger this binary cannot
/// parse all read as empty here: an empty ledger authorizes no deletion,
/// which is the safe direction, and `rk integrate` is what refuses on an
/// unreadable ledger, where refusing costs nothing.
///
/// An entry whose commit the trunk does not reach is dropped. Evidence is
/// staged before its publication, so an integration whose publication
/// failed leaves an entry naming a commit no ref carries, and an entry
/// can also outlive a trunk someone reset. Reading reachability here is
/// what makes that residue inert: the proof is the trunk carrying the
/// work, never the ledger saying so.
#[must_use]
pub fn integration_ledger(target: &Utf8Path, trunk: &str) -> crate::integrate::Ledger {
    let Some(path) = ledger_path(target) else {
        return crate::integrate::Ledger::default();
    };
    let mut ledger: crate::integrate::Ledger = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| crate::integrate::Ledger::parse(&text).ok())
        .unwrap_or_default();
    ledger
        .entries
        .retain(|entry| trunk_reaches(target, trunk, &entry.trunk_commit));
    ledger
}

/// The third proof for one branch, observed: the trunk reaches its tip and
/// its reflog's creation entry names another commit.
///
/// The trunk and the release lines never carry it: they are guarded out
/// of every prune, and a trunk always reaches its own tip, so asking would
/// only put a protected branch in every report. Every read that cannot
/// answer — no reflog, a reflog git keeps outside the files backend, a
/// git that does not run — reads as no proof, which keeps the branch.
///
/// SATISFIES maintenance:one-merge-proof-authorizes-both-removals
#[must_use]
pub fn reachable_tip(
    target: &Utf8Path,
    trunk: &str,
    branch: &str,
    tip: &str,
) -> Option<crate::branches::Proof> {
    if branch == trunk || branch.starts_with(crate::branches::PROTECTED_PREFIX) {
        return None;
    }
    if !trunk_reaches(target, trunk, tip) {
        return None;
    }
    let created = creation_of(target, branch);
    crate::branches::reachable_tip(created.as_deref(), tip, true)
}

/// The commit a branch's reflog creation entry names, where one survives.
///
/// git names the reflog's path itself, which resolves to the common
/// directory from any worktree; the files backend keeps it there as the
/// raw `<old> <new>` lines this reads. A ref store with no such file
/// answers nothing, and the proof is then unavailable.
fn creation_of(target: &Utf8Path, branch: &str) -> Option<String> {
    let answer = git(
        target,
        &[
            "rev-parse",
            "--path-format=absolute",
            "--git-path",
            &format!("logs/refs/heads/{branch}"),
        ],
    )
    .ok()
    .filter(|answer| answer.status.success())?;
    let path = String::from_utf8_lossy(&answer.stdout).trim().to_owned();
    let text = std::fs::read_to_string(path).ok()?;
    crate::branches::creation_entry(&text)
}

/// Whether only a question to the forge can find this branch's merge: it
/// has no upstream of its own, it is not protected, and it moved since
/// its creation.
///
/// The caller asks only where no local proof covers the tip. A branch
/// still at its creation commit is new, even where that commit is the
/// head of a merged request, and one with no creation entry cannot be
/// told from it, so neither is asked about.
///
/// SATISFIES maintenance:gone-is-a-candidate-not-proof
#[must_use]
pub fn needs_forge_answer(target: &Utf8Path, trunk: &str, branch: &Branch) -> bool {
    branch.lacks_own_upstream(trunk)
        && branch.name != trunk
        && !branch.name.starts_with(crate::branches::PROTECTED_PREFIX)
        && creation_of(target, &branch.name).is_some_and(|created| created != branch.tip)
}

/// The branches [`needs_forge_answer`] names, counted for a line of text.
fn counted(count: usize) -> String {
    if count == 1 {
        "1 branch with no upstream of its own".to_owned()
    } else {
        format!("{count} branches with no upstream of their own")
    }
}

/// The preview's `--verify` line for one prune verb, with the count of
/// branches that the preview, which stays offline, did not ask about.
#[must_use]
pub fn verify_line(verb: &str, unlinked: usize) -> String {
    let line = format!("{verb} --verify confirms each candidate against the forge");
    if unlinked == 0 {
        return line;
    }
    format!("{line}, and also asks it about {}", counted(unlinked))
}

/// The forge both prune verbs ask, resolved once for a run.
#[derive(Debug)]
pub struct ForgeProof {
    cli: PathBuf,
    forge: Forge,
    repo: String,
}

impl ForgeProof {
    fn resolve(
        target: &Utf8Path,
        forge_flag: Option<&str>,
        repo_flag: Option<&str>,
    ) -> Result<Self, RkError> {
        let resolved = crate::landing::resolve(target, forge_flag, repo_flag)?;
        let forge = Forge::parse(&resolved.forge)
            .ok_or_else(|| RkError::Usage(format!("unknown forge '{}'", resolved.forge)))?;
        let repo = resolved.repo.ok_or_else(crate::landing::repo_unresolved)?;
        let cli = crate::setup::context::resolve_cli(forge)?;
        Ok(Self { cli, forge, repo })
    }

    /// Resolve the forge where this run has a question for it.
    ///
    /// `candidate` says that a gone branch waits for its answer, and
    /// `unlinked` counts the branches with no upstream of their own.
    ///
    /// # Errors
    ///
    /// The resolution failure, where a gone candidate needs the forge.
    /// Without one it is a warning, because a clone with no forge still
    /// prunes on its local proofs.
    ///
    /// SATISFIES maintenance:forge-unavailability-never-authorizes-deletion
    pub fn open(
        target: &Utf8Path,
        (forge_flag, repo_flag): (Option<&str>, Option<&str>),
        candidate: bool,
        unlinked: usize,
        quiet: bool,
        out: Output,
    ) -> Result<Option<Self>, RkError> {
        if !candidate && unlinked == 0 {
            return Ok(None);
        }
        match Self::resolve(target, forge_flag, repo_flag) {
            Ok(forge) => {
                if unlinked > 0 && !quiet {
                    out.frame(format!("asking the forge about {}", counted(unlinked)));
                }
                Ok(Some(forge))
            }
            Err(err) if candidate => Err(err),
            Err(err) => {
                out.warn(format!(
                    "the forge was not asked about {}: {}",
                    counted(unlinked),
                    err.diagnostic().message
                ));
                Ok(None)
            }
        }
    }

    /// Ask about one tip.
    #[must_use]
    pub fn ask(&self, target: &Utf8Path, tip: &str) -> Class {
        let target = target.as_std_path();
        crate::branches::merged_request_for(&self.cli, target, self.forge, &self.repo, tip)
    }
}

/// Whether the trunk reaches one commit.
///
/// A git that cannot answer reads as unreachable, which keeps the branch
/// rather than deleting it. The prune verbs re-ask it at the moment of
/// action for the third proof, which no record holds.
#[must_use]
pub fn trunk_reaches(target: &Utf8Path, trunk: &str, commit: &str) -> bool {
    git(target, &["merge-base", "--is-ancestor", commit, trunk])
        .is_ok_and(|answer| answer.status.success())
}

/// Drop one branch's entry from the ledger, after the branch is gone.
///
/// A retired branch's evidence has nothing left to prove, and a name is
/// reused: keeping the entry would leave the ledger growing and a stale
/// answer standing. A failure here is silent, because the deletion it
/// follows already succeeded and the residue proves nothing.
pub fn forget_integration(target: &Utf8Path, branch: &str) {
    let Some(path) = ledger_path(target) else {
        return;
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        return;
    };
    let Ok(mut ledger) = crate::integrate::Ledger::parse(&text) else {
        return;
    };
    if !ledger.names(branch) {
        return;
    }
    ledger.forget(branch);
    if let Ok(rendered) = ledger.render() {
        let _ = crate::atomic::write(&path, rendered.as_bytes());
    }
}

/// The ledger's path in this clone, where git can name its common
/// directory.
fn ledger_path(target: &Utf8Path) -> Option<std::path::PathBuf> {
    let answer = git(
        target,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .ok()
    .filter(|answer| answer.status.success())?;
    let dir = String::from_utf8_lossy(&answer.stdout).trim().to_owned();
    Some(std::path::Path::new(&dir).join(crate::integrate::LEDGER_PATH))
}

/// The last non-empty stderr line, for a one-line detail.
pub(crate) fn last_line(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("no output")
        .to_owned()
}
