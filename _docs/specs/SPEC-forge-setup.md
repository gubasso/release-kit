# Forge Setup Specification

<!--TOC-->

- [Purpose](#purpose)
- [Requirements](#requirements)
  - [`forge-setup:a-script-is-executed-never-installed` — A script is executed, never installed](#forge-setupa-script-is-executed-never-installed--a-script-is-executed-never-installed)
  - [`forge-setup:a-step-is-idempotent` — A step is idempotent](#forge-setupa-step-is-idempotent--a-step-is-idempotent)
  - [`forge-setup:a-secret-never-reaches-argv` — A secret never reaches argv](#forge-setupa-secret-never-reaches-argv--a-secret-never-reaches-argv)
  - [`forge-setup:key-material-never-reaches-the-environment` — Key material never reaches the environment](#forge-setupkey-material-never-reaches-the-environment--key-material-never-reaches-the-environment)
  - [`forge-setup:applicability-follows-the-target-configuration` — Applicability follows the target configuration](#forge-setupapplicability-follows-the-target-configuration--applicability-follows-the-target-configuration)
  - [`forge-setup:every-supported-forge-runs-every-step` — Every supported forge runs every step](#forge-setupevery-supported-forge-runs-every-step--every-supported-forge-runs-every-step)
  - [`forge-setup:a-check-reports-what-the-forge-enforces` — A check reports what the forge enforces](#forge-setupa-check-reports-what-the-forge-enforces--a-check-reports-what-the-forge-enforces)
  - [`forge-setup:the-check-judges-the-steps-the-target-runs` — The check judges the steps the target runs](#forge-setupthe-check-judges-the-steps-the-target-runs--the-check-judges-the-steps-the-target-runs)
  - [`forge-setup:an-unowned-protection-names-its-consequence` — An unowned protection names its consequence](#forge-setupan-unowned-protection-names-its-consequence--an-unowned-protection-names-its-consequence)
  - [`forge-setup:the-setup-refuses-a-forge-below-the-floor` — The setup refuses a forge below the floor](#forge-setupthe-setup-refuses-a-forge-below-the-floor--the-setup-refuses-a-forge-below-the-floor)
  - [`forge-setup:the-required-check-is-shaped-to-report` — The required check is shaped to report](#forge-setupthe-required-check-is-shaped-to-report--the-required-check-is-shaped-to-report)
  - [`forge-setup:an-armed-release-request-faults` — An armed release request faults](#forge-setupan-armed-release-request-faults--an-armed-release-request-faults)
  - [`forge-setup:the-setup-asserts-the-squash-title-source` — The setup asserts the squash title source](#forge-setupthe-setup-asserts-the-squash-title-source--the-setup-asserts-the-squash-title-source)
  - [`forge-setup:the-setup-asserts-the-squash-body-source` — The setup asserts the squash body source](#forge-setupthe-setup-asserts-the-squash-body-source--the-setup-asserts-the-squash-body-source)
  - [`forge-setup:a-merge-carries-the-trunk-it-was-tested-against` — A merge carries the trunk it was tested against](#forge-setupa-merge-carries-the-trunk-it-was-tested-against--a-merge-carries-the-trunk-it-was-tested-against)
  - [`forge-setup:the-setup-proves-a-private-reporting-channel` — The setup proves a private reporting channel](#forge-setupthe-setup-proves-a-private-reporting-channel--the-setup-proves-a-private-reporting-channel)
  - [`forge-setup:a-package-check-states-policy-reach` — A package check states policy reach](#forge-setupa-package-check-states-policy-reach--a-package-check-states-policy-reach)

<!--TOC-->

## Purpose

Rules governing how `rk` configures a remote forge on the operator's behalf, once per repository: the setup steps `rk setup` executes, the scripts that implement them, and the credentials they handle. Its subject is calling a remote API, which is neither carrying the embedded sources — `SPEC-distribution.md` — nor writing into a target repository. No adopting project adopts this spec: a project cannot violate a rule about how `rk` behaves and cannot run the verification. The forge documentation these rules rest on is in `../reference/REFERENCE-forge-setup-sources.md`, which also records what each forge does not offer. What a complete observation leaves behind, and how a check reads a credential it cannot reach, is bound by `SPEC-setup-proof.md`. Which bot identity a run creates, and what it may reach, is bound by `SPEC-bot-identity.md`. Where the bot App's key file is, and how a downloaded key gets there, is bound by `SPEC-bot-key.md`. Who updates the trunk, a release tag, and a release branch is bound by `SPEC-release-ref-rules.md`. There, a project's own merge identity follows the recorded integration mode: under forge integration it merges a checked request, and under local integration the checkout integrates and the forge rules give it nothing. The forge rules guard merges alone. No step guards a push by that identity, because such a guard, like a gateway that refuses its pushes, lives outside the forge.

## Requirements

### `forge-setup:a-script-is-executed-never-installed` — A script is executed, never installed

The distribution MUST materialize a setup script under a private per-run path for the duration of a run, verified by digest against the embedded bytes and executed through the interpreter, and MUST NOT write one to any directory on the user's `PATH`; `rk setup script <name>` is the audit surface for reading one.

#### Scenario: Two setup runs execute at once

- GIVEN two `rk setup --apply` invocations running concurrently on one host
- WHEN each materializes its scripts
- THEN each writes into its own run directory, neither can execute the other's bytes, and each journal records the digest of exactly what it ran

Verify: `cargo nextest run -E 'binary(cli)'`

### `forge-setup:a-step-is-idempotent` — A step is idempotent

Every mutating setup step MUST be safe to rerun, `rk setup check` MUST mutate nothing, and a step that removes or replaces forge state, `default-branch`, `single-trunk`, `merge-cleanup`, the three protection steps, and `merge-on-order`, MUST first save the state it changes to `forge/<step>.json` under `$XDG_STATE_HOME/release-kit/snapshots/<repo>/<timestamp>/`, with every branch `single-trunk` deletes by name and commit and a bundle where the clone holds the commit, name the path in a `snapshot` event, and refuse before any change where it cannot read that state. `single-trunk` MUST delete only the branches that `setup.retired_branches` names, and where none of them exists, it MUST report satisfied with no script run and no snapshot saved.

#### Scenario: A setup fails at the branch-protection step and is rerun from the top

- GIVEN a repository whose earlier steps already succeeded
- WHEN `rk setup --apply` runs again
- THEN the earlier steps report satisfied rather than failing or duplicating, and only the unfinished step writes

Verify: `cargo nextest run -E 'binary(cli)'`

### `forge-setup:a-secret-never-reaches-argv` — A secret never reaches argv

A credential MUST reach a setup step through the environment or standard input, and MUST NOT appear in a process argument, in any output, or in any record — nor may any fingerprint of one, since a stable fingerprint correlates a credential across runs; the journal keeps the fact of the handling only.

#### Scenario: The bot App identifier is stored as a repository secret

- GIVEN a bot credential exported in the operator's environment
- WHEN `rk setup step bot-secrets --apply` runs
- THEN the value travels to the forge CLI on standard input, no spawned argument list contains it, and no journal file or output stream carries it

#### Scenario: The App JWT reaches the forge in a header on standard input

- GIVEN `install-bot` observing the installation as the App itself
- WHEN `rk` carries the minted JWT to the forge
- THEN the bearer header arrives on the carrying child's standard input, no argument list holds the token, and neither the token nor its signature lands in any journal file or output stream

Verify: `cargo nextest run -E 'binary(cli)'`

### `forge-setup:key-material-never-reaches-the-environment` — Key material never reaches the environment

A private key MUST be named to `rk` as a path, MUST NOT be carried as an environment value by `rk` or by any child it spawns, and the distribution MUST refuse a run whose environment carries one. `rk` MUST read the named file exactly once and MUST transmit those same bytes, so that no substitution between the check and the forge is possible. Before the step spawns, the file MUST be validated for kind, mode, size, and PEM encoding, and every refusal MUST name the fact that was wrong. What the encoded key decodes to is the forge's judgment, not the distribution's.

An environment block is readable from outside the process and every later child of that shell inherits it; naming a file costs neither, and the bytes still reach standard input. An identifier or a short-lived token the forge mints and a command rotates stays a value, because the exposure and the cost of rotation are not the same.

#### Scenario: The bot private key is stored as a repository secret

- GIVEN an owner-only PEM private key outside the repository, at a path that `RK_BOT_PRIVATE_KEY_FILE`, the user configuration file, or the default path names, in that order
- WHEN `rk setup step bot-secrets --apply` runs
- THEN the bytes `rk` validated reach the forge CLI on the step's standard input, no environment `rk` constructs holds them or the path, and a group-readable file, one that is not a PEM private key by kind and encoding, or a stale `RK_BOT_PRIVATE_KEY` export refuses before any forge call

#### Scenario: The install-bot observation signs with the key and tells no child its path

- GIVEN a resolved App ID and a key file from any of the three sources
- WHEN `rk setup check` observes `install-bot`
- THEN rk signs with the validated bytes in-process and no child learns the key file, while a missing App ID or key leaves the step unknown with the missing fact named

Verify: `cargo nextest run -E 'binary(cli)'`

### `forge-setup:applicability-follows-the-target-configuration` — Applicability follows the target configuration

Which steps a run acts on MUST follow the resolved target configuration through one pure predicate per step: a step that calls a forge applies only where the profile names a forge this release drives, the release half applies only to an automatic release, the tag protection applies only where the release mode is not `none`, so `protect-tags` reports not applicable and `protections-check` requires no tag protection there, the packaging gate applies only where that release names a driver, the reporting channel applies only where the target requested the landed policy, and the two workflow steps, `merge-cleanup` and `branch-reminder`, apply only where the target selected the workflow guards. A step that does not apply MUST report as not applicable with the profile value that decided it and MUST carry no operator reason, a declared exclusion MUST report with the reason the target stated, an exclusion declared for a step that does not apply MUST report as redundant, and only the applicable steps MUST count toward a check's verdict. Naming an inapplicable step by hand MUST refuse rather than apply it, because changing the configuration is the auditable act. A run MUST require the forge CLI only where a step it will act on reaches the forge through it at this target's forge, because a step that is local work alone, one the configuration does not select, one the target excluded, and one the forge answers without a call are all callers of nothing, and refusing over any of them would withdraw an advertised step from a target whose operator has no reason to need the CLI.

#### Scenario: A repository with no forge and no release is set up

- GIVEN a target whose profile names no forge and whose release mode is `none`
- WHEN `rk setup` previews and `rk setup step protect-trunk --apply` runs
- THEN the preview reports the local steps and every forge step as not applicable, the run does not fail, and the named step refuses saying the profile names no forge

Verify: `cargo nextest run -E 'test(the_applicability_matrix_follows_the_profile) or test(detection_selects_the_tree_and_refuses_an_unknown_host) or test(a_local_step_runs_without_the_forge_cli) or test(the_workflow_steps_follow_the_workflow_guards) or test(release_less)'`

### `forge-setup:every-supported-forge-runs-every-step` — Every supported forge runs every step

Where the distribution carries a setup step for one forge, it MUST carry a step of the same name for every forge it supports, so an operator's setup does not silently depend on which forge they chose. A landed file is not a step: a capability that needs no forge setting MUST reach a target through the projection and the landing record alone, judged by `rk status`, and MUST add no `StepSpec`, so a capability one forge alone can run does not force a counterpart step nothing on the other forge would do.

#### Scenario: A step is added to one forge tree and forgotten in the other

- GIVEN a new script under `setup/github/` with no counterpart under `setup/gitlab/`
- WHEN the test suite runs
- THEN the parity test fails naming both the step and the tree missing it

Verify: `cargo nextest run -E 'binary(cli)'`

### `forge-setup:a-check-reports-what-the-forge-enforces` — A check reports what the forge enforces

Where a forge cannot enforce what a step's proof claims, `rk setup check` MUST report the weaker guarantee by name rather than reporting success.

#### Scenario: Tag protection is verified on a forge that stops accident but not authority

- GIVEN a protected `v*` pattern on a forge whose Owners can still delete a protected tag
- WHEN `rk setup check` runs
- THEN the step reports satisfied with the limitation named, so nobody believes an immutability the forge does not provide

Verify: `cargo nextest run -E 'binary(cli)'`

### `forge-setup:the-check-judges-the-steps-the-target-runs` — The check judges the steps the target runs

`rk setup check` MUST judge the steps the target's committed configuration says it runs, MUST report every excluded step as `excluded` carrying that target's stated reason in both the human report and the event stream, and MUST count only the judged steps in its verdict; a full run MUST state the same exclusion and run nothing for that step, and a step named on the command line MUST refuse rather than apply, because the committed file is the one statement of which steps this target runs and a run that installed what the file excludes would leave the forge and the declaration disagreeing with nobody to notice. An exclusion is reported rather than dropped, so a reader can tell a chosen subset from an incomplete setup. A command that can never read clean stops being a gate: a real regression then arrives as one more line in a report that already carries several permanent ones.

#### Scenario: A target takes the trunk half and none of the release half

- GIVEN a configuration excluding each release-side step with its reason, and one step the target still runs unsatisfied on the forge
- WHEN `rk setup check` runs
- THEN each excluded step reports as excluded with its reason, the verdict names the unsatisfied step alone, and removing every such regression makes the same command exit 0

#### Scenario: An excluded step is named by hand

- GIVEN a configuration excluding `protect-tags`
- WHEN `rk setup step protect-tags --apply` runs
- THEN the refusal names the key and the stated reason, and no forge call is made

Verify: `cargo nextest run -E 'binary(cli)'`

### `forge-setup:an-unowned-protection-names-its-consequence` — An unowned protection names its consequence

Where a trunk protection carries a rule the setup does not own, `rk setup check` MUST fault rather than pass, because a rule the setup cannot reproduce can block the very merge the method depends on. Where the convention refuses that rule kind deliberately, the fault text MUST state what is enabled, what it costs, and the command that removes it, rather than the rule kind's bare name; today the merge queue is the one such kind, and a generic rule keeps the generic text. A refused rule kind MUST NOT join the set of rules the setup requires, because the same set drives the missing-rule fault and would then demand the refused rule on every target. This is the fail-loud half of `forge-setup:a-check-reports-what-the-forge-enforces`.

#### Scenario: A merge queue stands on the trunk

- GIVEN a trunk ruleset the setup owns, carrying a `merge_queue` rule beside the owned ones
- WHEN `rk setup check` runs
- THEN `protect-trunk` faults, and the text names the queue, the missing `merge_group` trigger, and `rk setup step protect-trunk --apply` as the remedy

#### Scenario: A target with no queue

- GIVEN a trunk ruleset carrying exactly the owned rules
- WHEN `rk setup check` runs
- THEN no rule is reported missing, because the refused kind is not a required one

Verify: `cargo nextest run -E 'binary(cli)'`

### `forge-setup:the-setup-refuses-a-forge-below-the-floor` — The setup refuses a forge below the floor

Where the convention's landed pipeline rests on a forge feature introduced in a known version, `rk setup` MUST observe the forge's own version as a step of its own, and MUST NOT install the trunk protection while that version is below the floor, because the merge check it would install then waits on a status the landed pipeline cannot produce. A version the observation cannot read MUST block the protection exactly as a version below the floor does: a floor nobody could read proves neither way, and this step fails closed. A version from a self-managed or unknown host whose suffix names a pre-release rather than an edition MUST NOT satisfy the floor, because nothing proves the feature shipped in the pre-release that carries the floor's number. Where the run detects gitlab.com as the host, the suffix MUST NOT refuse a numeric reading at or above the floor, because gitlab.com answers every deployment with a `-pre` suffix and runs the newest build there is. The refusal MUST name the reading, the feature the floor exists for, and the fix, and the fix MUST NOT name the state the target is already in. Where the target's committed setup declaration excludes an applicable prerequisite, the dependent step's gate MUST treat it as satisfied, MUST NOT observe it, and MUST report the exclusion and its reason at that step in its preview and its apply, because the exclusion is the operator's statement and an observation it overrides could never be cleared through rk. A forge that declares no version floor MUST be answered without a call. This is the fail-closed half of `forge-setup:a-check-reports-what-the-forge-enforces`: that rule reports a forge enforcing less than a step claims, and this one refuses a forge that cannot enforce it at all.

#### Scenario: An instance below the floor

- GIVEN a GitLab instance reporting `18.0.4-ce`, against a floor of 18.2
- WHEN `rk setup step protect-trunk --apply` runs
- THEN it refuses naming `forge-version` as the unmet prerequisite, no protection is installed, and the fault text carries the reading, `strategy: mirror`, and the upgrade

#### Scenario: A version nobody can read

- GIVEN an instance whose `GET /version` fails, answers 404, or answers a body naming no version
- WHEN `rk setup step protect-trunk --apply` runs
- THEN the floor step reads unknown, the protection refuses on the same prerequisite, and nothing is installed

Verify: `cargo nextest run -E 'binary(cli)'`

### `forge-setup:the-required-check-is-shaped-to-report` — The required check is shaped to report

Where `rk setup check` knows the required check, it MUST read the target's own workflows and fault `protect-trunk` on each of five shapes that stop the gate reporting a blocking answer: no job reports the required context on a pull request; more than one job reports it, so the required check no longer stands for the gate alone, because every reporter of a required name must pass and a job outside the gate can then hold or release the merge; the gate needs another job and its condition is neither `always()` nor `!cancelled()`, because the forge reports a job skipped by a failed dependency as success and any other expression can skip it, and a `!cancelled()` written as an unquoted scalar is a YAML tag rather than text, so the workflow does not parse at all; the gate's `needs` is an anchor, an alias, or an expression rather than a literal list, which is refused rather than interpreted; and the gate's workflow filters its `pull_request` trigger by `paths`, misses the trunk branch, or omits one of `opened`, `reopened`, and `synchronize` from an explicit `types` list. These are faults rather than limitations, because a required check that cannot report is a broken trunk protection. The judgment reads the clone alone, so the preview and the apply of `protect-trunk` MUST run it before any write and refuse on a fault, and nothing MUST reach the forge. The observation MUST judge the gate alone and MUST make no claim about the jobs the gate does not name: whether a job is meant to block a merge is intent, and no file states it. It MUST NOT claim that the gate holds a merge, because a gate under a proven condition with a literal `needs` still passes if its steps never inspect the results, which is script semantics this reader does not run; and where a workflow cannot be read, it MUST say so and leave the context's uniqueness unproven rather than claim it. The presence of a `types` key is not itself a fault: an explicit list carrying all three lifecycle types is accepted.

#### Scenario: A five-job workflow names one job

- GIVEN a workflow that runs on `pull_request` with the jobs `lint`, `build`, `test`, `docs`, and `nix`, where `test` runs `if: always()` and needs `lint` alone
- WHEN `rk setup check --required-check test` runs against a trunk whose ruleset the setup owns
- THEN `protect-trunk` reports satisfied with nothing said about `build`, `docs`, or `nix`

#### Scenario: A gate that can skip

- GIVEN the same workflow where `test` runs `if: always() && needs.lint.result == 'success'`
- WHEN `rk setup check --required-check test` runs
- THEN `protect-trunk` faults, naming the condition and the skip that reads as success

#### Scenario: A gate the file does not prove

- GIVEN a gate named `test-${{ matrix.os }}`, or one that is a reusable-workflow call, or a second job whose name equals the required context, or a target whose workflows never run on a pull request
- WHEN `rk setup check --required-check test` runs
- THEN `protect-trunk` faults, naming what could not be proven or what the gate no longer stands alone for, never a bare pass

Verify: `cargo nextest run -E 'binary(cli)'`

### `forge-setup:an-armed-release-request-faults` — An armed release request faults

The `merge-on-order` step MUST disarm each open release request that stands armed to merge itself, and `rk setup check` MUST fault each one it finds, naming the request and the call that disarms it, because a release happens only on the operator's order and an arm that rk 0.9.14 or older left standing would release without it. A request is a release request where its head branch carries the release driver's prefix, and the step MUST leave every other request as it is, because it is the project's own. On GitHub the step MUST leave the repository's `allow_auto_merge` switch as it is, and the observation MUST report the switch and MUST NOT fault it, because the switch serves the project's own requests too. On GitLab the step MUST assert `only_allow_merge_if_pipeline_succeeds`, and the observation MUST fault it where it is off, because it still holds a person's merge behind a passing pipeline. The `install-bot` observation MUST read the installation's own permissions and MUST report unsatisfied naming each permission the target's rendered release automation needs and the installation lacks, because a token is minted no wider than its installation, so a missing permission fails at release time rather than at setup time. That minimum MUST be `contents: write` and `pull_requests: write`, with `checks: read` beside them for an automatic release, because the merge job that `rk release merge` dispatches reads the required check run, and the remedy MUST name the installation's own settings page, because approving a widened grant is the installation owner's act.

#### Scenario: An older rk left a release request armed

- GIVEN a GitHub repository whose open release request carries auto-merge, and a GitLab project whose open release request merges when its pipeline succeeds, each beside an armed request of the project's own
- WHEN `rk setup check` runs, then `rk setup step merge-on-order --apply`, then `rk setup check` again
- THEN the first check faults naming the disarm call, the step disarms the release request alone, and the second check reads satisfied

Verify: `cargo nextest run -E 'test(the_setup_step_disarms_an_open_request) or test(the_gitlab_pipeline_requirement_stays) or test(install_bot_requires_the_release_apps_minimum_grant)'`

### `forge-setup:the-setup-asserts-the-squash-title-source` — The setup asserts the squash title source

`protect-trunk` MUST assert the merge settings of the resolved `git.merge_form`, and the observation MUST fault any other value. Under `squash`, GitHub allows the squash merge alone and GitLab uses merge method `ff` with `squash_option = "always"`, and where the forge exposes it the squash commit's message derives from the request's title — `squash_merge_commit_title=PR_TITLE` on GitHub, `squash_commit_template=%{title}` on GitLab — because the bot derives the version and the changelog from the trunk's commit messages and the forge's one-commit fallback is the lone branch commit's own subject. Under `rebase`, GitHub allows the rebase merge alone and requires a linear history, GitLab uses merge method `ff` with `squash_option = "never"`, and no squash source applies, because every commit keeps its own message.

#### Scenario: A one-commit request titled by its branch commit

- GIVEN a repository whose squash title source is unset, holding a pull request with one commit whose subject is `wip`
- WHEN `rk setup step protect-trunk --apply` runs and `rk setup check` reads the repository back
- THEN the apply sets the title source to the request's title, and a check against a repository holding any other value reports `protect-trunk` unsatisfied naming the setting

Verify: `cargo nextest run -E 'binary(cli) or test(merge_form)'`

### `forge-setup:the-setup-asserts-the-squash-body-source` — The setup asserts the squash body source

Under `git.merge_form = "squash"`, `protect-trunk` MUST assert `squash_merge_commit_message=PR_BODY` on GitHub and the observation MUST fault any other value, because the request's description becomes the trunk commit's body there and the content gates judge that description, not whatever another source would substitute.

#### Scenario: The message source drifts to another value

- GIVEN a repository whose squash title source is `PR_TITLE` and whose squash message source holds any other value
- WHEN `rk setup check` reads the repository back
- THEN the check reports `protect-trunk` unsatisfied naming the squash message source

#### Scenario: GitLab needs no body assertion

- GIVEN a GitLab project whose squash template is `%{title}`
- WHEN the setup asserts and observes the squash settings
- THEN the title template alone is asserted, because the template puts no request description on the trunk

Verify: `cargo nextest run -E 'binary(cli)'`

### `forge-setup:a-merge-carries-the-trunk-it-was-tested-against` — A merge carries the trunk it was tested against

On every supported forge, the trunk protection MUST refuse a merge from a branch that does not carry the trunk's tip, and `rk setup check` MUST fault where the protection does not enforce that requirement, accepting a forge's existing enforcing setting rather than requiring a second switch.

The release request is the one branch whose contents are computed: a merge that does not re-read the trunk publishes a version its contents did not earn. Wherever a forge gate lands, GitHub requires the strict status-check policy with required checks in both integration modes, and the required check is the title gate under `squash` and the commit gate under `rebase`, which judges every commit of the request on each push. A required check that is that gate itself is listed once. Where no forge gate lands, as under local integration with no automatic release, the GitHub trunk ruleset requires no status check and GitLab's `protect-trunk` drops `only_allow_merge_if_pipeline_succeeds` while keeping no-deletion and no-force-push, as `target-config:the-effective-protection-follows-the-profile` binds. GitHub MUST install the trunk's rules as two rulesets, because a bypass actor is recorded on a ruleset and excuses every rule in it: the deletion and force-push rules in a ruleset naming no bypass actor, written first, and the request and required-check rules in the ruleset the integration mode's actors name. Local integration names exactly the repository-administrator bypass there for the deliberate direct push and MUST leave the release App governed. Setup and observation MUST fault any other bypass shape, a bypass actor on the safety ruleset, and a safety rule installed in the bypassed one. GitLab's `ff` merge method carries the requirement. [The freshness decision](../decisions/ADR-require-a-fresh-branch-before-a-merge.md) and [the two-ruleset decision](../decisions/ADR-hold-the-trunk-in-two-rulesets.md) record the trade.

#### Scenario: The GitHub policy is loose

- GIVEN a trunk ruleset whose `required_status_checks` rule sets the strict policy false
- WHEN `rk setup check` runs
- THEN `protect-trunk` faults and names the stale-merge consequence and `rk setup step protect-trunk --apply`

#### Scenario: The GitHub policy is strict

- GIVEN an otherwise owned trunk ruleset whose `required_status_checks` rule sets the strict policy true
- WHEN `rk setup check` runs
- THEN `protect-trunk` reports the release-merge shape beside the safety ruleset; under local integration that is exactly the repository-administrator bypass on the request rules, no Integration actor, and no bypass at all on deletion and force-push

#### Scenario: GitLab enforces freshness through its merge method

- GIVEN an otherwise owned GitLab trunk whose merge method is `ff`
- WHEN `rk setup check` runs
- THEN `protect-trunk` reports satisfied without a second setting, because the merge method carries the requirement

Verify: `cargo nextest run -E 'binary(cli) or test(release_less) or test(commit_gate)'`

### `forge-setup:the-setup-proves-a-private-reporting-channel` — The setup proves a private reporting channel

When the required private-vulnerability-reporting step runs, the setup MUST enable and read back GitHub's reporting switch for a repository proven public, report a private GitHub repository as inapplicable without calling that endpoint, and on GitLab read the issue intake configuration and report its confidential-issue limitation by name, with unreadable answers remaining unknown.

#### Scenario: Public GitHub reporting is disabled

- GIVEN a public repository whose reporting switch is disabled
- WHEN the step applies and then applies again
- THEN one PUT enables reporting, readback proves it, and the rerun writes nothing

#### Scenario: Private GitHub targets apply

- GIVEN a repository proven private
- WHEN single-step or full apply runs
- THEN reporting is skipped successfully without calling its endpoint or materializing its script

#### Scenario: Applicability or reporting is unreadable

- GIVEN unreadable visibility or a public repository whose reporting endpoint fails unexpectedly
- WHEN the step observes or applies
- THEN the state stays unknown and no unproven success is reported

#### Scenario: GitLab intake is configured

- GIVEN enabled, disabled, or restricted issue access
- WHEN the step checks or applies
- THEN enabled access names the confidential-issue limitation, disabled or restricted access remains unsatisfied, and all cases make zero writes

Verify: `cargo nextest run -E 'binary(cli) and test(private_reporting)'`

### `forge-setup:a-package-check-states-policy-reach` — A package check states policy reach

The `package-check` step MUST judge whether the published artifact carries the landed reporting policy wherever the target requests that policy and the binding has a deterministic, credential-free listing command, and MUST otherwise keep its successful publishability result and name the inclusion as unproved; a target that opted out owes no policy, so the step MUST neither judge nor name one there. From that same listing it MUST fault every packaged path release-kit lands or owns other than the reporting policy (the target configuration, the landing record, and every destination the record names, or the first two alone where no record exists), naming each path and the `[package].exclude` entry that removes it, because a release bot that attributes a commit by the files it changes counts a landing that rewrites one of them as a release. Each judgment MUST rest on an exact path match in that listing, never a substring, and a listing that cannot run MUST leave both judgments unknown rather than reported either way. This rule owns the assertion because no forge supplies this evidence, so `forge-setup:a-check-reports-what-the-forge-enforces` does not reach it. Where `profile.release.registry` is `none`, the crate packages nothing, so the step MUST report not applicable with that reason and MUST run no packaging command. Where a bash release records a verify command, `profile.release.build.verify`, the step MUST judge that the command resolves before the first release and MUST name that key in its refusal. The build runs that command through `sh -c`, so the step MUST judge it only where it is one plain invocation with no quoting, operator, redirection, or substitution, and MUST otherwise report it ok with its resolution named as not proved, never as a fault.

#### Scenario: A sole Cargo package rooted at the target

- GIVEN a Rust target whose workspace selects one default package at the repository root
- WHEN `package-check` observes after a successful dry run
- THEN the listing runs; an exact `SECURITY.md` line with no release-kit path reports satisfied; an absent policy names `include`, `exclude`, and ignored files, a packaged release-kit path names itself and its `exclude` entry, and the two together report unsatisfied in one detail; and a failed listing reports unknown while keeping the dry-run result

#### Scenario: A shape whose reach no command proves

- GIVEN a Rust workspace with no sole root package, a Python project, or a Bash project
- WHEN `package-check` observes
- THEN no listing command runs, the packaging result stays satisfied, and the report names policy inclusion, and for Cargo the absence of release-kit's own files, as unproved with the inspection that answers it, `rk release build --list` for Bash

Verify: `cargo nextest run -E 'binary(cli) and (test(package_check) or test(package_check_is_inapplicable_for_a_crate_with_no_registry) or test(package_check_faults_a_make_command_with_no_makefile) or test(package_check_resolves_a_make_target_where_make_exists) or test(package_check_names_a_foreign_command_as_the_projects_own) or test(package_check_judges_only_a_plain_make_command))'`
