//! The target-side landing model: parameter resolution, what a target
//! currently holds, and the direct writes.
//!
//! Every landable file has a declared kind, `rendered` files release-kit
//! owns and may rewrite, `seeded` files the target tunes, `state` files
//! the release automation maintains, and a `rendered` file's bytes are a
//! deterministic function of the embedded sources plus the landing
//! parameters, so a later command can compare what is on disk against
//! what would be written.
//!
//! The pure pieces of that model, the kind table, the token rendering,
//! the block templating, the splice and marker judgments, the capability
//! selection, and the Nix crate-shape judgment, have one implementation
//! in [`crate::projection`] and are re-exported here under their old
//! names. [`Params`], the resolved input every projection takes, lives in
//! [`crate::profile`] and is re-exported here. What lives in this file is
//! the readers of a target's recorded destinations and the submodules
//! that lock, write, and record.
pub mod apply;
pub mod gate;
pub mod invariants;
pub mod lock;
pub mod manifest;

use camino::Utf8Path;

pub use crate::projection::{
    AGENTS_DESTINATION, BLOCK_BEGIN, BLOCK_DESTINATIONS, BLOCK_END, BRANCH_GRAMMAR,
    CODE_SCANNING_DESTINATIONS, CODE_SCANNING_TECHS, GLOSSARY_DESTINATION, HOOK_TYPES_LINE,
    HOOKS_BEGIN, HOOKS_DESTINATION, HOOKS_END, Kind, LINE_PREFIX_RE_TOKEN, LINE_PREFIX_TOKEN,
    LOCAL_HOOK_TYPES_LINE, NIX_DESTINATIONS, NIX_WITHHOLDABLE, OWNER_TOKEN, REPO_PLACEHOLDER,
    REPO_TOKEN, SCOPE_SHAPE, SCOPE_SHAPE_TOKEN, SCORECARD_DESTINATIONS, SECURITY_SPANS,
    STYLE_TOKEN, TRUNK_BRANCH_TOKEN, authored, block_markers, destinations, extract_block,
    hooks_marker_defect, kind_of, marker_defect, render, scope_is_shaped, splice_hooks_block,
    splice_marked_block, substitute,
};
pub use manifest::{CheckoutMode, Integration, MergeForm, Provider, Style};
use serde::Serialize;

use crate::diagnostic::{Diagnostic, Reason};
use crate::error::RkError;

pub use crate::profile::{Inputs, Params, Purpose};

/// One destination a landing withholds, with why.
#[derive(Debug, Clone, Serialize)]
pub struct Withheld {
    /// The destination that stays out.
    pub path: String,
    /// The reason, stated once per destination so a machine reader needs
    /// no join.
    pub reason: String,
}

/// The bytes a recorded destination currently holds, by the placement
/// its name implies.
///
/// The marked block for `AGENTS.md` and `.pre-commit-config.yaml`, the
/// whole file otherwise. `None` means the file — or the block — is
/// absent.
///
/// # Errors
///
/// Any read failure other than the file being absent.
pub fn read_recorded(target: &Utf8Path, destination: &str) -> std::io::Result<Option<Vec<u8>>> {
    let path = target.join(destination);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if let Some((begin, end)) = block_markers(destination) {
        let text = String::from_utf8_lossy(&bytes);
        Ok(extract_block(&text, begin, end).map(|block| block.as_bytes().to_vec()))
    } else {
        Ok(Some(bytes))
    }
}

/// What one detection pass resolved for a forge verb, with the override
/// flags applied: a forge this binary drives, and the project path.
#[derive(Debug)]
pub struct Resolved {
    /// The forge whose adapter applies.
    pub forge: String,
    /// The project path, where a flag or the remote names one.
    pub repo: Option<String>,
}

/// Resolve the forge and the repository a forge verb acts on, in one
/// pass: the flags override, and the `origin` remote answers otherwise.
///
/// An unrecognized host refuses rather than defaulting: a forge call
/// against the wrong API is a half-run setup that looks done.
///
/// # Errors
///
/// Returns [`RkError::Usage`] for an unknown `--forge` value, and a
/// refusal naming the override when no forge resolves.
pub fn resolve(
    target: &Utf8Path,
    forge_flag: Option<&str>,
    repo_flag: Option<&str>,
) -> Result<Resolved, RkError> {
    let forge_flag = forge_flag
        .map(|name| {
            crate::detect::Forge::parse(name).ok_or_else(|| {
                RkError::Usage(format!(
                    "unknown forge '{name}'; the forges are: github, gitlab"
                ))
            })
        })
        .transpose()?;
    let detected = crate::detect::detect(target.as_std_path());
    let forge = forge_flag
        .or(detected.forge)
        .map(|forge| forge.as_str().to_owned())
        .ok_or_else(|| {
            let message = detected.host.map_or_else(
                || "no forge detected: the target has no origin remote".to_owned(),
                |host| format!("no forge detected: the host {host} is not recognized"),
            );
            RkError::refusal(
                Diagnostic::new(Reason::ForgeUndetected, message)
                    .expected("a github.com or gitlab remote, or --forge")
                    .action("pass --forge <github|gitlab>"),
            )
        })?;
    Ok(Resolved {
        forge,
        repo: repo_flag.map(str::to_owned).or(detected.repo),
    })
}

/// The refusal a verb answers when it needs the `repo` parameter and
/// neither a flag nor the remote supplies one.
#[must_use]
pub fn repo_unresolved() -> RkError {
    RkError::missing(
        Diagnostic::new(
            Reason::ForgeUndetected,
            "no repository detected: the target has no origin remote",
        )
        .expected("an origin remote naming the project")
        .action("pass --repo <path>"),
    )
}

/// Hold every accepted-drift entry to its whole domain.
///
/// The domain is a whole rendered file the projection selects and the
/// receipt records, because an entry accepts a deviation from bytes a
/// landing wrote. Every verb that resolves the declaration calls this
/// before it writes.
///
/// # Errors
/// A `config-invalid` refusal naming the destination and the fault.
///
/// SATISFIES accepted-drift:an-accepted-drift-names-its-reason-and-its-bytes
pub fn accepted_drift_faults(
    projection: &crate::projection::Projection,
    recorded: Option<&manifest::Manifest>,
    config: Option<&crate::config::Config>,
) -> Result<(), crate::error::RkError> {
    let Some(config) = config else {
        return Ok(());
    };
    for destination in config.landing.accepted_drift.keys() {
        if let Some(fault) = projection.accepted_drift_fault(destination) {
            return Err(crate::config::invalid(fault));
        }
        let recorded_whole = recorded
            .and_then(|record| record.file(destination))
            .is_some_and(|file| {
                file.kind == Kind::Rendered && file.placement == manifest::Placement::Whole
            });
        if !recorded_whole {
            return Err(crate::config::invalid(format!(
                "landing.accepted_drift names {destination}, which no receipt records as a whole rendered file; an entry accepts a deviation from bytes a landing wrote"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        AGENTS_DESTINATION, BLOCK_BEGIN, BLOCK_DESTINATIONS, BLOCK_END, BRANCH_GRAMMAR,
        CheckoutMode, GLOSSARY_DESTINATION, HOOK_TYPES_LINE, HOOKS_BEGIN, HOOKS_DESTINATION,
        HOOKS_END, Integration, Kind, LOCAL_HOOK_TYPES_LINE, Provider, SCOPE_SHAPE, Style,
        extract_block, kind_of, render, splice_hooks_block, splice_marked_block,
    };
    use crate::embedded;
    use crate::profile::{
        CapabilityRequests, GitWorkflow, ProfileSnapshot, ReleaseIntent, ReleaseMode,
    };
    use crate::projection::{self, Projection, ProjectionInput, TargetEvidence};

    /// Every pairing of the two Git workflow axes, which are orthogonal.
    const MODE_PAIRS: [(CheckoutMode, Integration); 4] = [
        (CheckoutMode::MainWorktree, Integration::Forge),
        (CheckoutMode::LinkedWorktree, Integration::Forge),
        (CheckoutMode::MainWorktree, Integration::Local),
        (CheckoutMode::LinkedWorktree, Integration::Local),
    ];

    /// The candidate destinations for `params` over a target that holds
    /// nothing, in destination order.
    fn destinations(params: &super::Params) -> Vec<String> {
        Projection::compute(&ProjectionInput {
            params: params.clone(),
            evidence: TargetEvidence {
                crate_shape: projection::CrateShape {
                    cargo_toml: Some(
                        "[package]\nname = \"widget\"\nversion = \"0.1.0\"\n".to_owned(),
                    ),
                    cargo_lock: true,
                    main_rs: true,
                },
                ..TargetEvidence::default()
            },
        })
        .expect("the pair projects")
        .candidates
        .into_iter()
        .map(|candidate| candidate.destination)
        .collect()
    }

    fn routing_block(workflow_guards: bool) -> String {
        projection::routing_block(workflow_guards).expect("the binary embeds the block")
    }

    fn hooks_block(mode: CheckoutMode) -> String {
        projection::hooks_block(mode, Integration::Forge, true)
            .expect("the binary embeds the block")
    }

    fn hooks_block_for(mode: CheckoutMode, integration: Integration) -> String {
        projection::hooks_block(mode, integration, true).expect("the binary embeds the block")
    }

    fn unguarded_hooks_block(mode: CheckoutMode, integration: Integration) -> String {
        projection::hooks_block(mode, integration, false).expect("the binary embeds the block")
    }

    fn glossary_block() -> String {
        projection::glossary_block().expect("the binary embeds the block")
    }

    /// The splice returns the document's bytes; every assertion below
    /// reads them back as text, which every fixture here is.
    fn spliced(existing: Option<&str>, block: &str) -> String {
        String::from_utf8(splice_marked_block(existing.map(str::as_bytes), block))
            .expect("the fixtures are text")
    }

    #[test]
    fn private_reporting_path_tokens_are_reproducible() {
        for repo in [
            "acme/widget",
            "acme/group/widget",
            "acme/OWNER-RK_STYLE-RK_SCOPE_SHAPE",
        ] {
            assert_eq!(
                super::render(
                    b"RK_REPO RK_REPO OWNER RK_STYLE RK_SCOPE_SHAPE",
                    &super::Params::for_test(repo, Some(super::Style::Trunk))
                ),
                format!("{repo} {repo} acme trunk {}", super::SCOPE_SHAPE).as_bytes()
            );
        }
        assert_eq!(super::kind_of("SECURITY.md"), Some(super::Kind::Rendered));
    }

    /// Both forge policies carry exactly one ordered pair of every
    /// security marker. The span renderer treats anything else as a
    /// source defect and leaves the bytes alone, so this test is what
    /// keeps a defect out of a release rather than out of one landing.
    #[test]
    fn each_forge_policy_carries_one_ordered_pair_of_every_span() {
        for forge in ["github", "gitlab"] {
            let bytes = embedded::SNIPPETS
                .get_file(format!("_shared/{forge}/SECURITY.md"))
                .expect("the policy ships")
                .contents();
            let text = String::from_utf8_lossy(bytes);
            for (begin, end) in super::SECURITY_SPANS {
                let begin = String::from_utf8_lossy(begin);
                let end = String::from_utf8_lossy(end);
                assert_eq!(text.matches(begin.as_ref()).count(), 1, "{forge} {begin}");
                assert_eq!(text.matches(end.as_ref()).count(), 1, "{forge} {end}");
                assert!(
                    text.find(begin.as_ref()) < text.find(end.as_ref()),
                    "{forge}: {begin} must precede {end}"
                );
            }
            // The scope span is empty and closes the channel paragraph, so
            // stripping it leaves the authored bytes and filling it opens
            // one paragraph right after the channel's.
            let (begin, end) = super::SECURITY_SPANS[3];
            let span = format!(
                "{}{}\n\n",
                String::from_utf8_lossy(begin),
                String::from_utf8_lossy(end)
            );
            let at = text
                .find(&span)
                .expect("the scope span is empty and ends a paragraph");
            let channel = text[..at]
                .rfind("\n\n")
                .expect("a paragraph opens before it");
            assert!(
                text[channel..at].contains("RK_SECURITY_CONTACT_END"),
                "{forge}: the scope span closes the channel paragraph"
            );
        }
    }

    /// The default answers reproduce each forge's authored policy exactly,
    /// markers removed and each forge's own wording kept; an answered one
    /// states it; and a contact spelling a token name lands literally,
    /// because the spans resolve after every substitution.
    #[test]
    fn the_security_spans_render_per_answer() {
        for forge in ["github", "gitlab"] {
            let bytes = embedded::SNIPPETS
                .get_file(format!("_shared/{forge}/SECURITY.md"))
                .expect("the policy ships")
                .contents();
            let authored = String::from_utf8_lossy(bytes);
            let stripped = {
                let mut text = authored.clone().into_owned();
                for (begin, end) in super::SECURITY_SPANS {
                    text = text.replace(&String::from_utf8_lossy(begin).into_owned(), "");
                    text = text.replace(&String::from_utf8_lossy(end).into_owned(), "");
                }
                text
            };
            let mut default =
                super::Params::for_test_security("", crate::config::RESPONSE_DEFAULT, "");
            default.set_pair_for_test("rust", forge);
            let rendered = String::from_utf8(render(bytes, &default)).expect("text");
            assert_eq!(
                rendered,
                stripped.replace("RK_REPO", "acme/widget"),
                "{forge}: the default answers must reproduce the authored policy"
            );
            assert!(!rendered.contains("RK_SECURITY"), "{forge}: {rendered}");

            let scope = "This wraps the RK_REPO CLI. Report a flaw in it upstream.\nThis policy covers the wrapper.";
            let mut answered = super::Params::for_test_security(
                "OWNER RK_REPO <team@acme.example>",
                "14 days",
                scope,
            );
            answered.set_pair_for_test("rust", forge);
            let rendered = String::from_utf8(render(bytes, &answered)).expect("text");
            assert!(
                rendered.contains("OWNER RK_REPO <team@acme.example>"),
                "{forge}: a contact spelling a token name lands literally: {rendered}"
            );
            assert!(
                rendered.contains("Maintainers acknowledge a report within 14 days."),
                "{forge}: {rendered}"
            );
            assert!(
                rendered.contains("This policy commits to no disclosure deadline."),
                "{forge}: {rendered}"
            );
            assert!(
                !rendered.contains("best-effort basis"),
                "{forge}: a stated window replaces the best-effort sentence: {rendered}"
            );
            assert!(
                !rendered.contains("no response or disclosure deadline"),
                "{forge}: a stated window contradicts the response disclaimer: {rendered}"
            );
            // The scope lands literally, as its own paragraph right after
            // the channel paragraph, and the next authored paragraph keeps
            // its place.
            let paragraphs: Vec<&str> = rendered.split("\n\n").collect();
            let at = paragraphs
                .iter()
                .position(|paragraph| *paragraph == scope)
                .unwrap_or_else(|| panic!("{forge}: the scope is one paragraph: {rendered}"));
            assert!(
                paragraphs[at - 1].contains("team@acme.example"),
                "{forge}: the scope follows the channel paragraph: {rendered}"
            );
            assert!(!rendered.contains("RK_SECURITY"), "{forge}: {rendered}");
        }
    }

    /// A defective span leaves the bytes alone rather than producing a
    /// half-written sentence: the source test above is what catches one.
    #[test]
    fn a_defective_span_renders_unchanged() {
        let (begin, end) = super::SECURITY_SPANS[0];
        let begin = String::from_utf8_lossy(begin).into_owned();
        let end = String::from_utf8_lossy(end).into_owned();
        let params = super::Params::for_test_security("team@acme.example", "1 day", "");
        for baseline in [
            format!("contact {begin}a maintainer\n"),
            format!("contact a maintainer{end}\n"),
            format!("contact {end}a maintainer{begin}\n"),
            "contact a maintainer\n".to_owned(),
        ] {
            assert_eq!(
                render(baseline.as_bytes(), &params),
                baseline.as_bytes(),
                "{baseline}"
            );
        }
    }

    /// Every snippet destination has a declared kind: a new landable file
    /// without a classification fails here, not at a landing. The shared
    /// zone's files are enumerated the same way.
    #[test]
    fn the_kind_table_closes_over_every_snippet() {
        for tech_dir in embedded::SNIPPETS.dirs() {
            for pair_dir in tech_dir.dirs() {
                let prefix = format!("{}/", pair_dir.path().to_string_lossy());
                for (path, _) in embedded::walk(pair_dir) {
                    let destination = path.strip_prefix(&prefix).unwrap_or(&path);
                    assert!(
                        kind_of(destination).is_some(),
                        "{destination}: no declared kind"
                    );
                }
            }
        }
        for block in BLOCK_DESTINATIONS {
            assert_eq!(kind_of(block), Some(Kind::Rendered), "{block}");
        }
        assert_eq!(kind_of("something-else.txt"), None);
    }

    /// Substitution is total and derives from the repo parameter's first
    /// segment, so a nested GitLab project path still yields its root
    /// namespace. The scope shape rests on no parameter, so it renders
    /// under every landing.
    #[test]
    fn rendering_substitutes_every_owner_occurrence() {
        let baseline = b"if: repository_owner == 'OWNER'\n# OWNER again: OWNER\n";
        let rendered = render(baseline, &super::Params::for_test("acme/sub/widget", None));
        let text = String::from_utf8(rendered).expect("rendered bytes stay text");
        assert_eq!(text, "if: repository_owner == 'acme'\n# acme again: acme\n");

        let baseline = b"match (RK_SCOPE_SHAPE)\n";
        let rendered = render(baseline, &super::Params::for_test("acme/widget", None));
        let text = String::from_utf8(rendered).expect("rendered bytes stay text");
        assert_eq!(text, format!("match ({SCOPE_SHAPE})\n"));
    }

    /// The one scope shape is a bracket expression an extended regular
    /// expression takes verbatim: lowercase, and with the `-` last, where
    /// it stands for itself rather than opening a range.
    #[test]
    fn the_scope_shape_drops_into_the_title_check() {
        assert_eq!(SCOPE_SHAPE, "[a-z0-9._/-]+");
        assert!(
            !SCOPE_SHAPE.contains('\''),
            "the title checks single-quote it"
        );
    }

    /// The predicate `rk message --check` calls and the pattern the title
    /// checks render admit exactly the same characters. The pattern is
    /// expanded here from its own text, so editing one owner without the
    /// other fails: the desk and the forge judge one language.
    #[test]
    fn the_scope_predicate_and_the_rendered_pattern_agree() {
        let body = SCOPE_SHAPE
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix("]+"))
            .expect("the shape is one bracket expression, repeated");
        let chars: Vec<char> = body.chars().collect();
        let mut admitted = std::collections::BTreeSet::new();
        let mut at = 0;
        while at < chars.len() {
            // A `-` with a neighbour on each side opens a range; last, it
            // stands for itself, which is why the shape ends with it.
            if at + 2 < chars.len() && chars[at + 1] == '-' {
                for c in chars[at]..=chars[at + 2] {
                    admitted.insert(c);
                }
                at += 3;
            } else {
                admitted.insert(chars[at]);
                at += 1;
            }
        }
        for byte in 0..=127u8 {
            let c = char::from(byte);
            assert_eq!(
                super::scope_is_shaped(&c.to_string()),
                admitted.contains(&c),
                "the predicate and {SCOPE_SHAPE} disagree on {c:?}"
            );
        }
        assert!(super::scope_is_shaped("guides/release"));
        assert!(!super::scope_is_shaped(""), "a scope is never empty");
        assert!(!super::scope_is_shaped("Specs Ugly"));
    }

    /// The forge's own capabilities land with every automatic pair on that
    /// forge: the title gate and the reporting policy, and the shared zone
    /// is never a technology.
    #[test]
    fn the_shared_zone_composes_into_the_pair() {
        let mut github = super::Params::for_test("acme/widget", Some(Style::Trunk));
        github.set_pair_for_test("rust", "github");
        let github = destinations(&github);
        assert!(
            github.contains(&".github/workflows/pr-title.yml".to_owned()),
            "the shared title check lands with the pair"
        );
        assert!(github.contains(&"SECURITY.md".to_owned()));
        let mut gitlab = super::Params::for_test("acme/widget", Some(Style::Trunk));
        gitlab.set_pair_for_test("rust", "gitlab");
        let gitlab = destinations(&gitlab);
        assert!(
            gitlab.contains(&".gitlab/ci/mr-title.yml".to_owned()),
            "the shared title job lands with the pair"
        );
        assert!(
            !crate::profile::catalog::known_drivers()
                .iter()
                .any(|driver| driver.starts_with('_')),
            "the shared zone is no driver"
        );
    }

    /// A loaded record reaches the projection unchanged, including old
    /// records' absent style and the two checkout modes.
    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "one sweep builds a whole record for every combination it round-trips"
    )]
    fn params_from_a_record_round_trips() {
        use super::{Params, manifest};
        let dir = tempfile::tempdir().expect("a scratch target exists");
        let target = camino::Utf8Path::from_path(dir.path()).expect("utf-8 path");
        let prefix = Some(crate::config::LINE_PREFIX_DEFAULT.to_owned());
        for tech in ["rust", "bash"] {
            for forge in ["github", "gitlab"] {
                for (checkout_mode, integration) in MODE_PAIRS {
                    for style in [None, Some(Style::Trunk), Some(Style::Lines)] {
                        for ((nix, scorecard), code_scanning) in [
                            ((false, false), None),
                            ((false, true), Some(Provider::Semgrep)),
                            ((true, false), Some(Provider::CodeQl)),
                            ((true, true), None),
                        ] {
                            let record = manifest::Manifest {
                                schema_version: manifest::SCHEMA_VERSION,
                                rk_version: "0.1.0".to_owned(),
                                origin: "init".to_owned(),
                                landed_at: "2026-08-29T00:00:00Z".to_owned(),
                                profile: ProfileSnapshot {
                                    technologies: vec![tech.to_owned()],
                                    forge: Some(forge.to_owned()),
                                    release: ReleaseIntent {
                                        mode: ReleaseMode::Automatic,
                                        driver: Some(tech.to_owned()),
                                        style,
                                        line_prefix: prefix.clone(),
                                        registry: None,
                                        build: None,
                                    },
                                },
                                git: GitWorkflow {
                                    trunk: crate::config::TRUNK_DEFAULT.to_owned(),
                                    checkout_mode,
                                    integration,
                                    merge_form: crate::landing::MergeForm::Squash,
                                },
                                capabilities: CapabilityRequests {
                                    nix_packaging: nix,
                                    reporting_policy: true,
                                    scorecard,
                                    code_scanning,
                                    workflow_guards: Some(true),
                                },
                                parameters: manifest::Parameters {
                                    repo: "acme/team/widget".to_owned(),
                                    security_contact: String::new(),
                                    security_response: crate::config::RESPONSE_DEFAULT.to_owned(),
                                    security_scope: String::new(),
                                    required_check: "gate".to_owned(),
                                    dev_environment: None,
                                    release_environment: String::new(),
                                },
                                files: Vec::new(),
                                pins: std::collections::BTreeMap::new(),
                            };
                            manifest::write(target, &record).expect("the record writes");
                            let loaded = manifest::load(target)
                                .expect("the record loads")
                                .expect("the record exists");
                            let params = Params::from_record(&loaded);
                            assert_eq!(params.driver(), Some(tech));
                            assert_eq!(params.forge(), Some(forge));
                            assert_eq!(params.repo(), "acme/team/widget");
                            assert_eq!(params.integration(), integration);
                            assert_eq!(params.style(), style);
                            assert_eq!(params.nix_packaging(), nix);
                            assert_eq!(params.scorecard(), scorecard);
                            assert_eq!(params.code_scanning(), code_scanning);
                            // The loaded record and the same answers given
                            // directly project the same candidate tree.
                            let mut direct = super::Params::for_test("acme/team/widget", style);
                            direct.set_pair_for_test(tech, forge);
                            direct.set_checkout_mode_for_test(checkout_mode);
                            direct.set_integration_for_test(integration);
                            direct.set_nix_for_test(nix);
                            direct.set_scorecard_for_test(scorecard);
                            direct.set_code_scanning_for_test(code_scanning);
                            assert_eq!(params, direct);
                            let projected = destinations(&params);
                            for block in
                                [AGENTS_DESTINATION, GLOSSARY_DESTINATION, HOOKS_DESTINATION]
                            {
                                assert!(projected.contains(&block.to_owned()), "{block}");
                            }
                            for destination in super::NIX_DESTINATIONS {
                                assert_eq!(
                                    projected.contains(&destination.to_owned()),
                                    nix && tech == "rust",
                                    "{tech} {forge} nix={nix}: {destination}"
                                );
                            }
                            // The Scorecard workflow ships in the shared
                            // GitHub zone alone, so the request reaches
                            // every binding and no GitLab landing.
                            for destination in super::SCORECARD_DESTINATIONS {
                                assert_eq!(
                                    projected.contains(&destination.to_owned()),
                                    scorecard && forge == "github",
                                    "{tech} {forge} scorecard={scorecard}: {destination}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    fn resolved_test_params(
        tech: &str,
        resolved: &super::Resolved,
        checkout_mode: CheckoutMode,
        style: Option<Style>,
        nix: bool,
        scorecard: bool,
        code_scanning: Option<Provider>,
    ) -> Result<super::Params, crate::error::RkError> {
        let technologies = vec![tech.to_owned()];
        super::Params::resolve(
            camino::Utf8Path::new("."),
            &super::Inputs {
                technologies: &technologies,
                forge: Some(&resolved.forge),
                repo: resolved.repo.as_deref(),
                release_mode: Some(ReleaseMode::Automatic),
                release_driver: Some(tech),
                style,
                // GitLab refuses the answer, because it names no check.
                required_check: (resolved.forge == "github").then_some("gate"),
                build_packages: None,
                trunk: None,
                checkout_mode: Some(checkout_mode),
                integration: None,
                merge_form: None,
                nix: Some(nix),
                reporting_policy: None,
                scorecard: Some(scorecard),
                code_scanning: Some(code_scanning),
                workflow_guards: Some(true),
            },
            None,
            None,
            super::Purpose::Init,
        )
    }

    /// A rendered projection carries no unsubstituted token and no
    /// mechanical sentinel; the one judgment sentinel stays in its seeded
    /// file.
    #[test]
    fn a_projection_renders_owned_files_and_keeps_seeded_judgment() {
        let params = resolved_test_params(
            "rust",
            &super::Resolved {
                forge: "github".to_owned(),
                repo: Some("acme/widget".to_owned()),
            },
            CheckoutMode::MainWorktree,
            Some(Style::Trunk),
            false,
            false,
            None,
        )
        .expect("the parameters resolve");
        let entries = Projection::compute(&ProjectionInput {
            params: params.clone(),
            evidence: TargetEvidence::default(),
        })
        .expect("the pair projects")
        .candidates;
        let workflow = entries
            .iter()
            .find(|entry| entry.destination.ends_with("release-plz.yml"))
            .expect("the workflow projects");
        assert_eq!(workflow.kind, Kind::Rendered);
        let text = String::from_utf8_lossy(&workflow.bytes);
        assert!(!text.contains("OWNER"), "an owner token survived rendering");
        assert!(text.contains("'acme'"));
        assert!(!text.contains("TODO(release-kit)"));
        let title = entries
            .iter()
            .find(|entry| entry.destination.ends_with("pr-title.yml"))
            .expect("the title check projects");
        let text = String::from_utf8_lossy(&title.bytes);
        assert!(text.contains(SCOPE_SHAPE), "{text}");
        assert!(
            !text.contains("RK_SCOPE_SHAPE"),
            "a scope token survived: {text}"
        );
        let seeded = entries
            .iter()
            .find(|entry| entry.destination == "release-plz.toml")
            .expect("the seeded file projects");
        assert_eq!(seeded.kind, Kind::Seeded);
        let authored = embedded::SNIPPETS
            .get_file("rust/github/release-plz.toml")
            .expect("the seed ships")
            .contents();
        assert_eq!(
            seeded.bytes,
            crate::projection::registry_lines(authored, &params),
            "a seeded file lands as authored, with the lines of the unanswered registry"
        );
        assert!(
            !String::from_utf8_lossy(&seeded.bytes).contains("RK_IF_"),
            "no registry marker survives in a seed"
        );
        assert!(String::from_utf8_lossy(&seeded.bytes).contains("TODO(release-kit)"));
        for block in BLOCK_DESTINATIONS {
            let entry = entries
                .iter()
                .find(|entry| entry.destination == block)
                .expect("every block is part of the projection");
            let text = String::from_utf8_lossy(&entry.bytes);
            assert!(
                !text.contains("RK_SCOPE_SHAPE"),
                "{block} kept a token: {text}"
            );
        }
    }

    /// The Nix destinations project only under the opt-in: off, none of
    /// them appears; on, the rust pairs carry them — the gitlab pair too,
    /// minus the workflow, which is a forge file the gitlab pair does
    /// not ship — and a pair without them projects the smaller product.
    #[test]
    fn the_nix_destinations_project_only_under_the_opt_in() {
        use super::NIX_DESTINATIONS;
        let paths = |nix: bool, forge: &str| -> Vec<String> {
            destinations(
                &resolved_test_params(
                    "rust",
                    &super::Resolved {
                        forge: forge.to_owned(),
                        repo: Some("acme/widget".to_owned()),
                    },
                    CheckoutMode::LinkedWorktree,
                    Some(Style::Trunk),
                    nix,
                    false,
                    None,
                )
                .expect("the parameters resolve"),
            )
        };
        let off = paths(false, "github");
        for destination in NIX_DESTINATIONS {
            assert!(!off.contains(&destination.to_owned()), "{destination}");
        }
        let on = paths(true, "github");
        for destination in ["nix/package.nix", "flake.nix", "flake.lock"] {
            assert!(on.contains(&destination.to_owned()), "{destination}");
        }
        // The capability lands no workflow, so both forges land the same
        // set: a job proving the build holds a merge only inside the
        // workflow the required check needs, and that one is the
        // target's own.
        let gitlab = paths(true, "gitlab");
        assert!(gitlab.contains(&"nix/package.nix".to_owned()));
        assert!(
            !on.iter()
                .chain(gitlab.iter())
                .any(|destination| destination.contains("nix.yml"))
        );
        let bash = destinations(
            &resolved_test_params(
                "bash",
                &super::Resolved {
                    forge: "github".to_owned(),
                    repo: Some("acme/widget".to_owned()),
                },
                CheckoutMode::LinkedWorktree,
                Some(Style::Trunk),
                true,
                false,
                None,
            )
            .expect("the parameters resolve"),
        );
        assert!(
            bash.iter()
                .all(|destination| !NIX_DESTINATIONS.contains(&destination.as_str()))
        );
    }

    /// The github and gitlab copies of the forge-independent Nix seeds
    /// stay byte-identical: the loader composes exactly two layers and has
    /// no technology-wide zone, so the duplication is deliberate and this
    /// parity test is what keeps it honest.
    #[test]
    fn the_nix_seeds_are_identical_across_forge_pairs() {
        for name in ["nix/package.nix", "flake.nix", "flake.lock"] {
            let github = embedded::SNIPPETS
                .get_file(format!("rust/github/{name}"))
                .expect("the github copy ships")
                .contents();
            let gitlab = embedded::SNIPPETS
                .get_file(format!("rust/gitlab/{name}"))
                .expect("the gitlab copy ships")
                .contents();
            assert_eq!(github, gitlab, "{name} diverged between the pairs");
        }
    }

    /// The withhold judgment: a flake pair of the target's own withholds
    /// the pair and the workflow while the package expression lands, a
    /// crate shape the seed does not support withholds everything, and a
    /// clean single-crate target withholds nothing.
    #[test]
    fn the_nix_withhold_judgment_covers_the_three_shapes() {
        use super::NIX_DESTINATIONS;
        let dir = tempfile::tempdir().expect("a scratch target exists");
        let target = camino::Utf8Path::from_path(dir.path()).expect("utf-8 path");
        let project = |nix: bool| {
            let params = resolved_test_params(
                "rust",
                &super::Resolved {
                    forge: "github".to_owned(),
                    repo: Some("acme/widget".to_owned()),
                },
                CheckoutMode::LinkedWorktree,
                Some(Style::Trunk),
                nix,
                false,
                None,
            )
            .expect("the parameters resolve");
            let evidence = TargetEvidence::gather(target, None).expect("the evidence reads");
            Projection::compute(&ProjectionInput { params, evidence }).expect("the pair projects")
        };
        let withheld = |projection: &Projection| -> Vec<String> {
            projection
                .omissions
                .iter()
                .map(|omission| omission.destination.clone())
                .collect()
        };
        let landed = |projection: &Projection, destination: &str| {
            projection
                .candidates
                .iter()
                .any(|candidate| candidate.destination == destination)
        };

        // No Cargo.toml: the whole capability is withheld by name.
        let all = project(true);
        assert_eq!(
            withheld(&all),
            ["flake.lock", "flake.nix", "nix/package.nix"]
        );
        assert!(
            all.candidates
                .iter()
                .all(|entry| !NIX_DESTINATIONS.contains(&entry.destination.as_str()))
        );

        // A single crate with its own flake: the seed pair is withheld,
        // and the package expression still lands.
        std::fs::write(
            target.join("Cargo.toml"),
            "[package]\nname = \"widget\"\nversion = \"0.1.0\"\n",
        )
        .expect("the crate manifest writes");
        std::fs::write(target.join("Cargo.lock"), "version = 4\n").expect("the lock writes");
        std::fs::create_dir_all(target.join("src")).expect("the src dir exists");
        std::fs::write(target.join("src/main.rs"), "fn main() {}\n").expect("the main writes");
        std::fs::write(target.join("flake.nix"), "{ }\n").expect("the flake writes");
        let all = project(true);
        assert_eq!(withheld(&all), ["flake.lock", "flake.nix"]);
        assert!(landed(&all, "nix/package.nix"));

        // A clean single crate: nothing is withheld.
        std::fs::remove_file(target.join("flake.nix")).expect("the flake removes");
        let all = project(true);
        assert!(all.omissions.is_empty());
        assert!(landed(&all, "flake.nix"));

        // Off, the judgment does not even look.
        let all = project(false);
        assert!(all.omissions.is_empty());
        assert!(!landed(&all, "flake.nix"));
    }

    /// The glossary takes the same three shapes the routing block does,
    /// and the marker pair it shares with `AGENTS.md` is what makes one
    /// splice serve both.
    #[test]
    fn the_glossary_splices_into_every_shape() {
        let owned = glossary_block();
        let block = owned.as_str();

        let fresh = spliced(None, block);
        assert_eq!(fresh, format!("{block}\n"));
        assert_eq!(extract_block(&fresh, BLOCK_BEGIN, BLOCK_END), Some(block));

        let own = "# Glossary\n\n- `spike` — a throwaway branch.\n";
        let appended = spliced(Some(own), block);
        assert!(appended.starts_with(own));
        assert_eq!(
            extract_block(&appended, BLOCK_BEGIN, BLOCK_END),
            Some(block)
        );

        let stale = appended.replace("full-implement", "do-everything");
        let refreshed = spliced(Some(&stale), block);
        assert_eq!(
            extract_block(&refreshed, BLOCK_BEGIN, BLOCK_END),
            Some(block)
        );
        assert_eq!(
            refreshed.matches("BEGIN release-kit").count(),
            1,
            "a re-splice must replace, not accumulate"
        );
    }

    /// Every line the target wrote below the end marker survives a
    /// re-splice byte for byte: the block owns its marked lines and the
    /// document belongs to the target.
    #[test]
    fn the_glossary_leaves_the_targets_region_alone() {
        let owned = glossary_block();
        let block = owned.as_str();
        let below = "\n## Our own terms\n\n- `spike` — a throwaway branch, never merged.\n";
        let landed = format!("{block}\n{below}");

        let refreshed = spliced(Some(&landed), block);
        assert!(
            refreshed.ends_with(below),
            "the target's own region changed: {refreshed}"
        );
        assert_eq!(
            extract_block(&refreshed, BLOCK_BEGIN, BLOCK_END),
            Some(block)
        );
    }

    /// Appending keeps the document whole: trailing spaces, blank lines,
    /// and a missing final newline are the target's bytes, and a block
    /// that owns its marked lines alone rewrites none of them.
    #[test]
    fn an_append_rewrites_no_byte_the_target_wrote() {
        let owned = glossary_block();
        let block = owned.as_str();
        for own in [
            "# Glossary\n\n- `spike` — throwaway.   \n\n\n",
            "# Glossary\n\n- `spike` — throwaway.",
            "# Glossary\r\n\r\n- `spike` — throwaway.\r\n",
        ] {
            let appended = spliced(Some(own), block);
            assert!(
                appended.starts_with(own),
                "the target's bytes changed: {appended:?}"
            );
            assert_eq!(
                extract_block(&appended, BLOCK_BEGIN, BLOCK_END),
                Some(block),
                "{appended:?}"
            );
            let marker = appended.find(BLOCK_BEGIN).expect("the block landed");
            assert!(
                appended[..marker].ends_with('\n'),
                "the block must open its own line: {appended:?}"
            );
        }
    }

    /// A document the target wrote is bytes, not text. A splice that
    /// decoded it would replace an invalid sequence with U+FFFD and
    /// rewrite a byte outside the markers, which the rule forbids.
    #[test]
    fn a_splice_decodes_no_byte_the_target_wrote() {
        let owned = glossary_block();
        let block = owned.as_str();

        // Appending: the invalid byte sits in the target's own document.
        let own = b"# Glossary\n\ncaf\xe9\n";
        let appended = splice_marked_block(Some(own), block);
        assert!(
            appended.starts_with(own),
            "the target's bytes changed: {appended:?}"
        );
        assert!(!appended.contains(&0xEF), "a replacement character landed");

        // Replacing: the invalid byte sits below the end marker.
        let mut landed = Vec::new();
        landed.extend_from_slice(block.replace("full-implement", "do-everything").as_bytes());
        landed.extend_from_slice(b"\n\ncaf\xe9\n");
        let refreshed = splice_marked_block(Some(&landed), block);
        assert!(
            refreshed.ends_with(b"\n\ncaf\xe9\n"),
            "the target's region below the markers changed: {refreshed:?}"
        );
        assert!(refreshed.starts_with(block.as_bytes()), "{refreshed:?}");
    }

    /// The glossary carries no parameter, so the same bytes land in
    /// every target: no token survives it and no mode changes it.
    #[test]
    fn the_glossary_block_carries_no_parameter() {
        let block = glossary_block();
        assert!(block.starts_with(BLOCK_BEGIN), "{block}");
        assert!(block.ends_with(BLOCK_END), "{block}");
        assert!(!block.contains("RK_"), "a token survived: {block}");
        assert!(!block.contains("OWNER"), "an owner token survived: {block}");
        for term in [
            "implement-and-request",
            "implement-and-merge",
            "full-implement",
        ] {
            assert!(block.contains(term), "{term} is missing from {block}");
        }
        assert!(
            routing_block(true).contains(GLOSSARY_DESTINATION),
            "the routing block must name the destination it indexes"
        );
        assert!(
            !routing_block(false).contains(GLOSSARY_DESTINATION),
            "a target without the workflow guards lands no glossary to route to"
        );
    }

    #[test]
    fn the_block_splices_into_every_agents_shape() {
        let owned = routing_block(false);
        let block = owned.as_str();
        let fresh = spliced(None, block);
        assert_eq!(fresh, format!("{block}\n"));
        assert_eq!(extract_block(&fresh, BLOCK_BEGIN, BLOCK_END), Some(block));

        let appended = spliced(Some("# My project\n\nOwn rules.\n"), block);
        assert!(appended.starts_with("# My project\n\nOwn rules.\n\n<!-- BEGIN release-kit -->"));
        assert_eq!(
            extract_block(&appended, BLOCK_BEGIN, BLOCK_END),
            Some(block)
        );

        let stale = appended.replace("Never author a tag", "Do author a tag");
        let refreshed = spliced(Some(&stale), block);
        assert_eq!(
            extract_block(&refreshed, BLOCK_BEGIN, BLOCK_END),
            Some(block)
        );
        assert!(refreshed.starts_with("# My project"));
        assert_eq!(
            refreshed.matches("BEGIN release-kit").count(),
            1,
            "a re-splice must replace, not accumulate"
        );
    }

    /// The hook block lands under `repos:` in every honest shape and
    /// refuses the one dishonest shape by name.
    #[test]
    fn the_hook_block_splices_under_repos() {
        let owned = hooks_block(CheckoutMode::MainWorktree);
        let block = owned.as_str();
        let fresh =
            splice_hooks_block(None, block, Integration::Forge).expect("a fresh file splices");
        assert!(fresh.starts_with(&format!("{HOOK_TYPES_LINE}\n")));
        // Under local integration a fresh file also arms the gate's stage,
        // so a plain install of the hook manager installs the hook that
        // rk integrate asks git to run.
        let local =
            splice_hooks_block(None, block, Integration::Local).expect("a fresh file splices");
        assert!(local.starts_with(&format!("{LOCAL_HOOK_TYPES_LINE}\n")));
        assert!(LOCAL_HOOK_TYPES_LINE.ends_with("pre-push, pre-merge-commit]"));
        assert!(!HOOK_TYPES_LINE.contains("pre-merge-commit"));
        assert!(fresh.contains("\nrepos:\n# BEGIN release-kit\n"));
        assert_eq!(extract_block(&fresh, HOOKS_BEGIN, HOOKS_END), Some(block));

        let own =
            "repos:\n  - repo: https://example.com/own\n    rev: v1\n    hooks:\n      - id: own\n";
        let spliced = splice_hooks_block(Some(own), block, Integration::Forge)
            .expect("an unmarked file splices");
        assert!(spliced.starts_with("repos:\n# BEGIN release-kit\n"));
        assert!(spliced.contains("- id: own"), "the target's hooks survive");
        assert!(
            !spliced.contains(HOOK_TYPES_LINE),
            "an existing file's top level is the skills' duty, not the splice's"
        );

        let stale = spliced.replace("--force-scope", "--no-scope");
        let refreshed = splice_hooks_block(Some(&stale), block, Integration::Forge)
            .expect("a marked file re-splices");
        assert_eq!(
            extract_block(&refreshed, HOOKS_BEGIN, HOOKS_END),
            Some(block)
        );
        assert_eq!(refreshed.matches(HOOKS_BEGIN).count(), 1);

        let err = splice_hooks_block(
            Some("minimum_pre_commit_version: '3.2.0'\n"),
            block,
            Integration::Forge,
        )
        .expect_err("no repos: line refuses");
        assert!(err.contains("repos:"), "{err}");

        // The hooks between the markers execute, so ownership is exactly
        // one well-formed block: a duplicate or an unmatched marker
        // refuses rather than leaving a stale block active.
        let doubled = format!("repos:\n{block}\n{block}\n");
        let err = splice_hooks_block(Some(&doubled), block, Integration::Forge)
            .expect_err("a second block refuses");
        assert!(err.contains("one block"), "{err}");
        let unmatched = "repos:\n# BEGIN release-kit\n  - repo: local\n";
        let err = splice_hooks_block(Some(unmatched), block, Integration::Forge)
            .expect_err("an unmatched marker refuses");
        assert!(err.contains("unmatched"), "{err}");
    }

    /// Both modes of both blocks: the guard entry exists exactly in the
    /// worktree mode, one orientation line differs in the
    /// routing block, the rest is byte-identical, no mode token survives
    /// substitution, and the rendered grammar is [`BRANCH_GRAMMAR`], the
    /// one owner.
    #[test]
    fn the_blocks_render_per_mode_and_carry_the_one_grammar() {
        let worktree_hooks = hooks_block(CheckoutMode::LinkedWorktree);
        let branches_hooks = hooks_block(CheckoutMode::MainWorktree);
        assert!(worktree_hooks.contains("- id: rk-worktree-location"));
        assert!(!branches_hooks.contains("rk-worktree-location"));
        for block in [&worktree_hooks, &branches_hooks] {
            assert!(block.contains(BRANCH_GRAMMAR), "the grammar has one owner");
            for token in [
                "RK_BRANCH_GRAMMAR",
                "RK_CI_NOTE",
                "RK_WORKTREE_GUARD",
                "RK_TRUNK_COMMIT_GUARD",
                "RK_TRUNK_PUSH_GUARD",
            ] {
                assert!(!block.contains(token), "{token} survived: {block}");
            }
        }
        // A hook entry renders as a YAML plain scalar, where a colon
        // followed by a space ends the scalar and breaks the whole file
        // — the defect dogfood caught in the guard's refusal messages —
        // so no entry value may carry one.
        for block in [&worktree_hooks, &branches_hooks] {
            for line in block.lines() {
                if let Some(value) = line.trim_start().strip_prefix("entry: ") {
                    assert!(
                        !value.contains(": "),
                        "an entry value breaks the YAML plain scalar: {line}"
                    );
                }
            }
        }
        let guard_line = worktree_hooks
            .lines()
            .position(|line| line.contains("id: rk-worktree-location"))
            .expect("the guard entry exists");
        let name_line = worktree_hooks
            .lines()
            .position(|line| line.contains("id: rk-branch-name"))
            .expect("the name hook exists");
        assert!(
            guard_line > name_line,
            "the guard lands directly after rk-branch-name"
        );
    }

    /// The routing block carries what the release process needs in every
    /// capability state, and the workflow guards add only their two
    /// fragments: the glossary route and the commit policy. No state carries a line that tells the project
    /// how to integrate, start work, or lay out its working copies, except
    /// the one line on folding a correction, which every state carries.
    #[test]
    fn the_routing_block_adds_only_the_policy_lines_under_the_guards() {
        let guarded = routing_block(true);
        let plain = routing_block(false);
        for block in [&guarded, &plain] {
            for token in ["RK_GLOSSARY_ROUTE", "RK_COMMIT_POLICY"] {
                assert!(!block.contains(token), "{token} survived: {block}");
            }
            for kept in [
                "runs the release-kit convention",
                "MUST be a scoped Conventional Commit",
                "It is good practice to fold a correction",
                "Never author a tag",
                "Run `rk status` before changing",
                "`rk method --list`",
            ] {
                assert!(block.contains(kept), "{kept}: {block}");
            }
            for gone in [
                "`rk integrate <branch>`",
                "squash-merged pull request",
                "`rk issue start <issue>`",
                "`rk worktree add <branch>`",
                "Branches are worked in the main checkout",
            ] {
                assert!(!block.contains(gone), "{gone}: {block}");
            }
        }
        assert!(!guarded.contains("guides and never drives"), "{guarded}");
        assert!(guarded.contains("`GLOSSARY.md`"), "{guarded}");
        assert!(guarded.contains("Every commit follows the same scoped convention"));
        assert!(!plain.contains("`GLOSSARY.md`"), "{plain}");
        assert!(!plain.contains("Every commit follows"), "{plain}");
        // The guards insert lines and change none: the plain block is the
        // guarded one with the fragments taken out.
        let mut guarded_lines = guarded.lines();
        for line in plain.lines() {
            assert!(
                guarded_lines.any(|other| other == line),
                "the guards changed a line the plain block carries: {line}"
            );
        }
    }

    /// Every word that names a release reason, matched whole: the routing
    /// block, the glossary, and the hook block of a release-less target
    /// carry none of them.
    fn release_words(text: &str) -> Vec<String> {
        text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
            .filter(|word| {
                matches!(
                    *word,
                    "version" | "versions" | "changelog" | "changelogs" | "tag" | "tags"
                )
            })
            .map(str::to_owned)
            .collect()
    }

    /// One block shape on the axes the routing block and the glossary read.
    fn shape(
        workflow_guards: bool,
        release: bool,
        merge_form: crate::landing::MergeForm,
    ) -> projection::BlockShape {
        projection::BlockShape {
            checkout_mode: CheckoutMode::LinkedWorktree,
            integration: Integration::Local,
            merge_form,
            workflow_guards,
            release,
        }
    }

    /// The most lines the routing block takes in a target's `AGENTS.md`,
    /// markers included. The documentation gate of spec-driven-docs fails
    /// a managed block over this size, whatever tool wrote it.
    const ROUTING_BLOCK_MAX_LINES: usize = 20;

    /// Every shape the routing block renders from, across every axis that
    /// `BlockShape` carries, fits in the size a managed block can take.
    ///
    /// SATISFIES landing:the-routing-block-states-no-agent-policy
    #[test]
    fn routing_block_fits_the_managed_block_size_in_every_shape() {
        use crate::landing::MergeForm;
        for checkout_mode in [CheckoutMode::LinkedWorktree, CheckoutMode::MainWorktree] {
            for integration in [Integration::Local, Integration::Forge] {
                for merge_form in [MergeForm::Squash, MergeForm::Rebase] {
                    for workflow_guards in [true, false] {
                        for release in [true, false] {
                            let shape = projection::BlockShape {
                                checkout_mode,
                                integration,
                                merge_form,
                                workflow_guards,
                                release,
                            };
                            let block = projection::routing_block_of(&shape)
                                .expect("the binary embeds the block");
                            let at = format!(
                                "{checkout_mode:?} {integration:?} {merge_form:?} \
                                 guards {workflow_guards} release {release}"
                            );
                            assert!(block.starts_with(projection::BLOCK_BEGIN), "{at}");
                            assert!(block.ends_with(projection::BLOCK_END), "{at}");
                            let lines = block.lines().count();
                            assert!(
                                lines <= ROUTING_BLOCK_MAX_LINES,
                                "{at}: {lines} lines over {ROUTING_BLOCK_MAX_LINES}: {block}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// The routing block of a release-less target is the workflow variant:
    /// no `## Releases` heading, no version, changelog, or tag reason, a
    /// scope preferred rather than required, and the two workflow terms. A
    /// release-bearing target keeps every line it carried, and the message
    /// source line names the target's own merge form.
    ///
    /// SATISFIES landing:the-routing-block-states-no-agent-policy
    /// SATISFIES project-profile:a-release-less-landing-carries-no-release-text
    #[test]
    fn workflow_only_routing_block_carries_no_release_text() {
        use crate::landing::MergeForm;
        for form in [MergeForm::Squash, MergeForm::Rebase] {
            for guards in [true, false] {
                let workflow = projection::routing_block_of(&shape(guards, false, form))
                    .expect("the binary embeds the block");
                let at = format!("{form:?} guards {guards}");
                assert!(!workflow.contains("## Releases"), "{at}: {workflow}");
                assert!(workflow.contains("## Workflow"), "{at}: {workflow}");
                assert_eq!(release_words(&workflow), Vec::<String>::new(), "{at}");
                assert!(!workflow.contains("rk method recovery"), "{at}");
                for token in [
                    "RK_GLOSSARY_ROUTE",
                    "RK_COMMIT_POLICY",
                    "RK_COMMIT_SOURCE",
                    "RK_COMMIT_SCOPE",
                ] {
                    assert!(!workflow.contains(token), "{at}: {token} survived");
                }
                assert!(
                    workflow.contains("MUST be a Conventional Commit"),
                    "{at}: {workflow}"
                );
                if guards {
                    for kept in [
                        "`implement-and-request` and `implement-and-merge`",
                        "A scope is preferred and not required.",
                        "names no internal planning artifact and carries no agent attribution",
                    ] {
                        assert!(workflow.contains(kept), "{at}: {kept}: {workflow}");
                    }
                    assert!(!workflow.contains("full-implement"), "{at}: {workflow}");
                    assert!(!workflow.contains("guides and never drives"), "{at}");
                    assert!(!workflow.contains("requires a scope"), "{at}: {workflow}");
                }
                let releasing = projection::routing_block_of(&shape(guards, true, form))
                    .expect("the binary embeds the block");
                assert!(releasing.contains("## Releases"), "{at}");
                assert!(releasing.contains("Never author a tag"), "{at}");
                if guards {
                    assert!(releasing.contains("requires a scope on every one"), "{at}");
                    assert_eq!(
                        releasing.contains("The request's title becomes that commit's message"),
                        form == MergeForm::Squash,
                        "{at}: the title is the message under squash alone"
                    );
                    assert_eq!(
                        releasing.contains(
                            "Every commit of a branch reaches the trunk with its own message"
                        ),
                        form == MergeForm::Rebase,
                        "{at}"
                    );
                }
            }
        }
        // The release-bearing squash block is the block every target
        // already carries, byte for byte.
        assert_eq!(
            projection::routing_block_of(&shape(true, true, MergeForm::Squash))
                .expect("the binary embeds the block"),
            routing_block(true)
        );
    }

    /// The glossary of a release-less target names no release term: the
    /// two workflow terms stand, and the term that ends in a release does
    /// not.
    ///
    /// SATISFIES project-profile:a-release-less-landing-carries-no-release-text
    #[test]
    fn workflow_only_glossary_carries_no_release_term() {
        let workflow =
            projection::glossary_block_of(&shape(true, false, crate::landing::MergeForm::Squash))
                .expect("the binary embeds the block");
        assert!(workflow.contains("`implement-and-request`"), "{workflow}");
        assert!(workflow.contains("`implement-and-merge`"), "{workflow}");
        assert!(!workflow.contains("full-implement"), "{workflow}");
        assert!(!workflow.contains("authorizes"), "{workflow}");
        assert!(
            !glossary_block().contains("authorizes"),
            "the release glossary too"
        );
        assert!(!workflow.contains("operator"), "{workflow}");
        assert!(!workflow.contains("release,"), "{workflow}");
        assert!(!workflow.contains("before the release"), "{workflow}");
        assert_eq!(release_words(&workflow), Vec::<String>::new());
        assert!(workflow.starts_with(BLOCK_BEGIN), "{workflow}");
        assert!(workflow.ends_with(BLOCK_END), "{workflow}");
        assert_eq!(
            projection::glossary_block_of(&shape(true, true, crate::landing::MergeForm::Squash))
                .expect("the binary embeds the block"),
            glossary_block()
        );
    }

    /// The hook block of a release-less target carries no tag guard, and
    /// its commit hook accepts a header with no scope; a release-bearing
    /// block keeps both, byte for byte as before.
    ///
    /// SATISFIES landing:a-landed-hook-serves-the-release-convention-alone
    #[test]
    fn workflow_only_hook_block_drops_the_tag_guard_and_the_forced_scope() {
        let authored = projection::embedded_block(projection::PRE_COMMIT_MESSAGE_GUARDS)
            .expect("the binary embeds the block");
        assert_eq!(
            authored.matches(projection::FORCE_SCOPE_ARG).count(),
            1,
            "the authored commit hook carries the argument the renderer drops: {authored}"
        );
        for (mode, integration) in MODE_PAIRS {
            for guards in [true, false] {
                let at = format!("{mode:?} {integration:?} guards {guards}");
                let release_less = projection::hooks_block_of(&projection::BlockShape {
                    checkout_mode: mode,
                    integration,
                    merge_form: crate::landing::MergeForm::Squash,
                    workflow_guards: guards,
                    release: false,
                })
                .expect("the binary embeds the block");
                assert!(!release_less.contains("rk-no-hand-authored-tag"), "{at}");
                assert!(!release_less.contains("--force-scope"), "{at}");
                assert!(release_less.contains("- id: rk-status-check"), "{at}");
                assert!(!release_less.contains("RK_TAG_GUARD"), "{at}");
                assert!(!release_less.contains("RK_STATUS_RELEASE_FILES"), "{at}");
                assert!(!release_less.contains("release-plz"), "{at}");
                assert!(
                    release_less.contains("\\.pre-commit-config\\.yaml$)'"),
                    "{at}: {release_less}"
                );
                assert_eq!(release_words(&release_less), Vec::<String>::new(), "{at}");
                if guards {
                    assert!(
                        release_less.contains(
                            "- id: conventional-pre-commit\n        stages: [commit-msg]\n  - repo: local\n"
                        ),
                        "{at}: the hook takes no argument: {release_less}"
                    );
                }
                let releasing = if guards {
                    hooks_block_for(mode, integration)
                } else {
                    unguarded_hooks_block(mode, integration)
                };
                assert!(releasing.contains("- id: rk-no-hand-authored-tag"), "{at}");
                assert!(
                    releasing.contains(r"\.pre-commit-config\.yaml$|release-plz\.toml$|dist-workspace\.toml$|cliff\.toml$|VERSION$)'"),
                    "{at}: the release-bearing pattern names the release files a landing writes: {releasing}"
                );
                assert_eq!(
                    releasing.contains("        args: [--force-scope]\n"),
                    guards,
                    "{at}"
                );
                for block in [&release_less, &releasing] {
                    assert!(
                        !block.contains("--strict"),
                        "{at}: --strict refuses the subject of a fixup commit: {block}"
                    );
                }
            }
        }
    }

    /// Without the workflow guards, the hook block carries the two hooks
    /// the release process needs and nothing that shapes how the project
    /// works, under either integration mode and either checkout mode.
    #[test]
    fn the_hook_block_without_the_guards_keeps_the_release_hooks_alone() {
        for mode in [CheckoutMode::LinkedWorktree, CheckoutMode::MainWorktree] {
            for integration in [Integration::Forge, Integration::Local] {
                let block = unguarded_hooks_block(mode, integration);
                for kept in ["- id: rk-no-hand-authored-tag", "- id: rk-status-check"] {
                    assert!(block.contains(kept), "{kept}: {block}");
                }
                for gone in [
                    "conventional-pre-commit",
                    "rk-message",
                    "rk-branch-name",
                    "rk-worktree-location",
                    "rk-no-push-to-trunk",
                    "no-commit-to-branch",
                ] {
                    assert!(!block.contains(gone), "{gone}: {block}");
                }
                assert!(block.contains("--no-group local-only"), "{block}");
                assert!(!block.contains("\n        groups:"), "{block}");
                for token in [
                    "RK_MESSAGE_GUARDS",
                    "RK_BRANCH_NAME_GUARD",
                    "RK_WORKTREE_GUARD",
                    "RK_TRUNK_COMMIT_GUARD",
                    "RK_TRUNK_PUSH_GUARD",
                    "RK_CI_NOTE",
                ] {
                    assert!(!block.contains(token), "{token} survived: {block}");
                }
                assert_eq!(
                    block.contains("pre-merge-commit hook through git"),
                    integration == Integration::Local,
                    "{block}"
                );
                for gone in [
                    "--hook-stage manual",
                    "prek or pre-commit",
                    "where prek is not",
                ] {
                    assert!(!block.contains(gone), "{gone}: {block}");
                }
            }
        }
    }

    /// The integration axis decides exactly which trunk guards render,
    /// and it decides nothing about the checkout axis.
    ///
    /// Both columns refuse a hand commit on the trunk. The forge column
    /// also refuses every trunk push, because a request is the one way in.
    /// The local column refuses the commit at the pre-commit stage alone,
    /// and guards the push the operator makes after `rk integrate` against
    /// a rewrite and a merge commit, because `rk integrate` moves the trunk
    /// with no commit hook. The location guard is integration-blind in
    /// both directions, which is the claim the two axes being orthogonal
    /// rests on.
    ///
    /// SATISFIES maintenance:local-integration-guards-the-trunk
    #[test]
    fn the_integration_mode_decides_which_trunk_guards_render() {
        for mode in [CheckoutMode::LinkedWorktree, CheckoutMode::MainWorktree] {
            let forge = hooks_block_for(mode, Integration::Forge);
            let local = hooks_block_for(mode, Integration::Local);
            assert!(forge.contains("- id: no-commit-to-branch"), "{forge}");
            assert!(forge.contains("- id: rk-no-push-to-trunk"), "{forge}");
            assert!(!forge.contains("rk-no-force-push-to-trunk"), "{forge}");
            assert!(!forge.contains("rk-no-merge-commit-to-trunk"), "{forge}");
            assert!(local.contains("- id: no-commit-to-branch"), "{local}");
            assert!(
                local.contains("args: [--branch, RK_TRUNK_BRANCH]\n        stages: [pre-commit]"),
                "the local trunk guard runs at the pre-commit stage alone: {local}"
            );
            assert!(local.contains("- id: rk-no-force-push-to-trunk"), "{local}");
            assert!(
                local.contains("- id: rk-no-merge-commit-to-trunk"),
                "{local}"
            );
            assert!(!local.contains("rk-no-push-to-trunk"), "{local}");
            // Everything the integration axis does not own is unchanged.
            for kept in [
                "- id: conventional-pre-commit",
                "- id: rk-message",
                "- id: rk-branch-name",
                "- id: rk-no-hand-authored-tag",
                "- id: rk-status-check",
            ] {
                assert!(forge.contains(kept), "{kept}: {forge}");
                assert!(local.contains(kept), "{kept}: {local}");
            }
            // The checkout axis still decides the location guard, and the
            // integration axis touches it in neither direction.
            let located = mode == CheckoutMode::LinkedWorktree;
            assert_eq!(forge.contains("- id: rk-worktree-location"), located);
            assert_eq!(local.contains("- id: rk-worktree-location"), located);
            // Both integration modes teach the install line, with the
            // project's own hook manager, for every stage the hooks and the
            // integration gate run at.
            for block in [&forge, &local] {
                assert!(
                    block.contains(
                        "# prek install --hook-type pre-commit --hook-type commit-msg --hook-type pre-push --hook-type pre-merge-commit"
                    ),
                    "{block}"
                );
                assert!(
                    block.contains("with\n# the hook manager this project uses, for example:"),
                    "{block}"
                );
            }
            // Only local integration names the pre-integrate contract: the
            // clone's pre-merge-commit hook, run through git.
            assert!(
                local.contains("rk integrate runs this clone's pre-merge-commit hook through git"),
                "{local}"
            );
            assert!(local.contains("a root .prekignore"), "{local}");
            assert!(
                !forge.contains("pre-merge-commit hook through git"),
                "{forge}"
            );
            for block in [&forge, &local] {
                for gone in [
                    "--hook-stage manual",
                    "prek or pre-commit",
                    "pre-commit run",
                ] {
                    assert!(!block.contains(gone), "{gone}: {block}");
                }
            }
            for token in ["RK_TRUNK_COMMIT_GUARD", "RK_TRUNK_PUSH_GUARD", "RK_CI_NOTE"] {
                assert!(!local.contains(token), "{token} survived: {local}");
                assert!(!forge.contains(token), "{token} survived: {forge}");
            }
        }
        // The hooks that a CI checkout meets as refusals carry the
        // local-only group: the trunk guard under either integration
        // mode, and the location guard in the worktree mode.
        for integration in [Integration::Forge, Integration::Local] {
            let worktree = hooks_block_for(CheckoutMode::LinkedWorktree, integration);
            assert_eq!(
                grouped_hooks(&worktree),
                ["no-commit-to-branch", "rk-worktree-location"],
                "{worktree}"
            );
            let branches = hooks_block_for(CheckoutMode::MainWorktree, integration);
            assert_eq!(
                grouped_hooks(&branches),
                ["no-commit-to-branch"],
                "{branches}"
            );
        }
    }

    /// The id of every hook in a rendered block that carries
    /// `groups: [local-only]`, in block order.
    fn grouped_hooks(block: &str) -> Vec<String> {
        let mut grouped = Vec::new();
        let mut current = None;
        for line in block.lines() {
            let line = line.trim_start();
            if let Some(id) = line.strip_prefix("- id: ") {
                current = Some(id.to_owned());
            } else if line == "groups: [local-only]" {
                grouped.extend(current.take());
            }
        }
        grouped
    }

    /// Every shape of the hook block teaches the group filter, never a
    /// `SKIP` value: CI runs each stage with the local-only group left
    /// out and runs the ci-only group at the manual stage, and the
    /// project marks its own hooks with the same groups. Each grouped
    /// hook states its reason in the comment above it.
    ///
    /// SATISFIES git:a-check-declares-where-it-runs
    #[test]
    fn a_landed_ci_note_teaches_the_group_filter_and_never_skip() {
        for mode in [CheckoutMode::LinkedWorktree, CheckoutMode::MainWorktree] {
            for integration in [Integration::Forge, Integration::Local] {
                for block in [
                    hooks_block_for(mode, integration),
                    unguarded_hooks_block(mode, integration),
                ] {
                    assert!(!block.contains("SKIP="), "{block}");
                    for step in [
                        "#   prek run --all-files --stage pre-commit --no-group local-only\n",
                        "#   prek run --all-files --stage pre-push --no-group local-only\n",
                        "#   prek run --all-files --stage manual --group ci-only\n",
                    ] {
                        assert!(block.contains(step), "{step}: {block}");
                    }
                    assert!(
                        block.contains("Mark each hook of this project the same way."),
                        "{block}"
                    );
                    let lines: Vec<&str> = block.lines().collect();
                    for (at, line) in lines.iter().enumerate() {
                        if line.trim_start() != "groups: [local-only]" {
                            continue;
                        }
                        let id = lines[..at]
                            .iter()
                            .rposition(|line| line.trim_start().starts_with("- id: "))
                            .expect("a group belongs to a hook");
                        let reason = lines[..id]
                            .iter()
                            .rev()
                            .take_while(|line| line.trim_start().starts_with('#'))
                            .any(|line| line.trim_start().starts_with("# local-only: "));
                        assert!(reason, "no reason above {}: {block}", lines[id]);
                    }
                }
            }
        }
    }

    /// The pre-integrate note teaches the stage assignment and the scope
    /// assignment together, because a check assigned a stage and no scope
    /// is still unclassified.
    ///
    /// SATISFIES git:a-check-declares-where-it-runs
    #[test]
    fn a_landed_integrate_note_names_both_axes() {
        for mode in [CheckoutMode::LinkedWorktree, CheckoutMode::MainWorktree] {
            let local = hooks_block_for(mode, Integration::Local);
            assert!(
                local.contains("Tag pre-merge-commit on every check that must pass"),
                "{local}"
            );
            assert!(
                local.contains("continuous integration invoke the same checks"),
                "{local}"
            );
            assert!(
                local.contains("guards one side alone"),
                "the note states the consequence: {local}"
            );
            // The note belongs to the mode that has a pre-integrate gate.
            let forge = hooks_block_for(mode, Integration::Forge);
            assert!(!forge.contains("Tag pre-merge-commit"), "{forge}");
        }
    }

    /// One definition of an ill-formed hook file, for every reader: the
    /// One definition of an ill-formed hook file, for every reader: the
    /// well-formed shapes pass and each ambiguous shape names a defect.
    #[test]
    fn the_hook_marker_defects_are_named() {
        use super::hooks_marker_defect;
        let owned = hooks_block(CheckoutMode::MainWorktree);
        let block = owned.as_str();
        assert_eq!(hooks_marker_defect(""), None);
        assert_eq!(hooks_marker_defect(&format!("repos:\n{block}\n")), None);
        for (case, text) in [
            (
                "a second begin",
                format!("repos:\n{block}\n# BEGIN release-kit\n"),
            ),
            (
                "a second end",
                format!("repos:\n{block}\n# END release-kit\n"),
            ),
            (
                "an unpaired begin",
                "repos:\n# BEGIN release-kit\n".to_owned(),
            ),
            ("an unpaired end", "repos:\n# END release-kit\n".to_owned()),
            (
                "an end before its begin",
                "repos:\n# END release-kit\n# BEGIN release-kit\n".to_owned(),
            ),
        ] {
            assert!(
                hooks_marker_defect(&text).is_some(),
                "{case} must be a defect"
            );
        }
    }
}
