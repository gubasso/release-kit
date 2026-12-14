# Keep the tool blind to who runs it

## Context and Problem Statement

`ADR-bound-the-agents-initiative.md` put a sentence in the routing block that bounds what an agent may do in a target. `ADR-name-the-authorizing-terms.md` framed the glossary terms as what the operator authorizes. The prune reports closed with a line that named the deletion as the operator's action. Each one is a rule about who acts. A tool does not know who runs it, and a project that runs agents keeps its own rules for them. A landed rule then contradicts the project's own rule, and the project cannot edit the block that carries it.

## Considered Options

- `State facts alone, and leave every rule about who acts to the project` — chosen.
- `Keep the policy, but only under the workflow guards` — rejected: the guards already held most of it, and a project that opts into the guards still runs its own rules for agents.
- `Make the policy line a recorded answer` — rejected: it adds a setting to carry a rule that does not belong to the tool.

## Decision Outcome

Chosen option: `state facts alone`. The routing block names no action that an agent or the operator may take. Under the workflow guards, it routes to the glossary and lists the terms release-kit owns there. A glossary term names a sequence of workflow steps, not an authorization. A prune report states what `--apply` removes and what it keeps with the reason, and names no actor. The skills keep their own gates, because a skill speaks to an agent by nature.

Enforced by `landing:the-routing-block-states-no-agent-policy` and `maintenance:a-preview-precedes-every-deletion`.

## Consequences

- Good: a project's own rules for agents meet no landed contradiction, and the same output serves a person and an agent.
- Bad: a project that relied on the landed sentence must write its own rule. Until its next pin move, a guarded project keeps the old sentence.

## Status

Implemented — the routing and glossary blocks under `blocks/`, and the prune reports in `src/commands/branches.rs` and `src/commands/worktree.rs`.
