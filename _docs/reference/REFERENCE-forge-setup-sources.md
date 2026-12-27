# Forge Setup Sources

External sources behind `SPEC-forge-setup.md`: what each forge's API actually offers, which setup actions are scriptable at all, and how an embedded script is executed safely. Each entry states what the source says and which rule or file it bears on.

The ruleset bypass entries were re-verified against a live probe on 2026-09-17, whose every outcome is restated in the text below because the disposable repository it ran in is gone. Verified against the listed sources on 2026-08-28, re-checked on 2026-08-29, the GitHub App entries re-checked on 2026-08-31 and again on 2026-09-01 when the token-class findings below were also confirmed against a live account, and the merged-branch deletion and default-workflow-permissions entries verified on 2026-09-01, the auto-merge entries on 2026-09-03, the protection-removal entries on 2026-09-05, and the version-endpoint, merge-queue, gate-shape, and pipeline-inspection entries on 2026-09-08, and the strict-policy, freshness-cost, fast-forward-freshness, native-auto-merge, release-request-refresh, and upstream-race entries on 2026-09-09, whose merge-state enum was read from the live schema the same day. A source marked corroborating was reported by a parallel review and not independently fetched. Forge APIs move; re-check an entry before trusting it to design something new.

## GitHub rulesets

Rulesets are managed at `/repos/{owner}/{repo}/rulesets`, with separate create and update endpoints, and require repository Administration write permission. A ruleset is a named collection of rules applying to branches or tags with pattern targeting, and its rule requirements include status checks, signed commits, and blocking force pushes.

The `gh ruleset` subcommands are `check`, `list`, and `view`, all read-only, so a ruleset write goes through `gh api` while a read may use the friendlier verbs.

Re-checked 2026-09-16: GitHub documents bypass eligibility for repository roles, teams, and Apps, with `Always allow` as the mode that admits a direct push. The rules API represents those identities as distinct actor types, including `RepositoryRole` and `Integration`. A live disposable-repository probe established the remaining encoding and behavior the public documentation does not spell out: built-in repository administrator is repository-role actor `5`; naming that role alone admitted the administrator's direct push, while the workflow integration received a rule-violation refusal. This is why local integration can retain strict required checks without granting the release App the same bypass.

Re-checked 2026-09-17 in a disposable public repository, because a private repository on a free plan answers `403 Upgrade to GitHub Pro or make this repository public` for the rulesets endpoint, so a private probe cannot be read back at all. That repository has since been deleted, so every outcome it established is stated here rather than linked, and a reader who needs it again installs the two-ruleset shape below in a fresh repository. The probe settles four outcomes and one shape. `bypass_actors` is a ruleset field, beside `rules` and never inside one, so an actor named there is excused from every rule the ruleset carries. Over a trunk holding `deletion` and `non_fast_forward` in a ruleset naming nobody, and `pull_request` and `required_status_checks` with the strict policy in a ruleset naming repository-role actor `5`: the administrator's fast-forward push was accepted while the forge printed the unmet check as a note; the administrator's force-push was refused with `Cannot force-push to this branch`; the administrator's deletion of a covered branch was refused with `Repository rule violations found / Cannot delete this branch`; and the Actions installation token, which is an App installation token like any release App's, was refused at the merge endpoint with `405 Repository rule violations found / Required status check "gate" is expected.` while the request stood at `OPEN BEHIND`. The administrator merged that same stale request through the same endpoint, which is the cost this separation carries. The probe also shows that a merge attempt through the forge CLI proves nothing about a ruleset: the CLI refuses a stale request from its own mergeability read, before any request reaches the forge.

- <https://docs.github.com/en/rest/repos/rules>
- <https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/creating-rulesets-for-a-repository>
- <https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets>
- <https://cli.github.com/manual/gh_ruleset>
- <https://github.blog/news-insights/product-news/github-repository-rules-are-now-generally-available/>
- <https://github.com/orgs/community/discussions/139808>

Bearing: `forge-setup:a-step-is-idempotent` and `forge-setup:a-merge-carries-the-trunk-it-was-tested-against`. Separate create and update endpoints are why a step resolves the ruleset by name and then chooses between them, rather than blindly creating. Distinct bypass actor types are what let the administrator push without exempting the release App from strict freshness. The ruleset-level scope of a bypass is why the rules an actor may be excused from and the rules that hold against everyone are installed as two rulesets, and why the safety ruleset's empty bypass is written by the step rather than read from a configuration key.

## Removing a protection from a retired branch

A ruleset is deleted with `DELETE /repos/{owner}/{repo}/rulesets/{ruleset_id}`, listed first by `GET /repos/{owner}/{repo}/rulesets`, whose entries carry the id and name and not the conditions; `GET /repos/{owner}/{repo}/rulesets/{ruleset_id}` returns the whole ruleset, its `conditions.ref_name.include` list included, and `PUT` on the same path updates it in place from a body carrying `name`, `target`, `enforcement`, `bypass_actors`, `conditions`, and `rules` alone — the read-only fields a `GET` returns, such as `id`, `source`, and the timestamps, are not part of the update representation; a classic branch protection is read with `GET /repos/{owner}/{repo}/branches/{branch}/protection` and removed with `DELETE` on the same path, which returns 204 and removes every rule on that branch. On GitLab, `GET /projects/:id/protected_branches` lists the protected branches and `DELETE /projects/:id/protected_branches/:name` unprotects one, with `:id` the project's numeric id or its URL-encoded path. `glab api` replaces `:id` in the endpoint with the current directory's project, and `--method` or its `-X` shorthand overrides the request method.

- <https://docs.github.com/en/rest/repos/rules>
- <https://docs.github.com/en/rest/branches/branch-protection>
- <https://docs.gitlab.com/api/protected_branches/>
- <https://docs.gitlab.com/cli/api/>

Bearing: `runbooks/migration.md` steps 3a and 5a, the two gated removals a migration from the retired two-branch flow makes before the trunk can be fast-forwarded and before `single-trunk` can delete the integration branch. Both forms are read first and deleted second, because a repository may carry either a ruleset or a classic protection on the retired branch and the runbook must find whichever stands. The single ruleset is read before its deletion because one ruleset may guard several branches, and deleting it for the retired one would strip a live one.

## GITHUB_TOKEN and recursive workflow triggering

Verified on 2026-11-13 against the pages below. An event that the default `GITHUB_TOKEN` triggers creates no new workflow run, with two exceptions:

- A `workflow_dispatch` or a `repository_dispatch` event always creates workflow runs.
- A `pull_request` event of the type `opened`, `synchronize`, or `reopened` creates workflow runs in an approval-required state. The merge box shows a banner, and a user with write access starts the runs with Approve workflows to run. Other `pull_request` types create no run.

A `push` event stays suppressed, even where a workflow runs on `push`. A GitHub App installation token or a personal access token lets the `pull_request` runs start with no approval.

- <https://docs.github.com/en/actions/concepts/security/github_token>
- <https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow>
- <https://docs.github.com/en/actions/how-tos/manage-workflow-runs/approve-runs-from-forks>

Bearing: this is the reason a bot identity exists. A tag pushed under the default token never retriggers the artifact workflow, which `method/01-invariants.md` states as an invariant rather than a preference. A release request opened under the default token runs its checks only after a person approves them, on every refresh, so the required checks of the trunk never report unattended.

## Auto-merge on a pull request

GitHub gates the feature on the repository setting `allow_auto_merge`, readable and writable on `GET`/`PATCH /repos/{owner}/{repo}`; auto-merge is offered only on a request that cannot merge immediately — a branch protection with at least one unmet requirement — and is disabled when someone without write permission pushes to the head branch or the base branch changes. GitLab carries no project-level switch: auto-merge is generally available since 17.7, and its availability follows from pipelines running and the merge checks the project requires, of which `only_allow_merge_if_pipeline_succeeds` is the one the setup asserts.

- <https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/incorporating-changes-from-a-pull-request/automatically-merging-a-pull-request>
- <https://docs.github.com/en/rest/repos/repos>
- <https://docs.gitlab.com/user/project/merge_requests/auto_merge/>
- <https://cli.github.com/manual/gh_pr_merge>
- <https://docs.gitlab.com/api/merge_requests/>

`gh pr merge --disable-auto` turns auto-merge off on one pull request. GitLab's merge request API cancels merge-when-pipeline-succeeds on one merge request with `POST /projects/:id/merge_requests/:merge_request_iid/cancel_merge_when_pipeline_succeeds`.

Bearing: `forge-setup:an-armed-release-request-faults` and the `merge-on-order` step. The repository switch serves the project's own requests too, which is why the step reports it and never judges it, and the per-request calls are how the step disarms a release request that rk 0.9.14 or older armed.

## Default workflow permissions for GITHUB_TOKEN

"By default, when you create a new repository in your personal account, `GITHUB_TOKEN` only has read access for the `contents` and `packages` scopes." The repository setting that changes it is documented as "Under 'Workflow permissions', choose whether you want the `GITHUB_TOKEN` to have read and write access for all permissions (the permissive setting), or just read access for the `contents` and `packages` permissions (the restricted setting)", beside the "Allow GitHub Actions to create and approve pull requests" setting, which "configure[s] whether `GITHUB_TOKEN` can create and approve pull requests".

`GET` and `PUT /repos/{owner}/{repo}/actions/permissions/workflow` carry both. `default_workflow_permissions` is a string of `read` or `write`, "The default workflow permissions granted to the GITHUB_TOKEN when running workflows", and `can_approve_pull_request_reviews` is a boolean, "Whether GitHub Actions can approve pull requests. Enabling this can be a security risk".

A workflow that declares the `permissions` key does not inherit that default. The permissions "are initially set to the default setting for the enterprise, organization, or repository", and "If you specify the access for any of these permissions, all of those that are not specified are set to `none`".

- <https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/enabling-features-for-your-repository/managing-github-actions-settings-for-a-repository>
- <https://docs.github.com/en/rest/actions/permissions>
- <https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax>

Bearing: `forge-setup:every-supported-forge-runs-every-step` and the `ci-permissions` step. Unnamed scopes falling to `none` is why every landed release workflow, each declaring `permissions:` per job, is untouched by this setting, and why the setup guide names `ci.yml` as the one workflow the default reaches.

## GitHub App registration and installation

The App manifest flow, `POST /app-manifests/{code}/conversions`, is the only programmatic registration path, and it works by redirecting a person to the forge and exchanging a temporary code afterwards. It returns the app id, the private key, and the webhook secret, and it still requires a browser. There is no API to create an App without that redirect.

Adding a repository to an existing installation is an API call: `PUT /user/installations/{installation_id}/repositories/{repository_id}`, documented as working only for classic personal access tokens carrying `repo` scope, and requiring admin on the repository. `DELETE` on the same path removes it, returning 422 where removal would leave the installation with none.

Reading an installation is a different credential class entirely. `GET /user/installations` is listed among the endpoints available to GitHub App user access tokens — the `ghu_` tokens only the App's own user-authorization flow mints — and a classic token with exactly `repo` scope gets 403 there, "You must authenticate with an access token authorized to a GitHub App", verified against a live account on 2026-09-01. The endpoints that do answer for the App are JWT-only: `GET /repos/{owner}/{repo}/installation` names the installation covering one repository, 404 when it does not, and `GET /users/{username}/installation` and `GET /orgs/{org}/installation` name the account-level installation directly, so discovering the grant's id needs no listing and no pagination. The JWT is RS256, signed with the App's private key, `iss` the App or client id, `iat` backdated sixty seconds against clock drift, `exp` at most ten minutes out, and it must travel as `Authorization: Bearer` — the `token` scheme is refused for JWTs. The gh CLI sends the `token` scheme and offers no Bearer form, so a JWT cannot ride `gh api`; GitHub's own documentation signs with the OpenSSL CLI in its shell example.

The classic token that grant requires is itself created in the account's web settings and nowhere else: token creation over the API ended with the OAuth Authorizations API, whose removal directs integrations to the web application flow instead. The `repo` scope it carries grants full read and write access to public and private repositories, including code, commit statuses, invitations, collaborators, deployment statuses, and webhooks. `GH_TOKEN` and `GITHUB_TOKEN`, in that order, take precedence over the credentials `gh auth login` stored, so a wrong value in the environment replaces a working login rather than falling back to it.

- <https://docs.github.com/en/apps/sharing-github-apps/registering-a-github-app-from-a-manifest>
- <https://docs.github.com/en/rest/apps/apps>
- <https://docs.github.com/en/rest/apps/installations>
- <https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-json-web-token-jwt-for-a-github-app>
- <https://docs.github.com/en/rest/authentication/authenticating-to-the-rest-api>
- <https://github.com/cli/cli/issues/12828>
- <https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens>
- <https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps>
- <https://github.blog/changelog/2020-11-13-token-authentication-required-for-api-operations/>
- <https://cli.github.com/manual/gh_help_environment>
- <https://github.com/github/rest-api-description>

Bearing: creating the bot identity is manual once per account, ever; reading its installation is the App's own privilege; granting it a project is the one write left to a user credential. This split is why `install-bot` observes and verifies as the App — an OpenSSL-signed JWT carried by `curl`, since gh cannot speak Bearer — and grants through the documented PUT, with the installation id discovered as the App and handed to the script. An earlier revision of this entry called the listing's token acceptance unverified; the live 403 settled it, and it is the failure every operator hit while the step observed through `GET /user/installations`. That the classic token is browser-only is why the setup guide spends a sub-recipe on minting it, and the environment precedence is why that recipe proves the stored value before spending a forge call on it.

## GitLab protected branches, protected tags, and project access tokens

Protected branches expose `GET`, `POST`, `PATCH /projects/:id/protected_branches/:name`, and `DELETE`. Protected tags expose `GET`, `POST`, and `DELETE`, with no `PATCH` or `PUT`.

`POST /projects/:id/access_tokens` creates a project access token and its bot user in one call. Bot users are service accounts and consume no licensed seat. The maximum role settable depends on the caller's own role.

- <https://docs.gitlab.com/api/protected_branches/>
- <https://docs.gitlab.com/api/protected_tags/>
- <https://docs.gitlab.com/api/project_access_tokens/>
- <https://docs.gitlab.com/user/project/settings/project_access_tokens/>
- <https://docs.gitlab.com/security/tokens/>

Bearing: a protected branch updates in place, so its step is atomic on rerun; a protected tag has no update endpoint, so its step is delete-then-create and briefly not atomic, which `forges/gitlab.md` states rather than smooths over. The single-call bootstrap is the asymmetry with GitHub worth stating in both forge documents: the GitLab bot is fully scriptable per project, and the GitHub one is not.

## GitLab bot identity by tier

Checked on 2026-11-11 against the pages below. A live GitLab.com Free group carried the service-account path end to end on 2026-09-14.

- On GitLab.com, project access tokens require a Premium or Ultimate subscription, and a trial is limited to one. On GitLab Self-Managed and GitLab Dedicated they are available with any license.
- Service accounts are available on the Free tier, generally available since GitLab 18.11. On GitLab.com a Free top-level group holds up to 100. They are available on trials, and on GitLab.com the top-level group Owner must verify their identity first. On GitLab.com only top-level group Owners create them. With no email, GitLab generates a no-reply address prefixed `service_account_group_`.
- `POST /groups/:id/service_accounts` takes `name` and `username`, `GET /groups/:id/service_accounts` lists `id`, `username`, `name`, and `email` with no documented username filter, and `POST /groups/:id/service_accounts/:user_id/personal_access_tokens` takes `name`, the `scopes` array, and `expires_at`. `POST .../personal_access_tokens/:token_id/rotate` revokes a token and creates one with the same name and scopes.
- The namespace response carries `plan` (for example `free` or `ultimate`), `trial`, and `kind`, which is `user` or `group`. The page's examples show `default` as a plan value and do not say when it applies, so the step reads the namespace on gitlab.com alone.
- The least-privilege guidance prefers service accounts with limited permissions, and group or project access tokens, over personal tokens for automation.
- A personal access token expires at most 365 days out by default. Git over HTTPS takes any non-empty username with the token as the password, and the documented example uses `oauth2`.
- `glab api --raw-field` sends a JSON string and does not parse arrays. `--field` parses a value that starts with `[` or `{` as JSON.

- <https://docs.gitlab.com/user/project/settings/project_access_tokens/>
- <https://docs.gitlab.com/user/profile/service_accounts/>
- <https://docs.gitlab.com/api/service_accounts/>
- <https://docs.gitlab.com/api/namespaces/>
- <https://docs.gitlab.com/auth/auth_practices/>
- <https://docs.gitlab.com/user/profile/personal_access_tokens/>
- <https://docs.gitlab.com/cli/api/>

Bearing: the identity form is a fact of the account when the step runs, so `install-bot` reads the tier on every run and records it nowhere. The scopes travel through `--field`, because a raw field would send the array as a string and GitLab rejects the create. The pipeline pushes as `oauth2`, so no landed byte names the bot.

## Deleting the merged branch

`PATCH /repos/{owner}/{repo}` takes `delete_branch_on_merge`, a boolean defaulting to false, documented as "Either true to allow automatically deleting head branches when pull requests are merged, or false to prevent automatic deletion". The same field is read back on `GET /repos/{owner}/{repo}`, so one endpoint serves the write and the observation.

GitLab spells the same setting `remove_source_branch_after_merge` on `PUT /projects/:id`, documented as "Whether the source branch is automatically removed after merge", and reads it back on `GET /projects/:id`.

- <https://docs.github.com/en/rest/repos/repos>
- <https://docs.gitlab.com/api/projects/>

Bearing: `forge-setup:every-supported-forge-runs-every-step` and the `merge-cleanup` step. Both forges settle this in project configuration rather than per merge, so the step is one write and one read on each, and neither depends on the merge verb the operator happens to use.

## Registry trusted publishing

A crate must be published manually once before a trusted publisher can be attached. The trusted publisher itself is configured in the registry web interface; no API endpoint for configuring it was found, so the OIDC token exchange during CI is the programmatic half and the configuration is not. Bootstrap token creation and the enforcement switch are likewise web-interface actions. Owners can enforce trusted publishing so that token publishing is disabled entirely. GitLab CI/CD is supported for the hosted instance only; a self-hosted instance cannot satisfy the OIDC invariant.

- <https://crates.io/docs/trusted-publishing>
- <https://rust-lang.github.io/rfcs/3691-trusted-publishing-cratesio.html>
- <https://blog.rust-lang.org/2026/01/21/crates-io-development-update>
- <https://blog.rust-lang.org/2025/07/11/crates-io-development-update-2025-07>
- <https://gitlab.com/gitlab-org/gitlab/-/work_items/572760>

Unverified: whether an undocumented or newly added API for trusted-publisher configuration exists. Searched and not found; treat as absent rather than proven absent.

Bearing: the ordering in `method/02-setup.md`, which publishes by hand before registering the publisher, and the self-hosted detection the setup reports at its first step rather than letting it surface when the registration fails.

## crates.io, on what a GitLab trusted publisher binds

Verified on 2026-11-12 against the crates.io source at commit `c3ec2db78e2574b4c74b09bc973739d648bbf25a` and the GitLab ID token reference. The token exchange finds the publisher by the namespace and the project of the `project_path` claim, compares the `namespace_id` claim with the one it stored at the first exchange, and then compares the workflow file path, which it reads from the `ci_config_ref_uri` claim, the part between `//` and the last `@`. An environment the publisher names is compared with the `environment` claim. No job name, stage, or included file takes part. GitLab defines `ci_config_ref_uri` as "The ref path to the top-level pipeline definition", so every job of a pipeline that `.gitlab-ci.yml` defines carries the same value, whichever stage or included file declares it.

- <https://github.com/rust-lang/crates.io/blob/c3ec2db78e2574b4c74b09bc973739d648bbf25a/crates/crates_io_trustpub/src/gitlab/claims.rs>
- <https://github.com/rust-lang/crates.io/blob/c3ec2db78e2574b4c74b09bc973739d648bbf25a/crates/crates_io_trustpub/src/gitlab/workflows.rs>
- <https://github.com/rust-lang/crates.io/blob/c3ec2db78e2574b4c74b09bc973739d648bbf25a/src/controllers/trustpub/tokens/exchange/mod.rs>
- <https://docs.gitlab.com/ci/secrets/id_token_authentication/>

Bearing: the rust/gitlab release-candidate job. It publishes under the publisher that already names `.gitlab-ci.yml`, from any stage of that pipeline, and like the release job it declares no environment, so a publisher that names one needs it on both jobs.

## What is scriptable, and what is not

The classification the sources above produce, which is what `runbooks/setup.md` and `rk guide setup` route around.

| Action                                 | Scriptable                     | Frequency        |
| -------------------------------------- | ------------------------------ | ---------------- |
| Create the bot identity on GitHub      | no, browser redirect           | once per account |
| Add a project to a GitHub installation | yes, write needs a classic PAT | per project      |
| Create the bot identity on GitLab      | yes, by tier                   | per project      |
| Store credentials on the project       | yes                            | per project      |
| Create the bootstrap registry token    | no, web UI                     | once per package |
| First publish                          | yes                            | once per package |
| Register the trusted publisher         | no, web UI, no API found       | once per package |
| Revoke the bootstrap token             | no, web UI                     | once per package |
| Enable publishing enforcement          | no, web UI, no API found       | once per package |

## Secrets on standard input

`gh secret set` documents `-b/--body` as the value, reading from standard input if the flag is not specified; the documented examples use redirection with the flag omitted. There is no `-` sentinel, and `--body -` sets the literal value `-`. `glab variable set` likewise accepts the value from standard input, alongside `-v/--value`, `-m/--masked`, and `-p/--protected`.

Feeding a secret from a file is the documented form: `gh secret set --help` lists `gh secret set MYSECRET < myfile.txt` among its examples, and `glab variable set --help` lists both `glab variable set FROM_FILE < secret.txt` and `cat file.txt | glab variable set SERVER_TOKEN`. Neither offers a flag naming a file to read a secret from, so the value arrives on standard input whether a redirect, a pipe, or a writing parent supplies it. `rk` supplies it, because it has already read the file to validate it.

- <https://cli.github.com/manual/gh_secret_set>
- <https://docs.gitlab.com/cli/variable/set/>

Bearing: `forge-setup:a-secret-never-reaches-argv` and `forge-setup:key-material-never-reaches-the-environment`. The sentinel that does not exist is worth recording, because it is the transport an unchecked design would have used; so is the file-naming flag that does not exist, because its absence is why standard input is the only way in and why `rk` writes it rather than naming a path to something else.

## Reconcile inside the step, not a controller around it

A policy-as-code app for repository settings stores the desired state, compares it with the forge, calls the API only for real differences, and supports dry runs. It then needs a webhook service and a scheduled full resync, because webhook delivery is not guaranteed and manual drift happens.

- <https://github.com/github/safe-settings>
- <https://developer.hashicorp.com/terraform/cli/commands/plan>

Bearing: the step lifecycle — observe, compare, apply only where different, verify — is that loop without the controller. The hierarchy, the webhook service, and the scheduled daemon are what continuous multi-repository governance costs, and a one-time fixed-policy setup needs none of it. Terraform's partial-apply story, where there is no rollback and a rerun creates only what is missing, is the recovery model the setup runs on.

## Executing an embedded script

The kernel enforces `noexec` when a file is executed as an image; an interpreter handed a path only reads it, which is why at least one hardened operating system patches its shells to refuse scripts on such mounts.

Writing to a child's standard input without concurrently draining its piped output can deadlock once pipe buffers fill. A spawned command inherits the full parent environment unless it is cleared.

- <https://chromium.googlesource.com/chromiumos/docs/+/master/security/noexec_shell_scripts.md>
- <https://doc.rust-lang.org/std/process/struct.Command.html>
- <https://doc.rust-lang.org/std/process/struct.Stdio.html>

Breakage precedents on hardened hosts, where a mounted-noexec temporary directory stops a tool that materializes and runs a script: <https://github.com/nrwl/nx/issues/35570>, <https://gitlab.com/gitlab-org/gitlab-pages/-/issues/134>.

Bearing: `sh <path>` is the portable invocation form, with the caveat carried honestly — it is the standard behaviour rather than a guarantee, and a host that patches its shells is choosing to refuse. The concurrent drain and `env_clear` in the process adapter are the two failure modes the standard library documents rather than defects found by testing.

## Run records, and the bound they need

A package manager writes a per-run debug log, keeps at most a configured number with the oldest deleted first, and documents the benefit: run a command twice with different configuration and diff the logs. The complaint history asking to turn the files off is the other half of the lesson. A run framework stores each invocation under a run identifier with its output, return code, status, and ordered structured events.

Rebase earns `--continue`, `--skip`, and `--abort` because it holds an unfinished local transformation whose state cannot be reconstructed by examining the target.

- <https://docs.npmjs.com/cli/v11/using-npm/logging/>
- <https://github.com/npm/cli/issues/4206>
- <https://docs.ansible.com/projects/runner/en/2.2.1/intro/>
- <https://git-scm.com/docs/git-rebase>

Corroborating: the run framework's shape was reported by a parallel review and not independently fetched.

Bearing: the journal behind `rk runs`, including its retention bound and `rk runs prune` — per-run records are a shipped pattern and unbounded ones are a shipped complaint. The rebase entry is the argument against a resume verb: the forge is authoritative and reachable, so a failed setup is reconstructed by asking the forge, and the journal explains the past without deciding the future.

## The negative finding

No mainstream developer tool was found that embeds shell scripts in its binary and materializes them to execute. Repeated searches surfaced mechanism crates, self-extracting-archive techniques, and threat-intelligence writing about embedded payloads, and no peer.

Bearing: the execution model stands on this project's own constraints and claims no precedent. It is also one more reason the materialized copy is plain data invoked through an interpreter rather than an executable dropped to disk.

## The squash title source

Verified 2026-09-01. GitHub's repository update endpoint, `PATCH /repos/{owner}/{repo}`, takes `squash_merge_commit_title` with the values `PR_TITLE` and `COMMIT_OR_PR_TITLE`, the latter documented as the pull request's title only when the request holds more than one commit; the REST page states no default. The setting shipped in the 2022-05-11 changelog entry for customizable squash merge commit messages. Observed single-commit behaviour with the setting unset: the merge dialog offers that commit's own subject as the squash title, so a lone `wip` commit can become the trunk's message.

GitLab's project attribute `squash_commit_template` defaults to `%{title}`, the merge request's title, per the commit-templates documentation; the projects API takes it on `PUT /projects/{id}`. `merge_method=ff` and `squash_option=always` are the settings `protect-trunk` already asserts.

- <https://docs.github.com/en/rest/repos/repos#update-a-repository>
- <https://github.blog/changelog/2022-05-11-default-to-pr-titles-for-squash-merge-commit-messages/>
- <https://docs.gitlab.com/ee/api/projects.html>
- <https://docs.gitlab.com/ee/user/project/merge_requests/commit_templates.html>

Bearing: `forge-setup:the-setup-asserts-the-squash-title-source`. The stated no-default plus the observed single-commit fallback is why the setting is asserted rather than assumed, and why the assertion sits in `protect-trunk` beside the squash-only merge rule it completes.

## The squash message source

Verified 2026-09-02. The same repository update endpoint takes `squash_merge_commit_message` with the values `PR_BODY`, `COMMIT_MESSAGES`, and `BLANK`; `PR_BODY` is documented as the default message being the pull request's body. GitLab is structurally different: `squash_commit_template` defaults to `%{title}`, so the merge request's description never reaches the trunk commit and no body assertion or gate is needed there.

- <https://docs.github.com/en/rest/repos/repos#update-a-repository>
- <https://docs.gitlab.com/user/project/merge_requests/commit_templates/>

Bearing: `forge-setup:the-setup-asserts-the-squash-body-source`. `PR_BODY` making the request's description the trunk commit's body is why the description passes through the content gates and why the observation faults any other value.

## The title check beside the merge gate

Verified 2026-09-01. A required status check on GitHub matches by context name — for an Actions job, the job's name — so a workflow job named `pr-title` can be required by the trunk ruleset beside the project's own check. GitLab names no check: `only_allow_merge_if_pipeline_succeeds` requires the whole pipeline, so a title job in the merge request pipeline is blocking without registration, and it also gives every merge request the pipeline that setting waits on.

- <https://docs.github.com/en/rest/repos/rules>
- <https://docs.gitlab.com/ee/api/projects.html>

Bearing: the pair of required contexts `protect-trunk` writes, and why the GitLab half registers nothing.

## Reading a GitLab merge request's pipeline, its bridge, and its child

Verified 2026-09-08. `glab ci get --merge-request <iid>` shows the head pipeline of one merge request, which the reference distinguishes from `--branch` because a merge request's head pipeline can diverge from the latest pipeline on its source branch; `--output json` with `--jq` yields its id. `glab api --paginate` "requests all pages of results sequentially until no more pages of results remain", which matters because a GitLab REST list answers `per_page` rows a page, "default: `20`, max: `100`". The jobs API separates the two job kinds: `GET /projects/:id/pipelines/:pipeline_id/jobs` lists ordinary jobs and carries no trigger job, while `GET /projects/:id/pipelines/:pipeline_id/bridges` lists the trigger jobs, each with a `downstream_pipeline` object naming the child's id. GitLab 19.2 introduced `trigger_jobs` as that endpoint's name and deprecated `bridges`, which stays as an alias; at this convention's 18.2 floor `bridges` is the only spelling.

- <https://docs.gitlab.com/cli/ci/get/>
- <https://docs.gitlab.com/cli/api/>
- <https://docs.gitlab.com/api/jobs/>
- <https://docs.gitlab.com/api/rest/>

Bearing: step 3a of `runbooks/setup.md`, the four commands that prove a target's child pipeline ran. The split between `jobs` and `bridges` is what makes the diagnostic readable: a parent carrying `mr-title` and no bridge is an absent or unmatched `.gitlab/ci/project.yml`, which is a different failure from a pipeline that never compiled.

## A merge queue needs a check that triggers on `merge_group`

Verified 2026-09-08. A repository with a merge queue must add the `merge_group` event as a trigger to the workflows that perform its required checks: "You must use the `merge_group` event to trigger your GitHub Actions workflow when a pull request is added to a merge queue", and otherwise "status checks will not be triggered when you add a pull request to a merge queue". The queue waits for the required checks to report, and the repository setting that names how long the queue waits for CI is what ends the wait: the request is dropped from the queue rather than merged.

- <https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue>

Bearing: `forge-setup:an-unowned-protection-names-its-consequence`, and the merge-queue bullet in `forges/github.md`. The landing ships no workflow carrying that trigger, which is why the queue is refused rather than supported.

## The GitLab version endpoint

Verified 2026-09-08. `GET /version` answers an authenticated request with a JSON object whose `version` field carries the instance's own version, the documented example being `"18.1.1-ee"`, beside a `revision` field and, on an Enterprise instance, a `kas` object and an `enterprise` flag. The version string carries the edition as a suffix, so the number is what precedes the first `-`. The endpoint needs authentication, which is why an unauthenticated CLI reads as unknown rather than as a version below the floor.

- <https://docs.gitlab.com/api/version/>

Bearing: `forge-setup:the-setup-refuses-a-forge-below-the-floor`, and the one read-only call `forge-version` makes. This is the only endpoint the step touches, and the shape of its answer is what the parser reads.

gitlab.com answers the same endpoint with a `-pre` suffix on every deployment: `19.4.0-pre` on 2026-09-14 and `19.6.0-pre` on 2026-11-09, both read live through `glab api version` by an authenticated project member. The suffix there names the continuous build of the SaaS deployment, not a release that lags a stable one, so the number alone carries the floor.

- <https://docs.gitlab.com/api/version/>

Bearing: the gitlab.com half of `forge-setup:the-setup-refuses-a-forge-below-the-floor`. A detected gitlab.com host reads the number alone, and every other host keeps the fail-closed suffix rule.

## A skipped job reports success

Verified 2026-09-06, re-checked 2026-09-08. A GitHub Actions job that is skipped — by its own `if` conditional, or because a job it `needs` failed — reports success to the required status check that names it, and does not block the merge: "successful check statuses are `success`, `skipped`, and `neutral`". Only a workflow that never runs at all, skipped by a path or branch filter or by a commit message, leaves its check pending and blocks, and the same page advises avoiding a required workflow that can be skipped. So a gate job holds the merge only when it runs on a failed dependency and itself fails on any `needs.*.result` other than `success`; without that, a red needed job skips the gate and the skip reads as green. The same page states that "if a check and a commit status have the same name, both must pass when that name is required", so a required name is matched by name alone and every reporter of it takes part in the decision.

- <https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/defining-the-mergeability-of-pull-requests/troubleshooting-required-status-checks>

Bearing: `forge-setup:the-required-check-is-shaped-to-report`, all five of its faults. The skip fact is why a gate needs a proven condition; the name-matching fact is why a second job reporting the required context is a fault, because the required check then no longer stands for the gate alone.

## A gate condition that survives a failed dependency

Verified 2026-09-08. `always()` "causes the step to always execute, and returns true, even when canceled", and `!cancelled()` returns true unless the workflow was cancelled — so both run when a needed job fails, which is the property a gate rests on. The reference warns against `always()` where a critical failure should stop the run, and recommends `!cancelled()` there. `rust-lang/cargo` uses `!cancelled()` on its aggregate `conclusion` job, with the comment that it ensures the job is not skipped when its dependencies fail, "because a skipped job is considered a success by GitHub", while still not running when the workflow is cancelled by hand.

- <https://docs.github.com/en/actions/reference/workflows-and-actions/expressions#always>
- <https://github.com/rust-lang/cargo/blob/master/.github/workflows/main.yml>

Bearing: the condition fault of `forge-setup:the-required-check-is-shaped-to-report`, and the two forms the reader accepts. Neither form is preferred here; both are proven, and an expression built on either is not.

## A required check is chosen one name at a time

Verified 2026-09-08. "Require status checks before merging" is configured by adding each required check individually, by name, and the page documents no option that requires every check a pull request reports. That, with the name matching above, is the whole interface a protection offers.

A reusable-workflow call is a further gap in what a file states: the caller job's own `name` does not determine the contexts the called jobs report, and no reference page consulted here states what those contexts are. So the reader refuses a gate that is a `uses:` call rather than guessing a name for it.

- <https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches>
- <https://docs.github.com/en/actions/how-tos/reuse-automations/reuse-workflows>

Bearing: `forge-setup:the-required-check-is-shaped-to-report`, and why coverage is a convention in `forges/github.md` rather than a proof in the code. The aggregate gate exists because one name is all a protection takes.

## GitHub strict status-check policy

The rulesets API describes `strict_required_status_checks_policy`: "Whether pull requests targeting a matching branch must be tested with the latest code. This setting will not take effect unless at least one status check is enabled."

- <https://docs.github.com/en/rest/repos/rules>

Bearing: `forge-setup:a-merge-carries-the-trunk-it-was-tested-against`. The landed ruleset requires two checks, the project gate and `pr-title`, so the strict setting takes effect; `setup/github/protect-trunk` enables it and the observation faults false or absent values independently of an empty check list.

## GitHub freshness cost

The strict protected-branch option states: "The branch must be up to date with the base branch before merging." Its cost is: "More builds may be required, as you'll need to bring the head branch up to date after other collaborators update the target branch."

- <https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches>

The CLI updates an ordinary request with `gh pr update-branch`, merging its base into the head by default.

- <https://cli.github.com/manual/gh_pr_update-branch>

The forge names the state itself. The `MergeStateStatus` enum carries `BEHIND`, described as "The head ref is out of date", and a request in that state reports `mergeable` as true while the merge stays refused, because freshness is judged apart from conflict. Read it with `gh pr view <number> --json mergeStateStatus`, or from the schema with `gh api graphql -f query='{__type(name:"MergeStateStatus"){enumValues{name description}}}'`.

- <https://docs.github.com/en/graphql/reference/enums#mergestatestatus>

Bearing: `method/03-operate.md` and `method/06-release-from-trunk.md`. This is a merge precondition, not a workflow trigger; the extra request run follows a branch update, not each trunk commit. Further trunk movement can require further updates. The operate chapter quotes the `BEHIND` description, so the reader's own command reports the same words the chapter does.

## GitLab fast-forward freshness

The merge-method documentation states: "A fast-forward merge is only possible when the target branch (such as `main`) has not diverged from the source branch's base commit." And: "If the target branch has new commits that aren't in the source branch, you must first rebase the source branch."

- <https://docs.gitlab.com/user/project/merge_requests/methods/>

Bearing: `forge-setup:a-merge-carries-the-trunk-it-was-tested-against` and `forge-setup:every-supported-forge-runs-every-step`. `setup/gitlab/protect-trunk` sets `merge_method=ff`, and the observation faults a different merge method, carrying freshness without a second switch. The same documentation describes an optional automatic rebase before merge that does not rerun CI; that option is outside this setup's asserted shape and needs separate validation before claiming freshness of the tested result.

## Native auto-merge does not refresh a branch

GitHub describes auto-merge as merging after all required reviews and status checks pass. It is disabled when someone without write permission pushes new changes to the head branch or switches its base. The documented merge operation provides no branch-update action; relying on it to refresh a stale release request is unsupported.

- <https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/incorporating-changes-from-a-pull-request/automatically-merging-a-pull-request>

Bearing: `method/03-operate.md`. The release request waits for its bot refresh; an ordinary request needs a deliberate branch update when behind.

## Release request refresh paths

release-plz describes overwriting and force-pushing with the reason "changes done by bots are not valuable, so we can overwrite them", unavailable on Gitea and GitLab. A non-bot commit after the first selects closing the old request and opening a new one, "to preserve the git history of maintainers' changes". The trunk style's bot-only GitHub release request takes the force-push path.

The implementation selects an in-place update when the contributor list is empty, and closes the request when it is not, confirming the condition despite the usage page's ambiguous bullet ordering.

- <https://release-plz.dev/docs/usage/release-pr>
- <https://github.com/release-plz/release-plz/blob/main/crates/release_plz_core/src/command/release_pr/mod.rs>

Bearing: `forge-setup:a-merge-carries-the-trunk-it-was-tested-against`. Refresh recomputes release contents; a plain branch update cannot substitute for it.

## Upstream record of the release race

release-plz issue 1030, "Handle race condition on PR merged", is closed, resolved by pull request 1761. It describes a release request merging after another request already landed on the trunk, publishing a change absent from the changelog. It records the same failure class as release-kit issue 107, not an open defect or proof of an identical refresh mechanism.

- <https://github.com/release-plz/release-plz/issues/1030>
- <https://github.com/release-plz/release-plz/pull/1761>

Bearing: `forge-setup:a-merge-carries-the-trunk-it-was-tested-against` and the freshness decision record. A stale computed release can publish a range its version and changelog do not describe.

## Private vulnerability reporting

Checked 2026-09-10. Bearing: `forge-setup:the-setup-proves-a-private-reporting-channel`, `forge-setup:a-check-reports-what-the-forge-enforces`, and setup runbook steps 3g and 4a.

- [GitHub repository REST API](https://docs.github.com/en/rest/repos/repos#check-if-private-vulnerability-reporting-is-enabled-for-a-repository): GET reads `enabled`, PUT enables, and 422 is documented. Fine-grained GET permission is Metadata read; PUT requires Administration write.
- [GitHub repository configuration](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/configure-vulnerability-reporting/configure-for-a-repository): eligibility is public repositories. The policy's `security/advisories/new` route rests on the supplied ticket's 2026-09-09 observation, not a new live probe.
- [GitLab Projects API](https://docs.gitlab.com/api/projects/#project-feature-visibility-level): `issues_access_level` distinguishes enabled, private, and disabled access; `issues_enabled` is deprecated. Project access is not proof of submission by every reporter.
- [GitLab confidential issues](https://docs.gitlab.com/user/project/issues/confidential_issues/): reporters select confidentiality, and access determines who can submit and read a report.
- [GitLab project settings](https://docs.gitlab.com/user/project/settings/#configure-project-features-and-permissions): Maintainer or Owner permission; Settings > General > Visibility, project features, permissions; enable Work items and Save changes. [Supported project settings](https://gitlab.com/gitlab-org/gitlab/-/raw/v18.2.0-ee/doc/user/project/settings/_index.md) separately confirms the older Issues label. [Supported feature permissions](https://gitlab.com/gitlab-org/gitlab/-/raw/v18.2.0-ee/doc/development/permissions/predefined_roles.md) names Everyone with Access for issue visibility.
- [GitLab supported issue creation](https://gitlab.com/gitlab-org/gitlab/-/raw/v18.2.0-ee/doc/user/project/issues/create_issues.md): the supported interface names Issues, uses `/-/issues/new`, and accepts `issue[confidential]=true`. [Current issue creation](https://docs.gitlab.com/user/project/issues/create_issues/) uses `/-/work_items/new`; current settings name Work items. The guide requires checking confidentiality rather than relying on the route alone.
- [GitLab supported repository link filter](https://gitlab.com/gitlab-org/gitlab/-/raw/v18.2.0-ee/lib/banzai/filter/repository_link_filter.rb): URI-relative paths are rewritten as repository paths. The GitLab policy therefore uses a prose procedure on the target's instance and the public confidentiality instructions, without a guessed contact URL or scanner score claim.

Bearing: `landing:a-rendered-file-is-reproducible`. The policy derives its full project path from the existing recorded `parameters.repo`; the rendering adds no host field or schema revision.

## What an OpenSSF Scorecard run scores under this convention

Checked 2026-09-12. Bearing: the Scorecard paragraphs in `forges/github.md`.

Branch-Protection reads GitHub branch protection or repository rules, and the check documentation states that every setting it queries "[is] accessible via Repo Rules", so this convention's rulesets are readable. Its scoring is cumulative: "You receive partial credit for requirements met within your current tier. However, a tier must be fully satisfied before you can earn points from the next tier." Tier 1, three points, is prevent force push and prevent branch deletion. Tier 2, six points, is at least one required reviewer plus three requirements marked "For administrators": required pull requests, branch up to date before merging, and approval of the most recent reviewable push. Tier 3, eight points, is at least one passing status check. Tier 4, nine points, is at least two reviewers and review from code owners. Tier 5, ten points, is two further administrator requirements, dismissing stale reviews and including administrators in review. The admin-token note settles which of these a landed target has to satisfy itself: "If Scorecard is run without an administrative access token, the requirements that specify 'For administrators' can be safely ignored, and scores will be determined as if all such requirements have been met." The same note states that `EnforceAdmins` "is calculated as `false` if any Bypass Actors are defined on any rule, regardless of if they are admins".

Pinned-Dependencies "works by looking for unpinned dependencies in Dockerfiles, shell scripts, and GitHub workflows which are used during the build and release process of a project". The dependency kinds it classifies are declared in the checker's own types, and `DependencyUseTypeDownloadThenRun`, wire value `downloadThenRun`, is "a download followed by a run". Its evaluation weights GitHub-owned actions at 2 and third-party actions at 8 inside the actions ecosystem, and gives every other kind a normal weight of 10, so a `downloadThenRun` instance is scored beside the actions rather than under them.

The action that publishes a result restricts the workflow carrying it. With `publish_results: true` the workflow "can't contain top level env vars or defaults", takes "No workflow level write permissions", and "Only the job with `ossf/scorecard-action` can use `id-token: write` permissions". The job takes "No job level env vars or defaults" and "No containers or services", runs on a hosted Ubuntu runner, and "The steps running in this job must belong to this approved list of GitHub actions", which names `actions/checkout`, `actions/upload-artifact`, `github/codeql-action/upload-sarif`, `ossf/scorecard-action`, and `step-security/harden-runner`. Breaking one of these means the API "may reject the results and cause the Scorecard Action run to fail".

Checked 2026-09-15 for the pin. `ossf/scorecard-action` publishes exact release tags and no moving major tag: the tag list runs `v0.0.1` through `v2.4.4` with no bare `v2`, and a request for the `v2` tag ref answers 404. So the discovery ref this convention records is the release tag itself, classified `exact-tag`, and the pinned commit for `v2.4.4` is `2d1146689b8cda280b9bc96326124645441f03bc`. The upstream project's own workflow pins the same commit with the same comment form.

- <https://github.com/ossf/scorecard/blob/main/docs/checks.md#branch-protection>
- <https://github.com/ossf/scorecard/blob/main/docs/checks.md#pinned-dependencies>
- <https://github.com/ossf/scorecard/blob/main/checker/raw_result.go>
- <https://github.com/ossf/scorecard/blob/main/checks/evaluation/pinned_dependencies.go>
- <https://github.com/ossf/scorecard-action#workflow-restrictions>
- <https://github.com/ossf/scorecard/blob/main/.github/workflows/scorecard-analysis.yml>
- <https://github.com/ossf/scorecard-action/tags>

Two claims in release-kit issue 117 do not survive these sources, and the forge paragraph states neither. Branch-Protection does not need a long-lived classic personal access token: a non-admin run is scored as though every administrator requirement is met, so the short-lived App token this convention uses costs the check nothing. And Pinned-Dependencies is no longer capped by tag-referenced actions, because `ADR-pin-every-action-by-commit.md` pins every action in the snippets by commit. What remains is the generated release workflow's two piped installers, which `KI-dist-generates-an-unhardened-workflow.md` already owns.

## Dispatching the merge job

GitHub starts a `workflow_dispatch` run through `POST /repos/{owner}/{repo}/actions/workflows/{workflow_id}/dispatches` with a `ref` and its `inputs`, and any collaborator with write access may call it. A `run-name` expression names the run, and a run whose name is empty or only whitespace takes the event's default name. `github.triggering_actor` is the user who started the run, and `GET /repos/{owner}/{repo}/collaborators/{username}/permission` answers that user's role. GitLab creates a pipeline through `POST /projects/:id/pipeline` with a `ref` and `variables`, and passing a variable needs the role the project setting `ci_pipeline_variables_minimum_override_role` names: `no_one_allowed`, `owner`, `maintainer`, or `developer`, with `no_one_allowed` the default for a new project in a new namespace on GitLab.com since 17.7. Its merge call `PUT /projects/:id/merge_requests/:merge_request_iid/merge` refuses where the `sha` it names is not the request's head.

A live proof on a throwaway repository on 2026-11-26: a job with `actions: write` dispatched both dispatch jobs of the release workflow with the Actions token, and GitHub accepted both dispatches. `release-candidate` was dispatched on the trunk for the line `9.9`, so its ref guard skipped it. The merge job ran on the trunk and failed at its caller proof, because the caller `github-actions[bot]` holds no administrator role.

- <https://docs.github.com/en/rest/actions/workflows#create-a-workflow-dispatch-event>
- <https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#run-name>
- <https://docs.github.com/en/actions/reference/workflows-and-actions/contexts#github-context>
- <https://docs.github.com/en/rest/collaborators/collaborators#get-repository-permissions-for-a-user>
- <https://docs.gitlab.com/api/pipelines/#create-a-new-pipeline>
- <https://docs.gitlab.com/ci/variables/#restrict-pipeline-variables>
- <https://docs.gitlab.com/api/merge_requests/#merge-a-merge-request>

Bearing: `git:the-release-request-integrates-at-the-forge` and `release-state:the-operator-merges-through-the-verb`. Any writer can dispatch, so the job reads the caller's role; the run name carries the correlation the verb waits on; and the guidance step names the GitLab variable setting, which rk does not observe.

## Merge request pipelines and protected variables

Verified 2026-11-26. The merge request pipelines page names the setting "Allow merge request pipelines to access protected variables and runners", introduced in GitLab 18.1, under the heading "Access protected resources in merge request pipelines". Such a pipeline reaches the protected resources only where both branches are protected, both belong to the same project, and the user who starts it can push or merge to the target branch. A pipeline from a fork never reaches them. The projects API answers the setting as `protect_merge_request_pipelines`, a boolean, which its example responses show as `true`. Neither page states which value allows the access. GitLab's own source states it. The API entity in `lib/api/entities/project.rb` describes the attribute as "If `true`, protected CI/CD variables and runners are available in merge request pipelines", returned "only for users with at least the Maintainer role", and introduced in the API in GitLab 18.10 (issue 584488). `lib/api/helpers/projects_helpers.rb` accepts it on an update. Merge request 188008, "Mark CI Pipelines of MRs between protected branches as protected", added the setting in 18.1, behind the feature flag `protect_merge_request_pipelines`. It is off for existing projects and on for new ones. So `ci-permissions` writes `false`, and an answer without the attribute from 18.1 on leaves the access unproved. A live run on 2026-11-26 against a throwaway gitlab.com project at 19.7 read the attribute `true` after a PUT of `true`, and `false` after `rk setup step ci-permissions --apply`. A second live run on 2026-11-26 observed the effect. It ran a merge request from a protected source branch into the protected trunk of the same project, and its job read a protected variable that holds a plain marker. With the value that `ci-permissions` writes, `false`, the merge request pipeline read the variable as empty, and `CI_COMMIT_REF_PROTECTED` read `false`. With the setting turned to `true`, the next merge request pipeline of the same request read the marker, and `CI_COMMIT_REF_PROTECTED` read `true`. `rk setup step ci-permissions --apply` then wrote `false` again, and `rk setup check` reported `ci-permissions` and `protections-check` as satisfied. So the value `false` keeps a protected variable out of a merge request pipeline, as the entity text and merge request 188008 state. A Developer cannot push the source branch of such a request, because both of its branches are protected.

- <https://docs.gitlab.com/ci/pipelines/merge_request_pipelines/>
- <https://docs.gitlab.com/api/projects/>
- <https://docs.gitlab.com/ci/variables/>
- <https://gitlab.com/gitlab-org/gitlab/-/blob/master/lib/api/entities/project.rb>
- <https://gitlab.com/gitlab-org/gitlab/-/merge_requests/188008>

Bearing: `release-ref-rules:merge-request-pipelines-cannot-read-protected-variables`. The setting decides whether a Developer's merge request pipeline between two protected branches reads the release bot token.

## Protected GitLab CI/CD variables

Verified 2026-11-26. The CI/CD variables page states that a protected variable is "only available in pipelines that run on protected branches or protected tags", and that merge request pipelines can optionally access protected variables, which `protect_merge_request_pipelines` decides. The project-level variables API marks `value` as required on `PUT /projects/:id/variables/:key`, beside the optional `protected` and `masked`, and `GET /projects/:id/variables/:key` answers the stored `value` of a masked variable. A hidden variable cannot be revealed in the UI, and the API page does not state what a read of one answers. `glab variable update` takes the value from standard input, and keeps every attribute that the call does not set, so `--protected` sets the flag and leaves the rest.

A live proof on a throwaway gitlab.com project on 2026-11-26 compared the token before and after the flag. Before it, a Developer's pipeline on a branch of its own read `RELEASE_BOT_TOKEN` and created a release tag with it. After `bot-secrets` set the flag, a Developer's push pipeline on an unprotected branch, pipeline 3120478068, read the token empty, and its attempt to create a release tag with the token was refused. A pipeline that the API started on the protected trunk, pipeline 3120479454, still read the token. Its bot job created a release line, both release request branches, and a `v*` tag, then opened and refreshed both release requests. Each result came from a line whose marker the job built at run time, so no echoed command could match it.

- <https://docs.gitlab.com/ci/variables/>
- <https://docs.gitlab.com/api/project_level_variables/>
- <https://docs.gitlab.com/cli/variable/update/>

Bearing: `release-ref-rules:the-gitlab-bot-token-is-protected`. The update needs the value, so `bot-secrets` reads the stored value back to set the flag, and a token that rk stored masked, never hidden, reads back.

## GitHub environments for the bot secrets

Verified 2026-11-26. The deployments and environments reference states that environments, environment secrets, and deployment branch and tag policies are available in every public repository, and in a private or internal one only on GitHub Pro, GitHub Team, or GitHub Enterprise. On Free, environment secrets exist only in public repositories. A policy pattern is a Ruby `File.fnmatch` name matched against the run's `GITHUB_REF`, its wildcard matches no `/`, and branch and tag patterns are set apart. An environment secret reaches only a job that names the environment. The environments API creates or updates an environment with `PUT /repos/{owner}/{repo}/environments/{environment_name}`, whose `deployment_branch_policy` takes `protected_branches` and `custom_branch_policies` as opposite booleans, and null for every branch. The branch policies API lists, creates with `name` and `type` (`branch` or `tag`), and deletes the patterns, and needs `custom_branch_policies` set to `true`.

A live proof on a throwaway repository on 2026-11-26 held the release environment with a policy of six patterns: `master`, `release/*`, `release-plz-*`, `rk-release/master`, `rk-release/release/*`, and the tag pattern `v*`. Both bot secrets lived in the environment, and the repository held no copy. On the trunk, a job that named the environment minted the App token. The same job on a branch outside the policy failed before any step ran, with the annotations "Branch "p5-steal" is not allowed to deploy to release due to environment protection rules." and "The deployment was rejected or didn't satisfy other protection rules." On that branch, a job that named no environment read both secrets empty.

- <https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments>
- <https://docs.github.com/en/rest/deployments/environments>
- <https://docs.github.com/en/rest/deployments/branch-policies>

Bearing: `release-ref-rules:the-github-bot-secrets-live-in-the-release-environment`. A wildcard that matches no `/` is why the policy names one pattern per request base, and the repository copies of a secret reach every job that names no environment, which is why they go once every release ref names one.

## Rotating the GitHub App private key

Verified 2026-11-26. The page on managing private keys for GitHub Apps states that an App holds up to 25 private keys, and that a key does not expire, so its owner revokes it by hand. A new key comes from the App's settings, under Credentials, then Key pairs, then New key, and the browser downloads it as a PEM file once. GitHub keeps only the public half. The only key of an App cannot be deleted, so a new key comes first. The page advises more than one key, so that a rotation after a compromise costs no downtime.

- <https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/managing-private-keys-for-github-apps>

Bearing: the rotation subsection of the setup runbook. The old key keeps working until its deletion, so the runbook deletes it last, after `rk setup check` proves the new one.

## Who reads the bypass actors of a ruleset

Verified 2026-12-26. GitHub's [REST page for repository rules](https://docs.github.com/en/rest/repos/rules) states that "the `bypass_actors` property is only returned if the user making the API request has write access to the ruleset." The [permission table for GitHub Apps](https://docs.github.com/en/rest/authentication/permissions-required-for-github-apps) puts the update of a ruleset, `PUT /repos/{owner}/{repo}/rulesets/{ruleset_id}`, under the repository permission Administration with write access. So a token without it reads the rest of the ruleset, and the key is absent.

## Ruleset patterns and nested ref names

Verified 2026-11-26. GitHub's page on creating rulesets for a repository states that a ruleset targets branches or tags with `fnmatch` syntax, that "the `*` wildcard does not match directory separators (`/`)", and that `qa/**/*` takes "any number of slashes" after `qa`. The REST page for rulesets accepts `~ALL` in `conditions.ref_name.include` "to include all branches", and says nothing of tags. Ruby's `File.fnmatch` with `FNM_PATHNAME` gives the same answers: `refs/tags/**` matches `refs/tags/1.2.3` and not `refs/tags/x/1.2.3`, and `refs/tags/**/*` matches both. A live proof on a throwaway repository confirmed it the same day: with `release-tag-creation` over `refs/tags/**`, the Actions token was refused on `1.2.3` with "Cannot create ref due to creations being restricted", and created `x/1.2.3` with no error.

GitLab's page on protected branches lists `*gitlab*` as matching `master/gitlab/production`, so a GitLab wildcard crosses `/`, and `release/*` covers `release/a/b`.

- <https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/creating-rulesets-for-a-repository>
- <https://docs.github.com/en/rest/repos/rules>
- <https://docs.gitlab.com/user/project/repository/branches/protected/>

Bearing: `release-ref-rules:only-the-release-actors-create-a-release-tag` and `release-ref-rules:only-the-release-actors-write-a-release-branch`. Every GitHub release pattern takes the `**/*` form, and the GitLab patterns keep their single `*`.

## Release tag names on a Rust target

Verified 2026-11-26. The release-plz configuration page documents `git_tag_name` as the name "of the git tags that release-plz creates". Its default is `"v{{ version }}"` "for projects containing a single crate or workspaces containing just one public package", and `"{{ package }}-v{{ version }}"` "for workspaces containing more than one public package". A `[[package]]` entry can override it. The landed `release-plz.toml` sets `git_tag_name = "v{{ version }}"`.

The release workflow template of cargo-dist starts on a tag push that matches `**[0-9]+.[0-9]+.[0-9]+*`, after an optional `tag_namespace`. Its comment names tags "like "1.0.0", "v0.1.0-prerelease.1", "my-app/0.1.0", "releases/v1.0.0"". The filter pattern cheat sheet of GitHub Actions states that `*` "does not match the `/` character", that `**` "matches zero or more of any character", that `+` "matches one or more of the preceding character", and that `[]` matches one character "listed in the brackets or included in ranges". So the workflow starts on any tag that carries an `x.y.z` version, in any folder, release-plz's tags included.

GitHub's page on creating rulesets accepts character sets within square brackets, and it matches with Ruby's `File.fnmatch` under `FNM_PATHNAME`. Neither that page nor Ruby's page on filename matching states that `**/` matches zero folders, so a live proof settles it below. Ruby's own `File.fnmatch` with `FNM_PATHNAME` matches `refs/tags/**/*[0-9].[0-9]*.[0-9]*` against `1.2.3`, `x/1.2.3`, `v1.2.3`, `my-crate-v0.12.0`, and `a/b/c-v10.20.30-rc.1`, and not against `docs-snapshot`, `ci/2026`, `v1.2`, or `release/v2`. In the last segment of a tag, `*[0-9].[0-9]*.[0-9]*` takes every name that the cheat sheet reading of the workflow trigger takes, so the pattern is a superset of that trigger.

A live proof on a throwaway repository the same day put `release-tag-creation` over `refs/tags/**/*[0-9].[0-9]*.[0-9]*` through `rk setup step protect-tags --apply`, and read that include back. The Actions token, with `contents: write`, pushed four tags. GitHub refused three with "GH013: Repository rule violations found" and "Cannot create ref due to creations being restricted": a top-level `1.2.3-<lane>`, a nested `x<lane>/1.2.3`, and `v1.2.3-<lane>`. None of the three stood after the push. The top-level refusal shows that `**/` matches zero folders on GitHub. The same token created `docs-snapshot-<lane>`, which carries no `x.y.z` version. A token of the release App, minted with `permission-contents: write` alone, created `v1.2.4-<lane>`, and GitHub answered "Bypassed rule violations". `rk setup check` then reported `protect-tags` and `protections-check` as satisfied.

- <https://release-plz.dev/docs/config>
- <https://github.com/axodotdev/cargo-dist/blob/main/cargo-dist/templates/ci/github/release.yml.j2>
- <https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#filter-pattern-cheat-sheet>
- <https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/creating-rulesets-for-a-repository>
- <https://docs.ruby-lang.org/en/master/file/filename_matching_md.html>

Bearing: `release-ref-rules:only-the-release-actors-create-a-release-tag`. On a Rust target on GitHub, the creation ruleset covers `refs/tags/**/*[0-9].[0-9]*.[0-9]*`, and a tag with no `x.y.z` version stays open.

## A bypass actor merges by choosing the bypass

Verified 2026-11-26. GitHub's page on creating rulesets for a repository states that a bypass actor that must open a pull request "can then choose to bypass any branch protections and merge that pull request". The manual of `gh pr merge` describes `--admin` as "Use administrator privileges to merge a pull request that does not meet requirements", and `--match-head-commit` as the head the request must match for the merge. A live proof on a throwaway repository the same day: the release App, a bypass actor of the updates ruleset alone, dispatched the merge of a green release request with `gh pr merge` and no `--admin`. Every guard of the merge job passed, and `gh` refused with "the base branch policy prohibits the merge" and the hint to add `--admin`. The request read `mergeStateStatus` `BLOCKED` and `mergeable` `MERGEABLE`, with both required checks green. In the same run the repository administrator merged a green request through `PUT /repos/{owner}/{repo}/pulls/{number}/merge`, and the Actions token got HTTP 405 there, "Cannot update this protected ref".

- <https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/creating-rulesets-for-a-repository>
- <https://cli.github.com/manual/gh_pr_merge>

Bearing: `release-ref-rules:only-the-release-actors-update-the-trunk`. The merge job passes `--admin` beside `--match-head-commit`, and the trunk ruleset, which names no App, still holds the request rule, the required checks, and the strict policy against it.

## The release App creates a tag without Administration

Verified 2026-11-26. The `actions/create-github-app-token` action takes one `permission-*` input per permission, and a token minted with none carries every permission that the installation holds. A live proof on a throwaway repository the same day: a job in the release environment asked the release App for `permission-administration: read`, and the mint failed. A token of the same App minted with `permission-contents: write` alone created a release tag by `git push`. The push passed the `creation` rule of `release-tag-creation`, which names the App as a bypass actor. These proofs ran while that ruleset covered every tag, with `refs/tags/**/*`. The record "Release tag names on a Rust target" carries the proof under the narrowed pattern, where the App still creates a release tag. A second live proof the same day took the path of a release that the REST API creates with a new tag, through `POST /repos/{owner}/{repo}/releases`. In run 45853632886 the same narrow App token got HTTP 201 with a published release, and the tag then stood. In run 45853704217 the Actions token, with `contents: write`, got HTTP 422: "Validation Failed", "pre_receive Repository rule violations found" with "Cannot create ref due to creations being restricted.", and "Published releases must have a valid tag". No tag and no release stood after it.

- <https://github.com/actions/create-github-app-token>
- <https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/creating-rulesets-for-a-repository>
- <https://docs.github.com/en/rest/releases/releases#create-a-release>

Bearing: `release-ref-rules:only-the-release-actors-create-a-release-tag`, and the Administration bullet of `forges/github.md`. The creation rule stands without Administration, so the App holds no permission that edits the rulesets that bind it.
