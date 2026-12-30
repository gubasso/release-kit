# Maintenance Specification

<!--TOC-->

- [Purpose](#purpose)
- [Requirements](#requirements)
  - [`maintenance:gone-is-a-candidate-not-proof` — Gone is a candidate, not proof](#maintenancegone-is-a-candidate-not-proof--gone-is-a-candidate-not-proof)
  - [`maintenance:a-checked-out-branch-is-never-pruned` — A checked-out branch is never pruned](#maintenancea-checked-out-branch-is-never-pruned--a-checked-out-branch-is-never-pruned)
  - [`maintenance:forge-unavailability-never-authorizes-deletion` — Forge unavailability never authorizes deletion](#maintenanceforge-unavailability-never-authorizes-deletion--forge-unavailability-never-authorizes-deletion)
  - [`maintenance:a-preview-precedes-every-deletion` — A preview precedes every deletion](#maintenancea-preview-precedes-every-deletion--a-preview-precedes-every-deletion)
  - [`maintenance:a-report-closes-only-on-what-is-still-owed` — A report closes only on what is still owed](#maintenancea-report-closes-only-on-what-is-still-owed--a-report-closes-only-on-what-is-still-owed)
  - [`maintenance:the-workflow-mode-is-a-landing-parameter` — The workflow mode is a landing parameter](#maintenancethe-workflow-mode-is-a-landing-parameter--the-workflow-mode-is-a-landing-parameter)
  - [`maintenance:worktree-mode-guards-the-main-checkout` — Worktree mode guards the main checkout](#maintenanceworktree-mode-guards-the-main-checkout--worktree-mode-guards-the-main-checkout)
  - [`maintenance:local-integration-guards-the-trunk` — Local integration guards the trunk](#maintenancelocal-integration-guards-the-trunk--local-integration-guards-the-trunk)
  - [`maintenance:branches-mode-refuses-nothing` — Branches mode refuses nothing](#maintenancebranches-mode-refuses-nothing--branches-mode-refuses-nothing)
  - [`maintenance:a-worktree-path-derives-from-project-and-branch` — A worktree path derives from project and branch](#maintenancea-worktree-path-derives-from-project-and-branch--a-worktree-path-derives-from-project-and-branch)
  - [`maintenance:a-worktree-is-removed-before-its-branch` — A worktree is removed before its branch](#maintenancea-worktree-is-removed-before-its-branch--a-worktree-is-removed-before-its-branch)
  - [`maintenance:one-merge-proof-authorizes-both-removals` — One merge proof authorizes both removals](#maintenanceone-merge-proof-authorizes-both-removals--one-merge-proof-authorizes-both-removals)
  - [`maintenance:a-prune-report-covers-cleanup-not-inventory` — A prune report covers cleanup, not inventory](#maintenancea-prune-report-covers-cleanup-not-inventory--a-prune-report-covers-cleanup-not-inventory)
  - [`maintenance:an-unobservable-branch-is-never-a-candidate` — An unobservable branch is never a candidate](#maintenancean-unobservable-branch-is-never-a-candidate--an-unobservable-branch-is-never-a-candidate)
  - [`maintenance:a-dirty-or-locked-worktree-is-never-removed` — A dirty or locked worktree is never removed](#maintenancea-dirty-or-locked-worktree-is-never-removed--a-dirty-or-locked-worktree-is-never-removed)
  - [`maintenance:a-branch-deletion-is-compare-and-swap` — A branch deletion is compare-and-swap](#maintenancea-branch-deletion-is-compare-and-swap--a-branch-deletion-is-compare-and-swap)
  - [`maintenance:a-line-is-cut-from-an-explicit-base` — A line is cut from an explicit base](#maintenancea-line-is-cut-from-an-explicit-base--a-line-is-cut-from-an-explicit-base)
  - [`maintenance:a-line-is-never-retired-before-its-tags` — A line is never retired before its tags](#maintenancea-line-is-never-retired-before-its-tags--a-line-is-never-retired-before-its-tags)
  - [`maintenance:the-reminder-is-silent-on-a-binary-that-cannot-prune` — The reminder is silent on a binary that cannot prune](#maintenancethe-reminder-is-silent-on-a-binary-that-cannot-prune--the-reminder-is-silent-on-a-binary-that-cannot-prune)
  - [`maintenance:a-foreign-hook-is-never-clobbered` — A foreign hook is never clobbered](#maintenancea-foreign-hook-is-never-clobbered--a-foreign-hook-is-never-clobbered)
  - [`maintenance:the-reminder-never-blocks-a-pull` — The reminder never blocks a pull](#maintenancethe-reminder-never-blocks-a-pull--the-reminder-never-blocks-a-pull)

<!--TOC-->

## Purpose

Rules governing the local-repository housekeeping the release convention leaves behind: the two local resources a merge retires in every clone — branches and the worktrees that seat them — the `rk branches prune` and `rk worktree` verbs that report and retire them, the workflow mode that decides which desk-level guards the landing renders, and the post-merge reminder hook `rk setup step branch-reminder` installs. Its subject is the operator's own clone — local refs, local worktrees, local hooks — which is neither calling a remote API on the operator's behalf, `SPEC-forge-setup.md`, nor deciding what a landing writes into a target, `SPEC-landing.md`; the one forge call here reads proof and configures nothing, and the mode's record and rendering mechanics belong to the landing while the rules the rendered guards enforce belong here. No adopting project adopts this spec: a project cannot violate a rule about how `rk` behaves and cannot run the verification. The upstream documentation behind these rules is in `../reference/REFERENCE-maintenance-sources.md`.

## Requirements

### `maintenance:gone-is-a-candidate-not-proof` — Gone is a candidate, not proof

When `rk branches prune --apply` deletes a branch, the deletion MUST rest on one of exactly three proofs, never on the gone upstream alone: a merged request whose recorded head equals the branch's tip, a locally recorded integration whose recorded branch tip equals it and whose recorded commit the trunk reaches, or a trunk that reaches the branch's current tip after the branch moved from the commit its reflog's creation entry records. A branch carrying none of them MUST be kept, and a report MUST name which proof retired each branch. Under `local` integration no branch reaches the forge, so the gone-upstream signal is absent and the report MUST say that rather than present an empty candidate set.

A branch has no upstream of its own when none is set or when its upstream is the trunk. No local signal shows its merge at the forge. Under `--verify` and `--apply`, both prune verbs MUST ask the forge about such a branch once, by its tip. They MUST ask only when no local proof covers the tip, the branch is not protected, and its creation entry names a commit other than the tip. A merged request with that exact head is the proof, and every guard still applies. An answer without one means work in progress, so the branch stays and gives no row.

#### Scenario: A squash-merged branch with no upstream of its own

- GIVEN a branch with no upstream whose request the forge squash-merged at exactly its tip
- WHEN `rk branches prune --apply` runs
- THEN the merged request retires the branch, and a branch whose tip no merged request records stays with no row

#### Scenario: A branch advanced after its local integration

- GIVEN a branch integrated locally at commit A whose tip then moved to B
- WHEN `rk branches prune --apply` runs
- THEN the evidence records A, the tip is B, no proof covers B, and the branch stays

#### Scenario: A branch advanced after its request merged

- GIVEN a branch whose request merged at commit A, whose local tip moved to B, and whose remote branch the forge then deleted
- WHEN `rk branches prune --apply` runs
- THEN the merged request records A, the tip is B, no proof covers B, and the branch stays

Verify: `cargo nextest run -E 'binary(cli) or test(reachable_tip)'`

### `maintenance:a-checked-out-branch-is-never-pruned` — A checked-out branch is never pruned

The prune verb MUST keep the current branch, a branch checked out in any worktree, the trunk, and every `release/*` line out of the candidate set, whatever their upstreams say.

#### Scenario: A gone branch is checked out in a linked worktree

- GIVEN a branch whose upstream is gone and whose checkout lives in a linked worktree
- WHEN `rk branches prune --apply` runs
- THEN the branch is reported worktree-bound with its worktree path and is not deleted, because its worktree owns the cleanup

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:forge-unavailability-never-authorizes-deletion` — Forge unavailability never authorizes deletion

If the forge cannot answer for a candidate that no local proof covers, then the prune verb MUST report that candidate as unknown and keep it, in every mode. The same holds for a branch with no upstream of its own that the verb asked about. If no gone candidate needs the forge and the verb cannot resolve the forge, the repository, or the forge CLI, the run MUST warn once with the count and the reason. It MUST still prune on the local proofs.

#### Scenario: The forge is down during an apply

- GIVEN two candidates, one the forge confirms before the outage and one it cannot answer for
- WHEN `rk branches prune --apply` runs
- THEN the confirmed branch is deleted, the unanswered branch is kept and reported unknown, and the exit stays 0

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:a-preview-precedes-every-deletion` — A preview precedes every deletion

The prune verbs MUST delete nothing without `--apply`, and a report MUST state what `--apply` removes and what it keeps with the reason, and MUST name no actor, because the tool does not know who runs it, and who acts is the project's own rule.

#### Scenario: The post-merge report is read

- GIVEN a report the reminder hook printed after a pull
- WHEN its reader reads it
- THEN it names each branch that `--apply` deletes and each one it keeps with the reason, and no line names an operator or an agent

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:a-report-closes-only-on-what-is-still-owed` — A report closes only on what is still owed

The closing operator line MUST ride the reported rows, never the mode: it prints while at least one row still names a move the operator may make — every kept, candidate, judged, and failure row, and a finished row whose detail reports residue — and it MUST drop from an apply that finished everything it named and from an empty report, and every failure row's detail MUST name its recovery.

#### Scenario: An apply finishes everything it named

- GIVEN one confirmed branch and its apply deleting it cleanly
- WHEN the report renders
- THEN no row still names a move, and the report closes without the operator line

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:the-workflow-mode-is-a-landing-parameter` — The workflow mode is a landing parameter

The working-copy mode MUST be recorded in the manifest, rendered into the landed hook block where the target selects the workflow guards, reported by every parameter-bearing report, judged by `rk status --check`, and taken from committed configuration or an invocation flag by the landing verbs; a record predating the field MUST read as `branches`, and adoption with neither configuration nor a flag answering the mode MUST default to `branches`, so no upgrade or adoption ever imposes a guard the project did not choose.

#### Scenario: A pre-mode record upgrades

- GIVEN a target whose record predates the workflow parameter
- WHEN `rk upgrade --apply` runs
- THEN the rewritten record states `branches`, and the landed blocks carry no worktree guard

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:worktree-mode-guards-the-main-checkout` — Worktree mode guards the main checkout

Where the target selects the workflow guards, in the worktree mode the landed hook block MUST refuse every commit in the main checkout, detached HEAD included — the trunk through the trunk guard under either integration mode, everything else through the location guard — and MUST pass every linked worktree by topology; the mirror is desk-level, honest about `--no-verify`, and its one named escape is the `local-only` group that the block puts both guards in and whose CI filter the block's comment states.

#### Scenario: The main checkout tries a detached commit

- GIVEN a worktree-mode target's main checkout on a detached HEAD
- WHEN the location guard runs at commit time
- THEN it refuses, naming `rk worktree add` as the way to a seat

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:local-integration-guards-the-trunk` — Local integration guards the trunk

Where the target selects the workflow guards under local integration, the landed hook block MUST carry `no-commit-to-branch` for the trunk at the pre-commit stage and two pre-push guards, one that refuses a force push to the trunk and one that refuses a push carrying a merge commit onto the trunk, in either checkout mode, because `rk integrate` is the one writer of the trunk and it moves the trunk with no commit hook.

#### Scenario: A hand commit on a workflow-only trunk

- GIVEN a target landed with `--workflow-only`, its hooks installed, and the main checkout on the trunk
- WHEN the operator commits there, and then integrates a branch with `rk integrate <branch> --apply`
- THEN the commit refuses at the pre-commit stage naming the trunk, and the integration still moves the trunk

#### Scenario: A rewrite reaches the trunk push

- GIVEN the same target, whose trunk carries a merge commit or rewinds an earlier trunk tip
- WHEN the operator pushes the trunk
- THEN the pre-push guards refuse, naming the merge commit or the force push

Verify: `cargo nextest run -E 'test(workflow_only)'`

### `maintenance:branches-mode-refuses-nothing` — Branches mode refuses nothing

In the branches mode the landed blocks MUST carry no location guard, and the worktree verbs MUST behave identically in both modes, so both working-copy forms work and the mode gates only what the landed blocks render.

#### Scenario: A branches-mode project uses a worktree

- GIVEN a branches-mode target and a branch seated through `rk worktree add`
- WHEN work proceeds in the main checkout and the worktree alike
- THEN nothing refuses either form, and `rk worktree prune` retires the merged worktree the same way

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:a-worktree-path-derives-from-project-and-branch` — A worktree path derives from project and branch

`rk worktree add` MUST derive the path as the sibling `../<project>@<flattened branch>` with `@` separating the two halves and every `/` in the branch flattened to `-`, MUST refuse a collision by name and never suffix silently, MUST refuse a branch whose standing seat is off the derived path with `git worktree move` named as the move, and an off-path worktree MUST be reported by `rk worktree list` and never refused.

#### Scenario: Two branches flatten to one directory

- GIVEN a seated `feat/a-b` and a request to seat `feat/a/b`
- WHEN `rk worktree add feat/a/b --apply` runs
- THEN it refuses naming the occupying branch, and nothing is created

#### Scenario: A branch stands seated off the derived path

- GIVEN a branch seated at a path the derivation does not produce
- WHEN `rk worktree add <branch> --apply` runs
- THEN it refuses naming `git worktree move` as the move, and nothing is created

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:a-worktree-is-removed-before-its-branch` — A worktree is removed before its branch

`rk worktree prune --apply` MUST remove the worktree before deleting its branch, with each outcome independent: a failed removal MUST leave the branch and its configuration untouched, and a branch that outlives its removed worktree MUST be reported truthfully with `rk worktree add <branch> --apply` named as the recovery.

#### Scenario: Dirt makes git refuse the removal

- GIVEN a confirmed worktree whose removal git refuses
- WHEN the apply runs
- THEN the row reports the failure with its recovery, and the branch and its configuration survive whole

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:one-merge-proof-authorizes-both-removals` — One merge proof authorizes both removals

The worktree prune MUST rest on the same predicate as the branch prune — a merged request whose recorded head equals the branch's tip, with or without an upstream, a locally recorded integration whose recorded branch tip equals it and whose recorded commit the trunk reaches, or a trunk that reaches the branch's current tip after the branch moved from the commit its reflog's creation entry records — and MUST re-observe at the moment of action: a tip, a lock, or dirt that arrived after verification keeps the worktree, and a forge that cannot answer keeps everything no local proof covers. The third proof holds after a local rebase integration, a GitLab fast-forward merge, and a hand `git merge --ff-only`, and needs no forge answer. Its creation entry is the reflog entry whose old object ID is all zeros; where none survives, because the reflog is missing or partly expired, the third proof is unavailable, so a fresh branch at the trunk tip keeps its worktree. A GitHub rebase merge writes new commits, so the trunk does not reach the tip there, and the merged request stays the proof. A proof of one kind MUST NOT stand in for another, and evidence recorded for one branch MUST NOT confirm another.

#### Scenario: The tip moves between verification and the apply

- GIVEN a worktree the forge confirmed whose branch then advanced
- WHEN `rk worktree prune --apply` acts
- THEN the re-observation keeps the worktree and nothing is removed

#### Scenario: A branch fast-forwarded by hand

- GIVEN a linked worktree whose branch the operator fast-forwarded onto the trunk with `git merge --ff-only`, with no ledger entry and no request
- WHEN `rk worktree prune --apply` and then `rk branches prune --apply` run
- THEN the worktree and then the branch are removed, each report names the reachable tip as the proof, and a branch whose tip the trunk does not reach stays

#### Scenario: A GitHub request merged by rebase

- GIVEN a branch whose GitHub request merged by rebase, so the trunk carries its commits under new SHAs
- WHEN `rk branches prune --apply` runs
- THEN the trunk does not reach the branch tip, and the merged request whose recorded head equals that tip retires the branch

Verify: `cargo nextest run -E 'binary(cli) or test(reachable_tip)'`

### `maintenance:a-prune-report-covers-cleanup-not-inventory` — A prune report covers cleanup, not inventory

A `rk worktree prune` row MUST exist only for a stale record, a worktree whose branch observation is gone or missing, or a worktree whose branch a proof covers or the forge could not answer for — never for the main worktree or a healthy linked one; inventory is `rk worktree list`'s. This is what lets the quiet form be silent in a healthy clone, which the reminder's clean-clone guarantee rests on. The preview of both prune verbs MUST stay offline. Its `next` entry for `--verify` MUST count the branches with no upstream of their own that a verify asks about, and MUST NOT give them rows.

#### Scenario: A healthy clone with one active seat

- GIVEN a main checkout and one linked worktree on a live branch
- WHEN `rk worktree prune --quiet` runs
- THEN it prints nothing

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:an-unobservable-branch-is-never-a-candidate` — An unobservable branch is never a candidate

A worktree whose branch observation is missing or malformed MUST be kept with the reason naming the missing observation, and a branch inventory that does not parse at all MUST refuse the run before any judgment.

#### Scenario: A seat whose branch ref vanished

- GIVEN a linked worktree whose branch the branch listing no longer covers
- WHEN `rk worktree prune` runs
- THEN the row is kept naming the missing observation, and nothing is guessed into a candidate

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:a-dirty-or-locked-worktree-is-never-removed` — A dirty or locked worktree is never removed

The prune MUST keep a dirty worktree — untracked files count — and MUST keep a locked one unconditionally, missing directory included: a lock is someone's statement, and `rk` never unlocks.

#### Scenario: A locked record whose directory is gone

- GIVEN a locked worktree record whose directory was deleted by hand
- WHEN `rk worktree prune --apply` runs
- THEN the record is kept intact, and only unlocked missing-directory records clear

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:a-branch-deletion-is-compare-and-swap` — A branch deletion is compare-and-swap

Every branch deletion in both prune verbs MUST go through one shared helper: `git update-ref -d` carrying the verified tip, then the `branch.<name>` configuration cleanup, so a tip that moved is refused rather than lost and a reused name inherits nothing stale.

#### Scenario: The tip moves inside the residual window

- GIVEN a verified tip the branch no longer holds
- WHEN the shared deletion runs
- THEN the compare-and-swap refuses, and the branch and its work survive

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:a-line-is-cut-from-an-explicit-base` — A line is cut from an explicit base

`rk lines open` MUST require an explicit base and MUST NOT fall back to the trunk's tip, because a line is a snapshot of a chosen commit and a tip-cut line silently ships whatever landed that morning.

#### Scenario: A line is opened with no base

- GIVEN a request to open `release/1.1` with no `--base`
- WHEN `rk lines open 1.1` runs
- THEN it refuses naming the flag and the tag form the chapter recommends, and nothing is created

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:a-line-is-never-retired-before-its-tags` — A line is never retired before its tags

`rk lines retire` MUST refuse while any commit the line holds and the trunk does not is unreachable from the line's tags, and MUST leave the remote branch's deletion to the operator, because a tag is what keeps a line's commits reachable after its branch dies and an untagged retirement garbage-collects the line.

#### Scenario: A line's tip is untagged

- GIVEN `release/1.1` whose tip cherry-pick landed after the last `v1.1.z` tag
- WHEN `rk lines retire 1.1 --apply` runs
- THEN it refuses naming the commits no tag reaches, the seat and both branches survive, and the report names tagging as what would make the retirement safe

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:the-reminder-is-silent-on-a-binary-that-cannot-prune` — The reminder is silent on a binary that cannot prune

The installed hook MUST print nothing when the `rk` on the `PATH` does not carry the verb it is about to call, and MUST probe each verb separately, so a missing binary, one too old for a verb, and one that renamed it all fail identically and silently while a capable verb's own diagnostics still reach the operator.

#### Scenario: A clone's rk predates a verb

- GIVEN a clone carrying the reminder on a host whose `rk` predates `rk worktree prune`
- WHEN a pull merges
- THEN the hook runs the capable verb, prints nothing for the incapable one, and exits 0

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:a-foreign-hook-is-never-clobbered` — A foreign hook is never clobbered

If a post-merge hook without the release-kit marker exists, then `rk setup step branch-reminder` MUST refuse and leave the file's bytes unchanged.

#### Scenario: A husky-managed hooks directory holds its own post-merge hook

- GIVEN `core.hooksPath` naming a directory whose `post-merge` carries no release-kit marker
- WHEN the step applies
- THEN it refuses, names the manual merge as the way forward, and the existing hook keeps its bytes

Verify: `cargo nextest run -E 'binary(cli)'`

### `maintenance:the-reminder-never-blocks-a-pull` — The reminder never blocks a pull

The installed hook MUST exit 0 whatever happens inside it, and MUST print nothing when the clone holds no gone branch.

#### Scenario: The rk binary is uninstalled after the hook landed

- GIVEN a clone carrying the reminder hook on a host where `rk` left the `PATH`
- WHEN a pull merges
- THEN the hook finds no `rk`, prints nothing, and exits 0

Verify: `cargo nextest run -E 'kind(lib)'`
