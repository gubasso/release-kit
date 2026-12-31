# Task: publish

Publish the first version and prove the automated path: `rk guide setup` §5 to §8. Almost every step is the operator's, because the registry exposes no API for the token or the trusted publisher, the first upload is permanent, and the credentials are the operator's. Sequence the steps, print each one with the binding's walkthrough, and check each one by reading the registry or the forge back.

## Pre-flight

1. Read `rk binding <tech>`. Where the driver publishes to no registry, or `rk profile --target .` reports `registry: none`, skip §5, §6, and §8, and keep §7. On python, skip §5 and §8, and take §6 first. On python on a self-managed GitLab, skip §6 too, because PyPI accepts no publisher there.
2. Run `rk setup status --target . --json` and `rk setup check --target . --json`. Read the `milestone` events: `first-version-published` and `automated-release-proven` read from the registry and the forge, and each registry form no API exposes reads `operator`, with its read-back check.
3. Resume at the first milestone not yet observed. Nothing is remembered between runs.

## Execution

In the runbook's order:

1. §5, the first version by hand. Take 5a. On rust, the version of `Cargo.toml` is above 0.0.1, and the changelog does not head it yet. Python never takes this step. Ask, stated plainly, before anything uploads. On rust, name the upload: a placeholder crate, version 0.0.1, with no code of the project, from outside the repository. The upload is permanent and public, it claims the package name for good, and no version can ever be withdrawn or overwritten. Then print 5b, the bootstrap token, and 5c, the publish, for the operator. Never handle the token. Read the version back from the registry, on rust with `--registry crates-io`. The first release request merges only after §6.
2. §6, the trusted publisher: the operator's, with the binding's form walkthrough and its read-back check. On rust, the operator then revokes the bootstrap token. On python, it is a pending publisher for a name that PyPI does not hold, and a publisher on the existing project otherwise.
3. §7. Take 7a, the protected path, then 7b, the publish workflow ran on the trunk, then 7c, a release request is open. On python, run the PyPI read of 7c before that request merges. A 200 means that the version must rise on the trunk first. 7d is one release end to end, which the `rk-release` skill owns: stop with "Next: cut one release with the `rk-release` skill". On python on a self-managed GitLab, print the upload of 7d for the operator after that release. The next run of this skill resumes at 7e from observation.
4. 7e, the refresh of the proof the landing wrote in 4c: `rk setup status --target .`, and where it reads anything but `compatible`, `rk setup checkpoint --target .` on a host that holds the bot key, committed through the trunk's one path.
5. §8, require trusted publishing: the operator's, and only after §7 proved one release through it.

Take the provenance the channel offers by default, with no signing scheme of your own. Where the channel offers none, say so in the report.

## Post-flight

1. `rk setup status --target . --json` reads the proof `compatible`, and `rk status --target . --json` reads `setup_proof` `compatible`. An `absent` or `stale` proof routes back to 7e.
2. `rk status --target . --json` reports `classification` `current`.
3. Keep each credential step under "Still the operator's" until its read-back passed.
