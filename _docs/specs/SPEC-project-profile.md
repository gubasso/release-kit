# Project Profile Specification

<!--TOC-->

- [Purpose](#purpose)
- [Requirements](#requirements)
  - [`project-profile:the-target-configuration-is-typed-by-domain` — The target configuration is typed by domain](#project-profilethe-target-configuration-is-typed-by-domain--the-target-configuration-is-typed-by-domain)
  - [`project-profile:the-profile-is-typed-and-the-forge-is-optional` — The profile is typed and the forge is optional](#project-profilethe-profile-is-typed-and-the-forge-is-optional--the-profile-is-typed-and-the-forge-is-optional)
  - [`project-profile:release-intent-has-three-modes` — Release intent has three modes](#project-profilerelease-intent-has-three-modes--release-intent-has-three-modes)
  - [`project-profile:an-unknown-category-is-preserved` — An unknown category is preserved](#project-profilean-unknown-category-is-preserved--an-unknown-category-is-preserved)
  - [`project-profile:availability-belongs-to-a-capability-at-its-dimensions` — Availability belongs to a capability at its dimensions](#project-profileavailability-belongs-to-a-capability-at-its-dimensions--availability-belongs-to-a-capability-at-its-dimensions)
  - [`project-profile:a-capability-is-available-only-when-complete` — A capability is available only when complete](#project-profilea-capability-is-available-only-when-complete--a-capability-is-available-only-when-complete)
  - [`project-profile:the-workflow-rules-are-one-capability` — The workflow rules are one capability](#project-profilethe-workflow-rules-are-one-capability--the-workflow-rules-are-one-capability)
  - [`project-profile:every-field-resolves-by-one-precedence` — Every field resolves by one precedence](#project-profileevery-field-resolves-by-one-precedence--every-field-resolves-by-one-precedence)
  - [`project-profile:a-record-is-source-free` — A record is source-free](#project-profilea-record-is-source-free--a-record-is-source-free)
  - [`project-profile:the-observation-proposes-a-release-mode` — The observation proposes a release mode](#project-profilethe-observation-proposes-a-release-mode--the-observation-proposes-a-release-mode)
  - [`project-profile:an-operation-refuses-only-what-it-requires` — An operation refuses only what it requires](#project-profilean-operation-refuses-only-what-it-requires--an-operation-refuses-only-what-it-requires)
  - [`project-profile:the-profile-command-writes-nothing` — The profile command writes nothing](#project-profilethe-profile-command-writes-nothing--the-profile-command-writes-nothing)
  - [`project-profile:the-workflow-only-preset-expands-to-recorded-answers` — The workflow-only preset expands to recorded answers](#project-profilethe-workflow-only-preset-expands-to-recorded-answers--the-workflow-only-preset-expands-to-recorded-answers)
  - [`project-profile:a-release-less-landing-carries-no-release-text` — A release-less landing carries no release text](#project-profilea-release-less-landing-carries-no-release-text--a-release-less-landing-carries-no-release-text)
  - [`project-profile:the-forge-gate-follows-the-merge-form` — The forge gate follows the merge form](#project-profilethe-forge-gate-follows-the-merge-form--the-forge-gate-follows-the-merge-form)
  - [`project-profile:a-schema-one-configuration-migrates-in-place` — A schema one configuration migrates in place](#project-profilea-schema-one-configuration-migrates-in-place--a-schema-one-configuration-migrates-in-place)
  - [`project-profile:a-destination-has-one-capability-owner` — A destination has one capability owner](#project-profilea-destination-has-one-capability-owner--a-destination-has-one-capability-owner)

<!--TOC-->

## Purpose

Rules governing the project profile and the capability selection derived from it: which technologies a target has, which forge hosts it if any, what its release intent is, which optional release-kit products it requests, and how every one of those answers resolves, records, and selects the destinations a landing writes. The committed file that carries the profile is bound by [the target configuration specification](./SPEC-target-config.md). The Git workflow beside it is bound by [the Git specification](./SPEC-git.md). What a landing does with the selected destinations is bound by [the landing specification](./SPEC-landing.md). A target configuration has several domains, and the project profile is one of them: it states what the project is, and nothing about how changes reach the trunk or which setup steps the project excludes.

## Requirements

### `project-profile:the-target-configuration-is-typed-by-domain` — The target configuration is typed by domain

The committed target configuration MUST carry each answer under the table of the domain that owns it: project identity under `[project]`, the profile under `[profile]` and `[profile.release]`, the Git workflow under `[git]`, the capability requests under `[capabilities]`, the security policy under `[security]`, the setup declaration under `[setup]`, and the protection policy under `[protection]`.

#### Scenario: A reader looks for where a topic branch opens

- GIVEN a schema 2 configuration
- WHEN the reader looks for the checkout mode
- THEN it stands under `[git]`, beside the trunk, and under no profile or landing table

Verify: `cargo nextest run -E 'test(the_landed_config_template_round_trips) or test(a_schema_1_config_migrates_into_its_domains)'`

### `project-profile:the-profile-is-typed-and-the-forge-is-optional` — The profile is typed and the forge is optional

The profile MUST carry zero or many technologies in `profile.technologies` and an optional forge in `profile.forge`, and a target with no forge MUST remain valid, with every forge-dependent capability reported as not applicable and every local capability still selected.

#### Scenario: A knowledge base with no forge lands

- GIVEN a Git repository with no version file and no origin remote
- WHEN `rk init --release-mode none --apply` runs
- THEN the local Git workflow guards land, the configuration records no forge and no technology, and `rk status --check` exits 0

Verify: `cargo nextest run -E 'test(a_target_with_no_technology_and_no_forge_lands_the_guards) or test(a_committed_empty_forge_outranks_the_record_and_the_remote) or test(a_committed_empty_forge_drops_every_forge_variant_from_the_guide)'`

### `project-profile:release-intent-has-three-modes` — Release intent has three modes

`profile.release.mode` MUST be one of `automatic`, `external`, and `none`. `automatic` MUST require a forge, a repository identity, a driver present in `profile.technologies`, and a style, and `external` and `none` MUST carry no driver, no style, and no line prefix. `external` names a release the target owns through a process release-kit does not drive, and it MUST route the operator to no bot-operate chapter. `profile.release.registry` names where the release publishes, `crates-io` or `none` for the `rust` driver and `pypi` or `none` for the `python` driver, and it MUST be refused, naming the key and the shape it needs, under any mode but `automatic`, any other driver, and the other driver's registry. An absent key MUST read as the driver's registry and leave the record and every landed byte as they were, so a target that never answered keeps its behavior. `none` MUST land a release pipeline that requests no registry credential, and for `rust` MUST seed `publish = false` with `git_only = true`. An automatic `python` release MUST refuse before any write where `[project] version` is dynamic or absent, or the root holds no `uv.lock`, naming a static version or `uv lock` as the remedy, because every version write runs `uv version`, which relocks. `profile.release.build` names what a bash release ships, `include` and `exclude`, two lists of gitignore-style patterns read as Cargo reads them. It names the `verify` command run in the unpacked archive, and the `apt` `packages` the release job installs before that command on either forge. It MUST be refused, naming the key and the shape it needs, under any mode but `automatic` and any driver but `bash`. An empty pattern, a pattern of more than one line, and an empty verify command MUST refuse by name. An absent key MUST read as every tracked file, no verify command, and `make`, and leave the record and every landed byte as they were. `profile.release.build.command` is retired, because `rk release build` packs the archive itself. A configuration or a record that still carries it MUST refuse before any write with one diagnostic, the same from `rk release request`, `rk release build`, `rk upgrade --apply`, and `rk status --check`. The diagnostic MUST name `include`, `exclude`, and `verify` as the replacement, and the guidance step that walks the change.

#### Scenario: A release-less profile carries a style

- GIVEN a configuration with `mode = "none"` and `style = "trunk"`
- WHEN the reader loads it
- THEN it refuses naming `profile.release.style` and the shape a `none` mode takes

Verify: `cargo nextest run -E 'test(every_invalid_release_state_names_its_key) or test(a_registry_answer_is_valid_only_for_an_automatic_rust_or_python_release) or test(a_python_landing_refuses_a_dynamic_version) or test(a_python_landing_refuses_a_missing_lock) or test(the_python_registry_answer_none_publishes_nothing) or test(an_absent_registry_answer_resolves_to_crates_io_and_moves_no_byte) or test(a_registry_less_seed_pairs_publish_off_with_git_only) or test(a_build_parameter_resolves_by_precedence_and_renders) or test(a_build_parameter_refuses_a_driver_that_is_not_bash) or test(a_record_without_build_parameters_keeps_its_defaults) or test(an_empty_verify_command_refuses_by_name) or test(a_build_declaration_is_valid_only_for_bash) or test(a_recorded_build_command_refuses_with_its_replacement) or test(only_the_bash_pipelines_carry_the_build_tokens) or test(the_build_packages_install_through_apt_on_both_forges)'`

### `project-profile:an-unknown-category-is-preserved` — An unknown category is preserved

A technology or forge name the catalog does not know MUST be preserved through resolution, the configuration, and the record, provided it matches `[a-z0-9][a-z0-9-]*` after lowercase normalization, and an unknown forge MUST have no adapter: local operations proceed, and a forge operation refuses only where the requested operation requires the adapter.

#### Scenario: A forge this release does not drive

- GIVEN `profile.forge = "codeberg"` and `mode = "none"`
- WHEN `rk init --apply`, `rk status`, and `rk upgrade --apply` run
- THEN the value survives all three, the local guards land, and the forge capabilities read as not applicable

Verify: `cargo nextest run -E 'test(an_unknown_forge_survives_init_status_and_upgrade)'`

### `project-profile:availability-belongs-to-a-capability-at-its-dimensions` — Availability belongs to a capability at its dimensions

The catalog MUST answer availability for one capability at its selected dimensions and never for a category alone, so `supply-chain.code-scanning` at `(rust, gitlab)` is available while the same capability at `(python, gitlab)` is unavailable, and every omission MUST carry one of `unavailable`, `unknown`, `not-applicable`, `not-requested`, and `withheld`.

#### Scenario: One capability at two drivers

- GIVEN two automatic GitLab profiles that ask for code scanning, one driven by `rust` and one by `python`
- WHEN the catalog selects for each
- THEN the `rust` profile selects code scanning, the `python` profile reports it unavailable, and both select the release automation

Verify: `cargo nextest run -E 'test(the_catalog_answers_availability_per_tuple)'`

### `project-profile:a-capability-is-available-only-when-complete` — A capability is available only when complete

A capability MUST be selected only where its whole contribution lands active, and where a target-owned file blocks the activation, the projection MUST land the safe prerequisite files, record the capability as withheld with its reason and the operator's one remaining edit, and refuse nothing on that account.

#### Scenario: A release-less GitLab project owns its pipeline

- GIVEN a forge-integrated GitLab target with `mode = "none"` and a `.gitlab-ci.yml` of its own
- WHEN `rk init --apply` runs
- THEN the title fragment lands, the root pipeline is withheld naming the `include` line the operator adds, the target's pipeline is untouched, and the landing succeeds

Verify: `cargo nextest run -E 'test(an_occupied_gitlab_root_pipeline_withholds_the_title_gate)'`

### `project-profile:the-workflow-rules-are-one-capability` — The workflow rules are one capability

The catalog MUST hold every landed rule that only shapes how a project works in one capability, `git.workflow-guards`, answered by `capabilities.workflow_guards`: the glossary route and the commit policy lines of the routing block, the glossary, the hooks `conventional-pre-commit`, `rk-message`, `rk-branch-name`, `rk-worktree-location`, `rk-no-push-to-trunk`, `no-commit-to-branch`, and the two pre-push trunk guards of local integration, and the setup steps `merge-cleanup` and `branch-reminder`. The always-selected `git.guards` MUST keep only what the release process needs: the routing lines, the scoped title of the trunk commit, the tag, generated-workflow, status, and secret rules, and the hooks `rk-no-hand-authored-tag` and `rk-status-check`, with one exception, the line on folding a correction, which lands in every project as `landing:the-routing-block-states-no-agent-policy` binds, less what `project-profile:a-release-less-landing-carries-no-release-text` leaves out under `release.mode = "none"`. A first landing with no answer MUST take the capability, in every release mode, and its report MUST name the flag that turns it off, because a run with no skill asks nobody. An adoption with no answer MUST record `false`, because it describes a target that already exists, and `rk profile` and `rk setup` MUST report the same for a target that `rk status` classifies as `adopt`. A recorded answer MUST outlive the default. `rk init`, `rk stage`, `rk profile`, and `rk upgrade` MUST read `--workflow-guards` as `on` or `off`, and the first three MUST read the flag with no value as `on`. A command that `rk init` prints MUST state the answer, so that its replay lands what the preview showed. The setup runs before a first landing, so `rk setup` MUST read the same key, and one `false` in the configuration leaves out the two steps and the landed files.

#### Scenario: A first landing gives no answer

- GIVEN a target with no record and no answer for the workflow guards
- WHEN `rk init --apply` runs
- THEN the glossary, the policy lines, and the workflow hooks land, the record states `true`, and the report names `rk upgrade --workflow-guards off`

#### Scenario: The project has its own rules

- GIVEN a target with no record whose configuration states `workflow_guards = false`
- WHEN `rk setup` previews and `rk init --apply` runs with no flag
- THEN `merge-cleanup` and `branch-reminder` report not applicable, the routing block and the hook block land with the release lines, the line on folding a correction, and the release hooks alone, no glossary lands, and the record states `false`

Verify: `cargo nextest run -E 'test(a_first_landing_takes_the_workflow_guards_by_default) or test(a_first_landing_answered_off_lands_none_of_the_workflow_guards) or test(an_off_answer_survives_the_printed_command) or test(a_stage_carries_the_answer_for_the_workflow_guards) or test(one_configured_answer_reaches_the_setup_and_the_first_landing) or test(an_upgrade_keeps_a_recorded_off_answer) or test(an_adoption_without_an_answer_records_no_workflow_guards) or test(the_workflow_guards_are_selected_only_when_requested) or test(the_workflow_guards_land_only_where_requested)'`

### `project-profile:every-field-resolves-by-one-precedence` — Every field resolves by one precedence

Every profile, Git workflow, and capability field MUST resolve by one precedence: an invocation flag, then the committed configuration, then a compatible record, then observation, then a compiled default where the field has one. The observation of the forge and the repository MUST read the configured URL of `origin`, never the URL that a `url.<base>.insteadOf` rewrite produces, because a rewrite is a transport route and the configured URL names the project. A repeatable flag MUST replace the declared list whole, a duplicate entry MUST refuse, and every wire list MUST sort.

#### Scenario: A flag names two technologies over a configured one

- GIVEN a configuration naming `rust` alone
- WHEN `rk init --technology python --technology rust` previews
- THEN the resolved list is `python, rust`, sorted, and `--technology rust --technology rust` refuses naming the duplicate

Verify: `cargo nextest run -E 'test(a_repeatable_technology_flag_replaces_the_list_whole) or test(detection_reads_the_configured_remote_through_an_insteadof_rewrite)'`

### `project-profile:a-record-is-source-free` — A record is source-free

The configuration and the landing record MUST carry resolved values alone and no runtime precedence source, and the release style MUST have one owner in the record, `profile.release.style`.

#### Scenario: A record is read back

- GIVEN a landed target
- WHEN its record is parsed
- THEN no field names a flag, a configuration, or an observation as the value's source, and the style appears once

Verify: `cargo nextest run -E 'test(runtime_sources_never_reach_the_config_or_the_record) or test(a_release_mode_flag_retires_the_configured_automatic_release)'`

### `project-profile:the-observation-proposes-a-release-mode` — The observation proposes a release mode

Where no flag and no configuration answer the release mode, the observation MUST propose `none` for zero release-bearing technologies, `automatic` with that driver for exactly one, and MUST report an ambiguity for more than one, which a preview reports and an apply refuses until explicit release flags answer it.

#### Scenario: A repository carries a crate and a Python package

- GIVEN a target with `Cargo.toml` and `pyproject.toml` and no configuration
- WHEN `rk init` previews and then applies
- THEN the preview names both drivers and the ambiguity, and the apply refuses until `--release-driver` answers it

Verify: `cargo nextest run -E 'test(the_observation_proposes_a_release_mode) or test(an_observed_release_survives_a_missing_forge_and_the_apply_names_the_choice)'`

### `project-profile:an-operation-refuses-only-what-it-requires` — An operation refuses only what it requires

A valid profile MAY request an unavailable capability, and an apply MUST refuse only where the selected release automation is unavailable, naming the dimensions and the available tuples, while an unavailable optional capability MUST be reported and omitted.

#### Scenario: A driver no binding carries asks for automation

- GIVEN a GitLab target driven by `go` with `mode = "automatic"`
- WHEN `rk init` previews and then applies
- THEN the preview reports the automation unknown with the bindings this release carries, and the apply refuses before any write

Verify: `cargo nextest run -E 'test(an_unknown_driver_reports_its_automation_and_apply_refuses) or test(a_binding_with_no_scanner_reports_the_capability_unavailable) or test(a_recorded_provider_the_pair_cannot_run_is_reported_and_omitted) or test(an_unavailable_provider_is_not_judged_on_its_licence)'`

### `project-profile:the-profile-command-writes-nothing` — The profile command writes nothing

`rk profile` MUST report every effective domain value with its runtime source, the unknown categories, the selected capabilities with their status, and the complete destinations the projection selects, and MUST write nothing and judge nothing.

#### Scenario: An agent asks what a landing would select

- GIVEN a target and any flag `rk init` takes
- WHEN `rk profile --json` runs
- THEN one `rk.profile/1` object reports the values, sources, capabilities, and destinations, and the tree is unchanged

Verify: `cargo nextest run -E 'test(profile_reports_values_sources_and_the_selection_and_writes_nothing) or test(the_profile_follow_up_command_runs_on_a_landed_target)'`

### `project-profile:the-workflow-only-preset-expands-to-recorded-answers` — The workflow-only preset expands to recorded answers

`rk init` and `rk upgrade` MUST accept `--workflow-only` as a preset that expands to `profile.release.mode = "none"`, `git.integration = "local"`, `git.checkout_mode = "linked-worktree"`, and `capabilities.workflow_guards = true`, MUST record those four answers and no key or record field that names the preset, and MUST refuse before any write an explicit flag that contradicts one of the four, naming the flag and the preset. A flag the preset does not set, such as `--merge-form`, MUST combine with it.

#### Scenario: A workflow-only landing on a GitLab remote

- GIVEN a Git repository whose remote names a GitLab project that `rk` does not reach
- WHEN `rk init --workflow-only --apply` runs
- THEN the configuration carries the four answers and no preset key, no `.gitlab-ci.yml`, no `.gitlab/` folder, no version file, and no changelog lands, and `rk status --check` exits 0

#### Scenario: A flag contradicts the preset

- GIVEN the same repository
- WHEN `rk init --workflow-only --integration forge` runs
- THEN it refuses naming `--integration` and `--workflow-only`, and nothing is written

Verify: `cargo nextest run -E 'test(workflow_only)'`

### `project-profile:a-release-less-landing-carries-no-release-text` — A release-less landing carries no release text

Under `profile.release.mode = "none"`, a landing MUST carry no file and no line whose reason is a version, a changelog, or a tag: the routing block MUST take its workflow variant, the glossary MUST carry no release term, and the hook `rk-no-hand-authored-tag` MUST NOT land. A commit scope MUST be preferred and not required there, so `rk integrate`, `rk message`, and the landed commit hooks MUST accept a header with no scope, because no changelog reads it, while every other release mode keeps the scope required.

#### Scenario: A workflow-only landing is read for release text

- GIVEN a target landed with `--workflow-only` on GitHub, on GitLab, and with no forge
- WHEN its landed files are read
- THEN no `## Releases` heading, no tag hook, and no line naming a version, a changelog, or a tag as a reason appears in any of them

#### Scenario: A header with no scope

- GIVEN the commit header `fix: drop the stale path` under `release.mode = "none"` and under an automatic release
- WHEN the landed commit hooks and `rk message --check` judge it
- THEN it passes under `none` and refuses under the automatic release, naming the missing scope

Verify: `cargo nextest run -E 'test(workflow_only)'`

### `project-profile:the-forge-gate-follows-the-merge-form` — The forge gate follows the merge form

The catalog MUST select a forge gate only where the integration mode is `forge` or the release is automatic, and that gate MUST be the title gate `git.title-check` under `git.merge_form = "squash"` and the commit gate under `rebase`. The commit gate MUST judge every commit between the target branch and the head of the request with the landed `commit-msg` judgment, MUST run again on each push to the request, and MUST admit the bot's release request as the title gate does, because under `rebase` every commit of the request reaches the trunk with its own message. On GitLab, whose `ff` merge method adds the source branch's commits as they stand, the commit gate MUST also refuse any commit with more than one parent in that range, naming each one, and MUST do so before the bot's exemption, which then covers the message rules alone, so no request carries a merge commit onto the trunk.

#### Scenario: A local release-less landing

- GIVEN a target with `mode = "none"` and `git.integration = "local"` on GitHub and on GitLab
- WHEN the catalog selects
- THEN neither gate is selected, and no `pr-title.yml`, `.gitlab-ci.yml`, or `.gitlab/ci/mr-title.yml` lands

#### Scenario: A rebase request carries one bad commit

- GIVEN a forge-integrated target whose merge form is `rebase`, and a request with a valid title
- WHEN one commit of the request fails the judgment, or a push adds such a commit after a first pass
- THEN the commit gate fails and names that commit

#### Scenario: A GitLab rebase request carries a merge commit

- GIVEN a GitLab target whose merge form is `rebase`, and a request whose branch merged a side branch with valid subjects
- WHEN the commit gate runs, under the request's own title or under the bot's release title
- THEN it fails and names the merge commit by its short SHA and subject, while a linear request passes and a linear release request stays exempt from the message rules

Verify: `cargo nextest run -E 'test(commit_gate) or test(workflow_only)'`

### `project-profile:a-schema-one-configuration-migrates-in-place` — A schema one configuration migrates in place

The configuration reader MUST read a schema 1 file through one bounded migration into the schema 2 domains, preserving each moved value's trailing comment, every free-standing comment, and the unknown-key policy, and the next landing MUST write the migrated file.

#### Scenario: A landed target upgrades from schema one

- GIVEN a schema 1 configuration whose `landing.style` line carries a comment
- WHEN `rk upgrade --apply` runs
- THEN the written file states `schema_version = 2`, the style stands under `[profile.release]` with its comment, and `landing.workflow`'s value reads as `linked-worktree` under `[git]`

Verify: `cargo nextest run -E 'test(a_schema_1_config_migrates_into_its_domains) or test(an_empty_technology_still_clears_the_automatic_release_keys) or test(an_emptied_project_header_goes_and_its_comment_stays) or test(a_dropped_schema_1_key_keeps_the_operators_comment) or test(a_moved_key_takes_the_comment_above_it)'`

### `project-profile:a-destination-has-one-capability-owner` — A destination has one capability owner

Every embedded source MUST belong to exactly one capability, `snippets/_shared/<forge>` MUST hold the forge's technology-independent sources rather than a technology's, no zone whose name begins with an underscore MAY be selectable as a technology, and a destination two capabilities both ship MUST refuse as a projection defect naming both, never one silently winning.

#### Scenario: The shared zone is offered as a technology

- GIVEN the embedded sources carrying `snippets/_shared/`
- WHEN the catalog reads every embedded source and the drivers are listed
- THEN each source names one owner, and no listing names `_shared`

Verify: `cargo nextest run -E 'test(every_embedded_snippet_has_one_owner) or test(duplicate_whole_file_destinations_and_overlapping_marked_regions_refuse_with_the_conflicting_source_names)'`
