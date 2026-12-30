# Fold corrections with git itself

## Context and Problem Statement

Under the merge form `rebase`, a correction that a review asked for reaches the trunk as a commit of its own. The changelog then names a defect that no released version had. Git marks and folds such a correction, but the landed `commit-msg` hook refused the marked commit, and no guide named the practice.

## Considered Options

- `accept the marker in the hook, and state the practice` — chosen.
- `a fold step in rk` — rejected: git already folds, and rk rewrites no commit of a branch for its author.
- `a warning about a fix that corrects the same branch` — rejected: rk cannot tell a correction of the branch from a fix of released work.
- `the practice for rebase projects alone` — rejected: a clean branch is also easier to review under `squash`.

## Decision Outcome

Chosen option: `accept the marker in the hook, and state the practice`.

1. The landed hook runs without `--strict`, so it accepts `fixup!`, `squash!`, and `amend!` subjects under both merge forms.
2. Under `rebase`, `rk integrate` and the commit gate of the forge still refuse a marked commit. `rk integrate` names the fold command.
3. Every landing writes one line about the practice into `AGENTS.md`, also without the workflow guards.
4. The method and the runbook state that a fold rewrites only a feature branch that one person owns, with `git push --force-with-lease` after a push. rk adds no check for that.

Enforced by `landing:the-landed-guards-hold-the-message-content`, `landing:the-routing-block-states-no-agent-policy`, `project-profile:the-workflow-rules-are-one-capability`, and `git:a-rebase-integration-publishes-the-branch-tip`.

## Consequences

- Good: a rebased branch reaches the trunk with no correction of unreleased work.
- Good: whoever commits in a project reads the practice there.
- Bad: the landed hook also accepts a subject that starts with the word `merge`.
- Bad: a project that answered no to the guards still gets one line about its workflow.

## Status

Accepted
