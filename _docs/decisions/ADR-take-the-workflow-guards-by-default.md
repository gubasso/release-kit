# Take the workflow guards by default

## Context and Problem Statement

The workflow guards were off for a first landing, because a release needs none of them. The setup skill named them last in a list of questions, by the names of their files and steps, so a user did not see what changes in the daily work. A run with no skill asks nobody. `rk init` also had no flag that says no.

## Considered Options

- `on for a first landing, with one plain question in the setup skill and an off answer in every verb` — chosen.
- `off by default, with a clearer question` — rejected: a run with no skill still lands without the guards, and nothing tells the user.
- `no default, and a refusal until the user answers` — rejected: every scripted landing breaks over a choice that has a good default.

## Decision Outcome

Chosen option: `on for a first landing, with one plain question in the setup skill and an off answer in every verb`.

1. A first landing with no answer takes the guards, in every release mode. The report names the flag that turns them off.
2. The setup skill asks about them as a question of its own before the first setup step, and states the default.
3. The setup runs before the landing and changes the forge. One `false` in the configuration answers for both.
4. An adoption still records the guards only where the target carries them. An upgrade changes no recorded answer.

The guards stay one capability, and a record from before it still reads as kept.

Enforced by `project-profile:the-workflow-rules-are-one-capability` and `landing:the-nix-capability-is-a-recorded-opt-in`.

## Consequences

- Good: a new project gets the commit form, the worktree workflow, and the trunk guards.
- Good: a user sees the choice in plain words before anything changes.
- Bad: a project with its own workflow rules must answer no, or two sets of rules meet.

## Status

Accepted. Supersedes [making the workflow rules an opt-in](./ADR-make-the-workflow-rules-an-opt-in.md).
