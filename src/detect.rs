//! Forge, repository, and technology detection.
//!
//! One pass reads the configured URL of `origin`, through `git config --get
//! remote.origin.url`: the path is the project, the host chooses the forge.
//! `git remote get-url` is not read, because it applies `url.<base>.insteadOf`,
//! a transport rewrite that can route the remote through a gateway whose host
//! names no forge. An unrecognized host is never defaulted — a wrong
//! guess runs protection calls against the wrong API and fails partway
//! through a setup — so callers refuse and name the override flags instead.
//! The technology is read from the version file, exactly as the bindings
//! define it.

use std::path::Path;
use std::process::Command;

/// A supported forge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forge {
    /// github.com, driven through `gh`.
    Github,
    /// gitlab.com or a self-hosted GitLab, driven through `glab`.
    Gitlab,
}

impl Forge {
    /// The wire and directory name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Github => "github",
            Self::Gitlab => "gitlab",
        }
    }

    /// Parse a `--forge` value.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "github" => Some(Self::Github),
            "gitlab" => Some(Self::Gitlab),
            _ => None,
        }
    }

    /// The forge CLI this forge is driven through.
    #[must_use]
    pub const fn cli(self) -> &'static str {
        match self {
            Self::Github => "gh",
            Self::Gitlab => "glab",
        }
    }

    /// The environment variable that substitutes this forge's CLI.
    #[must_use]
    pub const fn cli_override(self) -> &'static str {
        match self {
            Self::Github => "RK_GH_BIN",
            Self::Gitlab => "RK_GLAB_BIN",
        }
    }

    /// The lowest forge-CLI version this binary calls.
    ///
    /// `gh auth status --active`, which `rk doctor` runs to judge only the
    /// credential this tool would use, first shipped in gh 2.57.0, the
    /// newest of the gh calls: `gh issue develop` needs 2.19.0. The
    /// default naming this binary depends on is a property of the GraphQL
    /// API — `CreateLinkedBranchInput.name` is optional and documented to
    /// default to the issue number and title — so no higher floor buys
    /// correctness.
    ///
    /// The `glab` floor is the version whose source this behavior was
    /// written against. Only `glab api` is called, which is much older, so
    /// the floor is stricter than the calls need.
    #[must_use]
    pub const fn cli_floor(self) -> (u32, u32, u32) {
        match self {
            Self::Github => (2, 57, 0),
            Self::Gitlab => (1, 114, 0),
        }
    }

    /// The command that raises a CLI below [`Self::cli_floor`].
    #[must_use]
    pub const fn cli_upgrade(self) -> &'static str {
        match self {
            Self::Github => "upgrade gh, or point RK_GH_BIN at a newer binary",
            Self::Gitlab => "upgrade glab, or point RK_GLAB_BIN at a newer binary",
        }
    }

    /// Every supported forge, in a stable order.
    pub const ALL: [Self; 2] = [Self::Github, Self::Gitlab];
}

/// What one detection pass observed; every field is an observation, and
/// refusing on what is absent is the caller's decision.
#[derive(Debug, Default)]
pub struct Detection {
    /// The remote's host, where a remote exists and parses.
    pub host: Option<String>,
    /// The project path from the remote: no scheme, no `.git` suffix.
    pub repo: Option<String>,
    /// The forge the host maps to; `None` with a `host` present means the
    /// host is unrecognized.
    pub forge: Option<Forge>,
}

/// Read the `origin` remote of `dir` and map it, without judging.
///
/// The read answers for `dir` alone: the variables a running hook
/// exports are scrubbed, so an inherited `GIT_DIR` cannot answer with
/// another repository's remote. The child runs with `dir` as its working
/// directory rather than through `-C`: where `dir` is the kernel's link
/// to a held directory, the change of directory happens in the child
/// before the exec closes the descriptor, so the child stands in the held
/// directory itself, whatever the pathname has since become.
#[must_use]
pub fn detect(dir: &Path) -> Detection {
    let mut command = Command::new(crate::probes::git_bin());
    for var in crate::maintenance::GIT_HOOK_VARS {
        command.env_remove(var);
    }
    let out = command
        .current_dir(dir)
        .args(["config", "--get", "remote.origin.url"])
        .output();
    let url = match out {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).trim().to_owned(),
        _ => return Detection::default(),
    };
    let Some((host, path)) = split_remote(&url) else {
        return Detection::default();
    };
    let forge = forge_for_host(&host);
    Detection {
        host: Some(host),
        repo: Some(path),
        forge,
    }
}

/// The forge a host maps to. `gitlab.com` and hosts that name gitlab map to
/// GitLab; a self-hosted instance on a host name that says nothing needs
/// `--forge`.
#[must_use]
pub fn forge_for_host(host: &str) -> Option<Forge> {
    if host == "github.com" {
        return Some(Forge::Github);
    }
    if host == "gitlab.com" || host.starts_with("gitlab.") {
        return Some(Forge::Gitlab);
    }
    None
}

/// Host and project path from a git remote URL, for the URL and `scp`-like
/// forms. The path drops a leading slash and a `.git` suffix.
#[must_use]
pub fn split_remote(url: &str) -> Option<(String, String)> {
    let (host, raw_path) = if let Some((_, rest)) = url.split_once("://") {
        let (authority, path) = rest.split_once('/')?;
        let host = authority
            .rsplit_once('@')
            .map_or(authority, |(_, host)| host);
        let host = host.split(':').next()?;
        (host.to_owned(), path.to_owned())
    } else {
        let (authority, path) = url.split_once(':')?;
        let host = authority
            .rsplit_once('@')
            .map_or(authority, |(_, host)| host);
        (host.to_owned(), path.to_owned())
    };
    let path = raw_path
        .trim_start_matches('/')
        .trim_end_matches('/')
        .trim_end_matches(".git")
        .to_owned();
    (!host.is_empty() && !path.is_empty()).then_some((host, path))
}

/// The technology of a repository, read from its version file.
///
/// `Cargo.toml` means rust, `pyproject.toml` means python, a `VERSION`
/// file means bash. Where several are present the first in that order
/// answers, which is what the dependency verbs key on; a landing reads
/// them all through [`technologies_of`].
#[must_use]
pub fn tech_of(dir: &Path) -> Option<&'static str> {
    technologies_of(dir).first().copied()
}

/// Every technology the version files name, in the bindings' order:
/// `Cargo.toml` is rust, `pyproject.toml` is python, and a `VERSION` file
/// is bash. Zero or many.
#[must_use]
pub fn technologies_of(dir: &Path) -> Vec<&'static str> {
    [
        ("Cargo.toml", "rust"),
        ("pyproject.toml", "python"),
        ("VERSION", "bash"),
    ]
    .into_iter()
    .filter(|(file, _)| dir.join(file).is_file())
    .map(|(_, technology)| technology)
    .collect()
}

/// What one observation of a target found.
///
/// Every technology its version files name, and what its origin remote
/// says. Every field is an observation; deciding on it is the
/// resolution's job.
#[derive(Debug, Default)]
pub struct Observation {
    /// The technologies present, in the bindings' order.
    pub technologies: Vec<&'static str>,
    /// The remote's host, where a remote exists and parses.
    pub host: Option<String>,
    /// The project path from the remote.
    pub repo: Option<String>,
    /// The forge the host maps to.
    pub forge: Option<Forge>,
}

/// Observe `dir` once: its version files and its origin remote.
#[must_use]
pub fn observe(dir: &Path) -> Observation {
    let detected = detect(dir);
    Observation {
        technologies: technologies_of(dir),
        host: detected.host,
        repo: detected.repo,
        forge: detected.forge,
    }
}

#[cfg(test)]
mod tests {
    use super::{Forge, forge_for_host, split_remote};

    #[test]
    fn a_remote_splits_into_host_and_path_in_both_forms() {
        assert_eq!(
            split_remote("https://github.com/owner/name.git"),
            Some(("github.com".into(), "owner/name".into()))
        );
        assert_eq!(
            split_remote("git@gitlab.com:group/sub/name.git"),
            Some(("gitlab.com".into(), "group/sub/name".into()))
        );
        assert_eq!(
            split_remote("ssh://git@github.com:22/owner/name.git"),
            Some(("github.com".into(), "owner/name".into()))
        );
        assert_eq!(split_remote("not a url"), None);
    }

    #[test]
    fn a_host_maps_to_its_forge_and_an_unknown_host_to_none() {
        assert_eq!(forge_for_host("github.com"), Some(Forge::Github));
        assert_eq!(forge_for_host("gitlab.com"), Some(Forge::Gitlab));
        assert_eq!(forge_for_host("gitlab.example.org"), Some(Forge::Gitlab));
        assert_eq!(forge_for_host("codeberg.org"), None);
    }
}
