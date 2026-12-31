# 01 — Invariants

What holds in every binding. A tool that cannot satisfy one of these is disqualified, whatever else it offers.

## The committed version leads

One committed file states the version, and the tag mirrors it. The bot bumps that file deterministically; a tag is derived, never authored. A tool that cannot bump the committed file — one that only tags — inverts the source of truth and is out.

Under semantic versioning before 1.0.0, the minor position is the breaking position: `0.y` to `0.(y+1)` is a breaking release, and `0.y.z` to `0.y.(z+1)` is not. Intent capture and the bot's bump rules follow that mapping until the project commits to 1.0.0.

## The first publish is manual where the registry asks for it

On crates.io, trusted publishing attaches to a package that already exists in the registry, so the first version is published by hand with a token scoped to publishing new versions of exactly this package, on the shortest expiry offered, and revoked as soon as the automated path is proven. That version is the placeholder 0.0.1, so that automation publishes and tags the first real one. PyPI takes a trusted publisher before the first upload, so on python automation publishes the first version too.

## The publish workflow is named once

The registry's trusted-publisher registration matches the repository owner, the repository name, and the workflow filename. It is branch-agnostic: changing the trigger branch needs no reconfiguration, and renaming the file breaks publishing silently until the next release attempt.

One workflow file publishes, and only that file carries the OIDC token permission. The artifact builder is a different workflow on a different trigger and is never registered: artifact generators claim generic filenames, so the publish workflow is named for the tool that performs the publish.

## A published version is immutable

The registry refuses a second upload of the same version, and a moved tag serves two artifacts under one name. A defect ships as the next version, and the defective one is withdrawn so new consumers stop resolving to it. [Recovery](./04-recovery.md) owns the sequence.

A pushed release tag starts the publish, so only the release actors create one: the repository administrator and the release bot. On GitHub, the creation rule sits in a ruleset of its own that names both, beside the immutable ruleset that names nobody.

## Git and trunk-based development are requirements

Every target is a non-bare Git repository with one main working tree, and trunk-based development is the one development method: one configured trunk receives short-lived topic branches, each validated and merged with no merge commit. Neither is a parameter, so the target configuration carries no key that selects either. What varies per target is recorded under `[git]`: the trunk's name, the checkout mode that says where a topic branch opens, `linked-worktree` or `main-worktree`, the integration mode that says which authority carries a branch onto the trunk, `local` or `forge`, and the merge form that says how its commits arrive, `squash` or `rebase`. A checkout mode changes the working tree a branch uses and nothing about branching, rebasing, or merging. [The Git specification](../_docs/specs/SPEC-git.md) binds these rules, and [integration](./12-integration.md) owns the second axis.

## The trunk takes one validated integration at a time

An implementation reaches the trunk through a short-lived branch that passed every gate the project declared, and the history stays linear. The merge form the project records in `git.merge_form` says how: `squash` writes one commit for the branch, so one implementation is one commit, and `rebase` rebases the branch on the trunk tip and fast-forwards the trunk to it, so every commit of the branch arrives with its own message. The trunk takes no merge commit, no force-push, and no deletion. Every commit that reaches the trunk passes the commit-msg judgment, whichever form carries it. The recorded integration mode chooses who performs the merge: the forge, behind a pull request or a merge request carrying the named passing check, or the checkout, through `rk integrate`, which runs the same gates before it moves the trunk. Forge integration names no bypass actor. On GitHub, local integration names only the repository-administrator role so the deliberate trunk push can bypass the request rule while every integration, including the release App, remains governed; on GitLab, the maintainer push level carries the equivalent authority split. Deletion and force-push protection hold against every actor in both modes, which is why GitHub carries them in a second ruleset: a bypass is recorded on a ruleset and excuses every rule in it, so the one that may be bypassed and the one that may not are separate objects.

The trunk's name is the project's own. `master` is the default, and a project states another in `git.trunk` in its committed configuration; the landing renders that name into every artifact that names a branch, and records it, so the binary and the landed bytes cannot disagree about which branch is the trunk.

## A forge-integrated trunk merges through a checked request

Where the recorded integration mode is `forge`, the trunk takes no direct push at all: every change arrives through a request that carries the named passing check, tested against the trunk it merges into. Review policy above that floor is the project's to raise and never to lower. Who may merge such a request is the project's choice too: a project can let its own merge identity, such as an agent, merge a request that carries the check, and the request and the check still bind it. That identity follows the integration mode. Under local integration the checkout integrates, so the forge rules give it nothing. A guard against its pushes is not a forge rule, and it lives outside the forge, for example in a gateway that refuses them. A locally integrated GitHub trunk keeps the same request and strict required-check rules; the repository administrator alone bypasses the ruleset holding them, for the direct push this mode exists to make. That bypass does not include the release App, so its request still carries the tested trunk atomically, and it does not reach the deletion and force-push rules, which hold in a ruleset naming nobody.

## Only the release actors change the release refs

The operator alone updates the trunk, apart from the merge identity that a forge-integrated project admits for checked requests, and the release bot merges the release request that the operator orders. Beside the administrator, the release bot alone creates a release tag and writes a release line or the branch of a release request. Every other identity with write access is refused there, an automation of the project's own included, so that automation acts as an identity of its own and never as the bot. On GitHub, each restriction is a ruleset of its own, for the reason the safety ruleset states: a bypass excuses every rule of its ruleset. The trunk update rule sits in an updates ruleset that names the administrator and the release App, and under forge integration the merge Apps that the project names in `setup.merge_apps`. The release App merges with an explicit bypass of that rule alone, and the request rule and the required checks still bind it. On GitLab, each of these refs takes a push, a merge, or a creation at Maintainer alone, and the release bot holds Maintainer. A forge-integrated project can lower the trunk merge to Developer, which the required pipeline still binds. The bot secrets reach only a job on these refs.

The release request integrates at the forge in both modes. Merging it is the only event that authorizes the tag, the publish, the provenance, and the artifacts, so a local-integration target still owns every protection that request rides through.

## A protection carries a name and a policy

The name is the project's. release-kit reads it from the committed configuration without judgment, because what a project calls its trunk, its rulesets, or its release lines makes no invariant here true or false.

The policy is the method's. The same file carries it as a key with a floor. A value below a floor is refused by name, and the refusal names the key, the floor, and this chapter. A value above a floor is the project being stricter than the method asks, which the method permits: every floor here states a minimum and none states a maximum.

## The trunk is always releasable

Any trunk commit can be released, at any moment, because unfinished work ships dark: a feature flag keeps incomplete code out of every execution path, and a change too large to flag proceeds by branch by abstraction. A habit that needs a stabilization branch to make the trunk trustworthy is treating the symptom; the check that gates every merge is what makes the trunk trustworthy.

## A release line flows one direction

Where an older line exists, changes reach its `release/<major>.<minor>` branch from the trunk by cherry-pick, and nothing merges back: a fix lands on the trunk first, then crosses alone. A tag outlives its branch — the branch is deleted once its tags pin the commits, never merged to die. A candidate on a line, `v<version>-rc.<n>`, is a prerelease a human validates before the stable release. A resolver skips a prerelease by default, so a candidate never shadows the version it precedes.

## Enforcement is a separate switch

Configuring a trusted publisher permits OIDC publishing; requiring trusted publishing rejects every token publish. Enforcement is turned on only after one automated release has proven the OIDC path, and it is what an emergency hand-publish must first turn off — [recovery](./04-recovery.md) carries that conflict.

## Provenance rides the publish identity

Trusted publishing answers who may publish. A build attestation answers what was built, binding the artifact's digest to the workflow, repository, and commit that produced it. These are two questions, and configuring the first does not answer the second: a channel that authenticates the upload and stores no attestation leaves a consumer nothing to verify.

The identity that authorizes the publish is what signs the artifacts, in the same run that built them. A binding takes the provenance its channel already offers, by default and without ceremony, and never stands up a second signing scheme with its own keys and its own rotation to compensate.

The build that signs is itself pinned by digest. A provenance statement is only as good as the run that mints it, and a workflow step referenced by a movable tag lets whoever moves the tag swap the code holding the signing identity; every action a landed workflow executes — the attest step included — is therefore referenced by a full commit SHA, with the readable tag kept beside it as the discovery ref and both recorded in the pinned-tool registry. Movement of a discovery ref is an update signal the pinned commit already contains, never by itself evidence of an attack. The rule reaches the workflow a tool generates from a landed configuration and not only the workflows the landing writes, because the forge executes the generated file: where the generator is not installed, the two are compared directly, and a configuration whose pins never reached the generated workflow is a hole rather than a formality.

The floor is a build-provenance attestation over every artifact a consumer downloads. It is provenance and not safety: it says where a file came from, never that the code in it is sound. Where a channel offers no attestation at all, the binding states that rather than letting checksums imply a guarantee they do not carry. The level each channel reaches is named rather than left ambiguous: GitHub artifact attestations and GitLab's signed runner statement are both SLSA Build Level 2, and Build Level 3 stays out of reach on either builder — it requires provenance the build's own steps cannot forge, signing material they cannot reach, and isolated, ephemeral build environments, which an ordinary workflow on either platform does not get.
