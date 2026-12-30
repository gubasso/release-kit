# Git Specification

<!--TOC-->

- [Purpose](#purpose)
- [Requirements](#requirements)
  - [`git:a-target-is-a-non-bare-repository` — A target is a non-bare repository](#gita-target-is-a-non-bare-repository--a-target-is-a-non-bare-repository)
  - [`git:the-method-is-trunk-based` — The method is trunk-based](#gitthe-method-is-trunk-based--the-method-is-trunk-based)
  - [`git:one-trunk-receives-pull-and-merge-requests` — One trunk receives pull and merge requests](#gitone-trunk-receives-pull-and-merge-requests--one-trunk-receives-pull-and-merge-requests)
  - [`git:the-trunk-name-is-a-parameter` — The trunk name is a parameter](#gitthe-trunk-name-is-a-parameter--the-trunk-name-is-a-parameter)
  - [`git:checkout-mode-selects-where-a-topic-branch-opens` — Checkout mode selects where a topic branch opens](#gitcheckout-mode-selects-where-a-topic-branch-opens--checkout-mode-selects-where-a-topic-branch-opens)
  - [`git:integration-mode-selects-the-authority-that-squashes` — Integration mode selects the authority that squashes](#gitintegration-mode-selects-the-authority-that-squashes--integration-mode-selects-the-authority-that-squashes)
  - [`git:the-merge-form-is-a-landing-parameter` — The merge form is a landing parameter](#gitthe-merge-form-is-a-landing-parameter--the-merge-form-is-a-landing-parameter)
  - [`git:the-release-request-integrates-at-the-forge` — The release request integrates at the forge](#gitthe-release-request-integrates-at-the-forge--the-release-request-integrates-at-the-forge)
  - [`git:the-pre-merge-commit-hook-is-the-pre-integrate-contract` — The pre-merge-commit hook is the pre-integrate contract](#gitthe-pre-merge-commit-hook-is-the-pre-integrate-contract--the-pre-merge-commit-hook-is-the-pre-integrate-contract)
  - [`git:a-check-declares-where-it-runs` — A check declares where it runs](#gita-check-declares-where-it-runs--a-check-declares-where-it-runs)
  - [`git:a-local-integration-is-a-transaction` — A local integration is a transaction](#gita-local-integration-is-a-transaction--a-local-integration-is-a-transaction)
  - [`git:a-rebase-integration-publishes-the-branch-tip` — A rebase integration publishes the branch tip](#gita-rebase-integration-publishes-the-branch-tip--a-rebase-integration-publishes-the-branch-tip)
  - [`git:a-local-integration-warns-of-an-uncounted-release` — A local integration warns of an uncounted release](#gita-local-integration-warns-of-an-uncounted-release--a-local-integration-warns-of-an-uncounted-release)
  - [`git:git-and-forge-terms-stay-explicit` — Git and forge terms stay explicit](#gitgit-and-forge-terms-stay-explicit--git-and-forge-terms-stay-explicit)
  - [`git:concurrent-pull-and-merge-requests-carry-the-tested-trunk` — Concurrent pull and merge requests carry the tested trunk](#gitconcurrent-pull-and-merge-requests-carry-the-tested-trunk--concurrent-pull-and-merge-requests-carry-the-tested-trunk)

<!--TOC-->

## Purpose

This spec governs the Git shape that every target must have and the Git workflow parameters that a target records. It covers the non-bare repository, trunk-based development as the one development method, and the trunk's name. It covers the checkout mode that a topic branch opens under. The integration mode says which authority carries a topic branch onto the trunk, and the merge form says how its commits reach the trunk. The spec also covers the words that shared prose uses for the review units of the two forges. The protection domain in [the target configuration specification](./SPEC-target-config.md) and [the forge setup specification](./SPEC-forge-setup.md) owns how each forge enforces these rules. The project profile in [the project profile specification](./SPEC-project-profile.md) owns what the project is. This spec owns how changes reach its trunk.

## Requirements

### `git:a-target-is-a-non-bare-repository` — A target is a non-bare repository

Every target MUST be a non-bare Git repository with exactly one main working tree, and a verb that seats work MUST refuse a bare repository by name, because the sibling derivation composes with a main checkout and the convention rests on one main worktree that commits nothing.

#### Scenario: A bare repository asks for a worktree

- GIVEN a bare repository with peer checkouts under it
- WHEN `rk worktree add <branch> --apply` runs
- THEN it refuses naming the bare main record, and nothing is created

Verify: `cargo nextest run -E 'test(worktree_add_refuses_a_bare_repository)'`

### `git:the-method-is-trunk-based` — The method is trunk-based

Trunk-based development MUST be the one development method every target runs, and the committed configuration MUST carry no key that selects it, because a key with one legal value restates an invariant and implies alternatives that do not exist.

#### Scenario: A configuration key for the development method is proposed

- GIVEN a proposal to add `development_method = "trunk-based"` to the target configuration
- WHEN the reviewer reads the key's legal values
- THEN the key is refused, because its one value states what `rk method invariants` already binds

Verify: `rg -n 'development_method' src blocks && exit 1 || exit 0`

### `git:one-trunk-receives-pull-and-merge-requests` — One trunk receives pull and merge requests

One configured trunk MUST receive every change through a short-lived topic branch that passed every gate the project declared, by the merge form the project records in `git.merge_form`: one squash commit, or the commits of the branch rebased on the trunk tip and fast-forwarded. Either form keeps the history linear, and the trunk MUST take no merge commit. Where the recorded integration mode is `forge`, that merge MUST be a guarded pull request or merge request and the trunk MUST take no direct push.

#### Scenario: A change arrives outside a request

- GIVEN a landed forge-integration target whose trunk protection the setup owns
- WHEN a direct push to the trunk is attempted
- THEN the forge refuses it, and the landed hooks refuse the commit at the desk first

Verify: `cargo nextest run -E 'test(the_applied_trunk_ruleset_requires_a_fresh_branch) or test(a_gitlab_protect_trunk_apply_asserts_the_squash_template) or test(merge_form)'`

### `git:the-trunk-name-is-a-parameter` — The trunk name is a parameter

The trunk's name MUST be a recorded parameter, `git.trunk` in the committed configuration, and MUST default to `master` only at the final precedence tier, after a flag, the configuration, a compatible record, and observation have answered nothing.

#### Scenario: A target names main as its trunk

- GIVEN a configuration with `git.trunk = "main"`
- WHEN a landing renders the release workflow and the hook block
- THEN every branch guard and release trigger names `main`, and the record carries it

Verify: `cargo nextest run -E 'test(the_trunk_branch_comes_from_the_config) or test(the_line_prefix_comes_from_the_config)'`

### `git:checkout-mode-selects-where-a-topic-branch-opens` — Checkout mode selects where a topic branch opens

The checkout mode, `git.checkout_mode`, MUST be one of `linked-worktree` and `main-worktree`, MUST decide only which working tree a topic branch opens in, as the default of the helper verbs and, under the workflow guards, as whether the location guard lands, and MUST change no branch semantics: neither the branching method, nor the rebase policy, nor the merge policy. A landing MUST NOT ask for it, because it renders nothing the release process needs, and it stays a configuration value with its compiled default.

#### Scenario: The mode value is renamed in the configuration vocabulary

- GIVEN a landed target recorded under the worktree form of the checkout mode
- WHEN a newer binary reads the record and projects the blocks
- THEN the rendered routing block, the hook block, and the hook id are byte-identical to the landed ones

Verify: `cargo nextest run -E 'test(the_checkout_mode_rename_reaches_no_landed_byte)'`

### `git:integration-mode-selects-the-authority-that-squashes` — Integration mode selects the authority that squashes

The integration mode, `git.integration`, MUST be one of `local` and `forge`, MUST be a recorded landing parameter resolved from a flag, the committed configuration, a compatible record, and a compiled default of `local` in that order, and MUST change only through a landing verb. It MUST decide only which authority performs the integration onto the trunk, in the recorded merge form, and MUST change no branch semantics, no checkout mode, and no merge form. A per-execution override MUST select the other authority for one integration without writing the record. A record predating this parameter MUST resolve to `forge`, because that is the authority such a target landed.

#### Scenario: A target landed before the axis existed

- GIVEN a record at a schema below the one that carries `git.integration`
- WHEN a landing verb resolves the parameter with no flag and no configured value
- THEN it resolves `forge`, and a fresh landing with the same silence resolves `local`

Verify: `cargo nextest run -E 'test(integration) or test(params_from_a_record)'`

### `git:the-merge-form-is-a-landing-parameter` — The merge form is a landing parameter

The merge form, `git.merge_form`, MUST be one of `squash` and `rebase`, MUST be a recorded landing parameter resolved from a flag, the committed configuration, a compatible record, and a compiled default of `squash` in that order, MUST change only through a landing verb, and MUST decide only how the commits of a branch reach the trunk under either integration mode: `squash` writes one commit for the branch, and `rebase` keeps every commit of the branch with its own message. A record predating this parameter MUST resolve to `squash`, because that is the form such a target landed. Under `rebase` the forge path of `rk integrate` MUST name a request command that asks for no squash, and its guidance MUST say that every commit of the branch reaches the trunk with its own message and passes the commit-msg judgment. The key has two legal values, so `git:the-method-is-trunk-based` admits it.

#### Scenario: A target landed before the merge form existed

- GIVEN a record at a schema below the one that carries `git.merge_form`
- WHEN a landing verb resolves the parameter with no flag and no configured value
- THEN it resolves `squash`, and the landed blocks and the forge settings stay as they were

#### Scenario: A rebase target sends a branch through the forge

- GIVEN a GitLab target whose recorded merge form is `rebase`
- WHEN `rk integrate --forge <branch>` names the request command
- THEN the command carries no `--squash-before-merge`, and the guidance says that each commit reaches the trunk with its own message

Verify: `cargo nextest run -E 'test(merge_form)'`

### `git:the-release-request-integrates-at-the-forge` — The release request integrates at the forge

The release request MUST integrate at the forge in both integration modes, because merging it is the one event that authorizes the tag, the publish, the provenance, and the artifacts, and no verb MAY offer a local path to a release. The tag protections MUST be identical under both modes. On GitHub the trunk's strict required-check rule MUST hold the release request in both modes; local integration MUST admit its deliberate direct push through the repository-administrator bypass while leaving the release App governed by that rule. No landed job and no rk verb that CI runs MAY arm or merge a release request by itself, in any combination of driver, forge, integration mode, and release style, because a release happens only on the operator's order: the request stays open and collects changes until that order merges it. The one job that merges a trunk release request MUST be the merge job that `rk release merge` dispatches, which no push and no other workflow's completion reaches, and it MUST run as the release App on GitHub and as the bot on GitLab, neither of which bypasses the trunk ruleset. It MUST refuse unless the caller holds the administrator role on GitHub or the maintainer role on GitLab, because any writer can dispatch a workflow, and unless the request is open, not a draft, based on the trunk, headed from this repository, authored by the release App or the bot, still at the head and the trunk tip the dispatch names, and its required check on GitHub, or its head pipeline on GitLab, passed for that head. It MUST merge with that head pinned in the write. A release line's request keeps the merge by a person.

#### Scenario: A local-integration target reaches a release

- GIVEN a landed target whose recorded integration mode is `local`
- WHEN the release-bearing protections are resolved for it
- THEN the tag protections match a forge-integration target's, and the release still merges at the forge

#### Scenario: A release request waits for the operator's order

- GIVEN every automatic pair of driver and forge, under both integration modes and both release styles
- WHEN each renders its release automation
- THEN no job arms the release request, the one merge call is in the merge job that only a dispatch reaches, and no job wakes on another workflow completing

#### Scenario: The request moved after the operator read it

- GIVEN a merge dispatch whose head or trunk tip no longer matches the forge, or whose caller holds no administrator or maintainer role
- WHEN the merge job runs
- THEN it fails, names the proof that refused, and merges nothing

Verify: `cargo nextest run -E 'test(the_tag_floors_hold_under_both_integration_modes) or test(no_automatic_job_arms_or_merges) or test(a_merge_pipeline_runs_only_the_merge_job) or test(an_administrator_caller_merges_only_through_the_job) or test(the_merge_job_refuses_a_request_refreshed_after_the_preview) or test(the_merge_job_refuses_a_moved_base) or test(a_dispatch_by_a_non_admin_refuses)'`

### `git:the-pre-merge-commit-hook-is-the-pre-integrate-contract` — The pre-merge-commit hook is the pre-integrate contract

Release-kit MUST express the pre-integrate gate as git running the clone's `pre-merge-commit` hook through `git hook run`, with the seat's `HEAD` pointed at the trunk commit and its index and files at the branch tip, so the staged change is the squash and the project's hook manager selects its files from it natively, because git fires no hook during an integration. It MUST name no hook runner, MUST look for no hook before git runs, and MUST refuse with git's own error where the clone installs none. It MUST restore the seat's `HEAD` on every ordinary exit, MUST refuse and leave the seat as the hook left it where the hook moved `HEAD` or changed the index, and MUST refuse a seat left detached at the trunk with the branch's tree staged. Under `squash`, before it refreshes the trunk or rebases the branch, it MUST also write the squash message to a file and run `git hook run --ignore-missing commit-msg -- <file>` in the seat with the same environment, because `git commit-tree` fires no `commit-msg` hook and the squash message is the one trunk message that none judged. A clone with no such hook MUST pass. A hook that fails or rewrites the file MUST refuse with its output, naming the line, its length, and the limit where that output carries them, with the trunk, the branch, and the seat unchanged. It MUST read no hook identifier, revision, language, or test category from the target's own hook configuration, because the project owns everything outside the marked block. Release-kit MUST land no continuous-integration workflow for the project's own checks and MUST judge no parity between those checks and the hook stages.

#### Scenario: A project gates on its own hook

- GIVEN a clone whose installed `pre-merge-commit` hook runs the project's checks
- WHEN `rk integrate` runs its gate
- THEN git runs that hook once on the staged squash, rk names no hook runner, and the seat stands on its branch afterwards

#### Scenario: A clone installs no gate hook

- GIVEN a clone with no `pre-merge-commit` hook
- WHEN `rk integrate --apply` runs
- THEN it refuses with git's error and the install action, and the trunk stands where it stood

#### Scenario: The hook changes the seat

- GIVEN a `pre-merge-commit` hook that commits or stages a change
- WHEN the gate runs
- THEN the integration refuses, nothing reaches the trunk, and the seat stays as the hook left it

#### Scenario: The commit-msg hook refuses a squash title

- GIVEN a clone whose `commit-msg` hook holds a subject length of 72, and a squash message whose title runs past it
- WHEN `rk integrate <branch> -m <title> --apply` runs
- THEN it refuses naming line 1, its length, and the limit, before the rebase and the gate, and the same title passes in a clone with no `commit-msg` hook

Verify: `cargo nextest run -E 'test(the_message_hook) or test(the_gate_runs_the_installed_pre_merge_commit_hook) or test(the_gate_refuses_when_the_hook_fails) or test(the_gate_refuses_when_no_hook_is_installed) or test(the_gate_stages_the_squash) or test(the_gate_restores_the_seat_head) or test(the_gate_honors_core_hooks_path) or test(the_gate_names_no_runner) or test(a_hook_that_commits_is_refused) or test(a_hook_that_stages_a_change_is_refused) or test(a_seat_left_detached_at_the_trunk_is_refused)'`

### `git:a-check-declares-where-it-runs` — A check declares where it runs

A project MUST assign every check both a scope and a boundary moment, and the landed guidance MUST teach that assignment. Scope MUST be one of `both`, `local-only`, or `ci-only`. The moment MUST be a native `pre-commit` stage where the check has a local path, and a named remote boundary where the scope is `ci-only`, because no git hook fires a `ci-only` check. A `ci-only` check MAY be a hook, on `stages: [manual]` with `groups: [ci-only]`, and a `local-only` hook MUST carry `groups: [local-only]`, each with its reason in a comment above it, so the configuration declares the scope that CI selects by. A check classified `both` MUST have a local execution path and a remote execution path of equivalent coverage rather than identical commands, and a check that is neither a hook nor a recorded `ci-only` check is unclassified, which is a defect in the project's own policy. This rule requires nothing of release-kit's readers. The author declares a scope forward at the check, so the scope duplicates nothing and infers nothing. A parity claim that a reader derives backward from a workflow file infers intent that no file states. For that reason, `git:the-pre-merge-commit-hook-is-the-pre-integrate-contract` still refuses the parity claim, and this rule does not reintroduce it.

#### Scenario: A project puts an expensive suite on the manual stage alone

- GIVEN a project whose continuous integration invokes the default `pre-commit` stage while its expensive suite is declared on `manual` alone
- WHEN the landed guidance is read
- THEN it teaches that the two sides of the boundary must invoke the same stages, and no binary judges the project's workflow file to reach that conclusion

Verify: `cargo nextest run -E 'test(a_landed_ci_note_teaches_the_group_filter_and_never_skip) or test(a_landed_integrate_note_names_both_axes)'`

### `git:a-local-integration-is-a-transaction` — A local integration is a transaction

A local integration MUST leave the trunk where it stood unless every check passed, and MUST reach that by publishing late rather than by undoing: it MUST gate before it builds, MUST move no trunk ref before the publication, and MUST publish one commit object against the trunk tip observed before the gate ran, so a trunk that moved under the gate refuses with nothing written and no tip to restore. Where no worktree holds the trunk, it MUST publish with one compare-and-swap of the trunk ref carrying that observed tip. Where a worktree holds the trunk, it MUST re-observe the trunk and its holder immediately before the publication, refuse on any difference in either, fast-forward that worktree to the object, and then confirm that the move started at the observed tip and ended at the object, from the trunk's reflog or from the fast-forward's own report of the move in full object names, accepting only an exact match of both. Git offers no compare-and-swap for a checked-out branch that also updates its worktree. A writer outside rk can still move the trunk between the re-observation and the fast-forward. Once the fast-forward succeeded the trunk is published, and nothing after it MUST be reported as a refusal of an unchanged trunk: where a source shows the move started elsewhere, or where no source confirms the move because a reflog is missing, too short, or unreadable, the report is missing or abbreviated, or two sources disagree, the integration MUST NOT roll the trunk back or reset it, MUST report the integration as published, and MUST exit nonzero with the reason `state-drift`, naming the published object, the observed tip, and the commit the move started at or the reason the start is unconfirmed. The same holds for the fast-forward that brings a held trunk level with its remote before the gate. Where that fast-forward completed and no source confirms it, the integration refuses. Its report says that rk refreshed the trunk to its remote tip and that no integration was published. Under `squash` it MUST build that object as a squash commit no ref names, and under `rebase` it MUST build no new commit and publish the rebased branch tip, as `git:a-rebase-integration-publishes-the-branch-tip` binds. It MUST observe the branch before the gate, use that one object for both the tree it integrates and the tip its evidence certifies, and re-observe it after the gate, refusing on any movement, so the tree the gate judged is the tree that reaches the trunk. It MUST read and judge its evidence ledger before it builds anything, and MUST stage that evidence before the publication, so every fallible part of writing it happens with the trunk unmoved. It MUST apply the whole landed `commit-msg` judgment to every message it publishes onto the trunk, because the command that moves the trunk fires no hook. It MUST take a lock so a second integration in the same clone refuses rather than waits, and it MUST never push and never force-push.

#### Scenario: The trunk moves while the gate runs

- GIVEN a local integration whose trunk no worktree holds, and whose trunk advanced between the tip it observed and its publication
- WHEN the compare-and-swap runs
- THEN it refuses naming both tips, no ref moved, and the staged evidence is inert because the trunk does not reach the commit it names

#### Scenario: A held trunk moves while the gate runs

- GIVEN a local integration whose trunk is checked out in a worktree, and a gate that fast-forwards that trunk to a commit of the branch
- WHEN the publication re-observes the trunk and its holder
- THEN it refuses naming both tips, the trunk stays where the gate left it, and nothing is written

#### Scenario: A held trunk's move cannot be confirmed

- GIVEN a local integration whose held trunk's reflog holds one entry after the fast-forward, as a reftable reflog does after an expiry with ordinary logging off
- WHEN the publication reads the move back
- THEN the fast-forward's own full-name report confirms it and the integration succeeds, and where neither the reflog nor that report confirms it, the integration reports the publication, exits nonzero with `state-drift`, and says the start of the move is unconfirmed, never that the trunk stands where it stood

#### Scenario: The trunk is checked out while the gate runs

- GIVEN a local integration whose trunk no worktree held at the observation, and a gate that checks the trunk out in a new worktree
- WHEN the publication re-observes the trunk and its holder
- THEN it refuses naming the new holder, and the trunk and that worktree stay where they were

#### Scenario: The branch advances while the gate runs

- GIVEN a local integration whose branch takes another commit after the gate passed
- WHEN the branch is re-observed
- THEN it refuses naming both tips, because the gate judged a tree that is no longer the branch's, and nothing reached the trunk

#### Scenario: A prune reads the evidence a refused publication staged

- GIVEN the ledger entry that refusal left behind
- WHEN a prune verb reads it
- THEN it ignores the entry and the branch keeps everything, because the proof is the trunk carrying the work and never the ledger saying so

Verify: `cargo nextest run -E 'test(integrate)'`

### `git:a-rebase-integration-publishes-the-branch-tip` — A rebase integration publishes the branch tip

Where the recorded merge form is `rebase`, a local integration MUST rebase the branch on the trunk tip, run the gate of `git:the-pre-merge-commit-hook-is-the-pre-integrate-contract`, refuse when the branch moved during the gate, judge the message of every commit between the trunk and the branch tip with the whole landed `commit-msg` judgment and run no `commit-msg` hook on them, because each passed the hooks of its seat when it was made, refuse a commit whose subject starts with `fixup!`, `squash!`, or `amend!` with the `git rebase --autosquash` command that folds it, and move the trunk to the branch tip by the publication of `git:a-local-integration-is-a-transaction`, writing no new commit. Its rebase MUST flatten every merge and move no other ref, whatever the Git configuration asks, and the published range MUST hold no merge commit, whatever the Git configuration: the range is read back before the publication, and a merge commit in it refuses with the trunk unmoved. Its ledger entry MUST name the branch tip as the integrated commit, and it MUST refuse a trunk message given with `-m`, because every commit keeps its own message.

#### Scenario: A branch of three commits integrates by rebase

- GIVEN a local target whose recorded merge form is `rebase`, and a branch of three commits behind the trunk tip
- WHEN `rk integrate <branch> --apply` runs
- THEN the trunk carries the same three commits in order with their own messages, no merge commit, and a tip equal to the branch tip, and the ledger entry names that tip

#### Scenario: The clone asks every rebase to keep merges

- GIVEN the same target, whose Git configuration sets `rebase.rebaseMerges` and `rebase.updateRefs`, a branch that merged a side branch with valid messages, and a second branch at a commit of the range
- WHEN `rk integrate <branch> --apply` runs
- THEN the trunk carries a range with no merge commit, the second branch does not move, and a range that still held a merge would refuse with the trunk unmoved

#### Scenario: One commit of the branch fails the judgment

- GIVEN the same target, and a branch whose second commit carries agent attribution or a `fixup!` subject
- WHEN `rk integrate <branch> --apply` runs, or runs with `-m`
- THEN it refuses naming that commit, with the fold command for a `fixup!` subject, or naming `-m`, and the trunk does not move

Verify: `cargo nextest run -E 'test(rebase_integrate)'`

### `git:a-local-integration-warns-of-an-uncounted-release` — A local integration warns of an uncounted release

When a local integration previews or applies a trunk message that states release intent (a `feat` or `fix` type, a breaking `!`, or a `BREAKING CHANGE` footer) under a record naming an automatic release whose driver's bot attributes a commit to a package by the files it changes, and the squash changes no path that driver's credential-free listing prints for the sole package rooted at the target, `rk integrate` MUST warn before its gate that the bot will neither list the commit in the changelog nor count it toward a release, and MUST name both fixes: change a file the package ships, or retype the message with a type that states no release intent. The warning MUST leave the transaction exactly as it runs without it, and a listing that cannot run, another workspace shape, or another driver MUST leave the integration silent, because a warning built on an unproved listing teaches the operator to ignore it. The Rust driver is the one such driver: release-plz reads `cargo package --list`. The bash and python drivers release through the rk engine. Its git-cliff counts every commit on the base, whatever files the commit changes, so these drivers never warn.

#### Scenario: A feature changes only excluded files

- GIVEN a record whose release driver is `rust`, and a `feat` message whose squash changes only paths the crate excludes
- WHEN `rk integrate` previews or applies it
- THEN it warns naming the changelog, the release, and both fixes, and the preview writes nothing while the apply still integrates

#### Scenario: Nothing proves the commit uncounted

- GIVEN the same target whose `cargo package --list` fails, or a `docs` message, or a record naming another driver
- WHEN `rk integrate` runs
- THEN no warning is printed and the integration's outcome is unchanged

Verify: `cargo nextest run -E 'binary(cli) and (test(integrate_warns) or test(integrate_stays_silent))'`

### `git:git-and-forge-terms-stay-explicit` — Git and forge terms stay explicit

Shared prose MUST say pull request or merge request, forge-specific prose MUST use its own forge's term, prose MUST write Git workflow, CI workflow, and release workflow in full rather than a bare workflow, and only internal code MAY name the common review unit `ForgeRequest`.

#### Scenario: A chapter names the review unit for both forges

- GIVEN a method chapter describing how a change reaches the trunk
- WHEN it names the review unit
- THEN it says pull request or merge request, and no served document carries `ForgeRequest`

Verify: `rg -ln 'ForgeRequest' method bindings runbooks forges skills skill-shared blocks guidance && exit 1 || exit 0`

### `git:concurrent-pull-and-merge-requests-carry-the-tested-trunk` — Concurrent pull and merge requests carry the tested trunk

A merge MUST carry the trunk it was tested against. On GitHub, the protection domain enforces it through `protection.strict_required_status_checks` in both integration modes, wherever a forge gate lands. A target where no forge gate lands merges no request at the forge. A local integrator's repository-administrator role MAY bypass the ruleset carrying that rule for the deliberate trunk push, but the release App MUST NOT be a bypass actor, so its stale release request remains refused. That bypass MUST NOT reach the deletion and force-push rules, which a bypass actor would otherwise excuse along with the rest of its ruleset, so they hold in a ruleset of their own. On GitLab, the protection domain enforces freshness through `protection.gitlab.merge_method = "ff"`, so a rebase is part of the GitLab path. The protection domain owns both mappings. This convention refuses a merge queue on GitHub, because the landed CI workflows carry no `merge_group` trigger. A queued merge waits on a check that never reports.

#### Scenario: The two forges enforce one rule

- GIVEN a GitHub target whose strict policy is false and a GitLab target whose merge method is not `ff`
- WHEN `rk setup check` runs on each
- THEN `protect-trunk` faults on both, each naming its own forge's setting

#### Scenario: A local release request becomes stale

- GIVEN a locally integrated GitHub target whose administrator advanced the trunk after the release request's check passed
- WHEN a merge of the release request is attempted as the release App
- THEN the strict required-check rule refuses it because the App is not the repository-administrator bypass actor, and the request stays open

#### Scenario: The local integrator rewrites the trunk

- GIVEN the same target, whose administrator bypasses the ruleset carrying the request rules
- WHEN that administrator force-pushes or deletes the trunk
- THEN the safety ruleset refuses it, because the bypass names no actor there

Verify: `cargo nextest run -E 'test(a_loose_status_check_policy_faults) or test(the_merge_queue_fault_names_its_consequence) or test(the_strict_status_check_policy_holds_the_shape) or test(a_local_trunk_excuses_the_request_rules_and_never_the_safety_rules)'`
