# Greenfield: a first landing with nothing pinned

- case: greenfield
- classification: setup
- intent: set up or none
- provision: first
- tasks: `forge-settings`, `land`, `publish`
- landing: yes
- receipt: missing
- history: none
- legacy: none
- stage: cleaned

## Situation

A GitHub repository with a crate, no release mechanism, no tag, and no `.release-kit/manifest.json`. `rk status --target . --json` reads `classification` `setup` and `git_work_tree` true. The repository carries a `flake.nix` that pins no `rk`. The operator asked for the release workflow to be set up, with `rk` pinned in the project, and with cleanup.

## Gate

Present "State: `setup`. Request: set up. Tasks: `provision`, `forge-settings`, `land`, `publish`. Proceed?" and wait for the operator.

## Route

1. General pre-flight: run the pre-flight gate, then read `rk status --target . --json` and `rk setup status --target . --json`.
2. `provision` runs first, because the request asks to pin `rk` here. Ask the operator which tool manager the project runs, with the flake the repository carries as the default. Read the Install section of the release-kit README for that manager, and run its commands as a gated step.
3. `forge-settings`: ask the workflow guards question of the `land` task first, on its own, with yes as the default. The operator answers yes, so no file states it. List the steps `rk setup status --target . --json` reads as not `satisfied`, preview each with `rk setup step <name> --target . --json`, and run each with `--apply` as a gated step, in the runbook's order. `install-bot` reads `unknown` without the App key, which is no question.
4. `land` pre-flight: run `rk profile --target . --json` and ask only what it leaves open, one default each: the release style, the integration mode, and each other capability. The workflow guards question has its answer.
5. Stage, `rk guide landing` step 1c: run `rk stage --target . --json --technology rust --release-style trunk --integration local --workflow-guards on` and hold `<root>`.
6. Compare, `rk guide landing` step 2b: run `rk stage compare <root> --target . --json`. Every row reads `absent` with the word `created`, so nothing is decided. With neither a receipt nor useful history, the class is a best-effort heuristic, and no automatic overwrite can happen.
7. Land, `rk guide landing` step 4: preview `rk init --stage <root> --target .`, quote every word, then run it with `--apply` as a gated step.
8. Prove, `rk guide landing` step 5a: run `rk stage compare <root> --target . --json` again. Every `rendered` and `region` row reads `equal`.
9. `land` post-flight: answer each sentinel `sentinel_locations` names, take `rk guide setup` 4b and 4d, and state that the landed files reach the trunk through the project's own workflow.
10. `publish`: ask, stated plainly, before the first upload, because it is permanent. Print 5b and 5c for the operator, then §6. Stop at 7d with "Next: cut one release with the `rk-release` skill".
11. General post-flight: run `rk status --check --target .`, then `prek run --hook-stage manual --all-files`.
12. Clean: print `rk stage clean <root>`, wait, and run it only because the request's authority includes cleanup.
13. Report: fill the template from observation, with every answer the operator gave.

## Authority

- The request authorizes the file changes and the `rk` verbs it names. Branch, commit, push, and pull request actions are the operator's unless the request named them.
- Nothing is copied out of `<stage>/artifacts/` into the target, and `stage.json` is offered to no verb but through `--stage <root>`, which reads its parameters alone. Production renders afresh from the stage's parameters.
- The first upload, the trusted publisher, and every credential step are printed for the operator and never run by the agent.

## Documentation

- project documentation: `SECURITY.md` and the routing block in `AGENTS.md` are candidates under `<stage>/artifacts/`, and the production verb lands them by their recorded kind.
- reference corpus: `<stage>/reference/` is read for the changelog, the guidance, and the chapters the comparison raises. It is not copied into the project.
