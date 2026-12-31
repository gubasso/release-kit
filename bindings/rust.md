# Rust binding

| Axis                | Answer                                  |
| ------------------- | --------------------------------------- |
| Version file        | `Cargo.toml`                            |
| Release-request bot | release-plz                             |
| Registry and auth   | crates.io, trusted publishing over OIDC |
| Artifact builder    | cargo-dist                              |

`rk init --technology rust --release-driver rust` lands `release-plz.toml`, `dist-workspace.toml`, and the publish workflow `.github/workflows/release-plz.yml`.

The artifact-builder answer holds on GitHub only. cargo-dist generates CI for GitHub Actions and for no other forge, so `(rust, gitlab)` has no artifact builder: the release page carries no installers, and [operate](../method/03-operate.md) step 5 has nothing to wait for. That is a smaller product, not a broken one — [the diff surface](../method/05-diff-surface.md) already contemplates an axis whose answer is nothing.

The registry-and-auth answer is narrower on GitLab too: crates.io trusted publishing covers GitHub Actions and GitLab.com only, the GitLab path in public beta, with no self-hosted support. A self-hosted GitLab therefore cannot satisfy the OIDC half of [the invariants](../method/01-invariants.md) and falls back to a long-lived token; `rk setup` reports that at its first step rather than letting it surface when the trusted publisher will not register.

## The workflows

`release-plz.yml` is the publish workflow: it is the filename registered at crates.io, and the only workflow declaring `id-token: write`. It carries two push jobs — the release-request maintainer, which keeps the bump-and-changelog pull request open against the trunk, and the tag-and-publish half, which fires on the push that lands the bump — and the `release-candidate` job, which runs only on a dispatch.

`release.yml` is the artifact workflow and cargo-dist generates it. Never edit it by hand: a hand edit is silently reverted at the next `dist generate`. Change `dist-workspace.toml` and regenerate instead, and bump the `cargo-dist-version` pin there deliberately — regenerate and read the diff. It is never registered at crates.io. The one project that edits it is the one whose own audit gates reject the generated shell, and that project pays for the edit with `allow-dirty` and a hand-porting duty: see [when the generated workflow fails the project's own gates](#when-the-generated-workflow-fails-the-projects-own-gates).

The tag push retriggers `release.yml` only because the publish jobs authenticate with a GitHub App token; a tag pushed with `GITHUB_TOKEN` starts no workflow.

On GitHub, an operator mints a release candidate on a release line by dispatching `release-plz.yml` with three inputs: `line`, the line's `<major>.<minor>`, `expect`, the full commit SHA of the line's tip they read, and `promote`, false by default. The `release-candidate` job checks out that line under the app token, runs `rk lines mint`, and then runs `release-plz release` under a config it derives from `release-plz.toml`, with `release_always = true` in place of `false`. release-plz tags the candidate's commit and publishes it to crates.io as a prerelease, and the tag push builds its installers. With `promote` set, the job writes the newest candidate's stable version and publishes nothing, and the line's release request then proposes that version. While a line carries a candidate's version, its request half opens no request. With no `[dev_environment]`, the job installs `rk` through the shell installer of the release that landed the workflow. With one, it runs `rk` and release-plz through the recorded prefix, so the environment must carry `rk`, which the project's tool manager installs. Where the environment carries no `rk`, record `rk = "installer"` in the table: the job then installs `rk` at the landing version onto its PATH after the setup, and still runs it through the prefix, on GitHub through `$GITHUB_PATH` and on GitLab through a directory the job exports. On GitLab, the installer runs the published GNU/Linux `rk`, so the recorded image must carry `ldd` and the glibc loader. A Debian or Ubuntu based image carries both. The bare `nixos/nix` image carries neither, so a target on it records an image that does.

On GitLab, an operator mints a candidate by running the manual `release-candidate` job of a line's pipeline, with the variables `LINE`, the line's `<major>.<minor>`, and `EXPECT`, the full commit SHA of the line's tip they read. With `PROMOTE=true`, the job writes the newest candidate's stable version and publishes nothing. The job refuses a pipeline of another line, runs `rk lines mint`, and runs `release-plz release` under the same derived config. It exchanges the crates.io token where the crate publishes, and then rewrites the release's description to name the candidate and its install command, because a GitLab release carries no prerelease badge. While a line carries a candidate's version, the `release-request` job opens no request, and every release job holds a resource group per branch, so one line's release never waits on another's. `rk` comes from the recorded environment where one is recorded, unless the table records `rk = "installer"`, as the key's row in the table above says, and otherwise from the shell installer of the release that landed the pipeline.

On GitLab, `.gitlab-ci.yml` is the one landed pipeline, and a project declares its own jobs in `.gitlab/ci/project.yml`, which the rendered parent triggers as a child pipeline; [the forge document](../forges/gitlab.md) carries the rules that file follows.

### The development environment

By default, each release job installs its own tools: `dtolnay/rust-toolchain` and `release-plz/action` on GitHub, and the `rust:1` image with a downloaded release-plz binary on GitLab. Both forges run the release-plz that `versions.toml` pins: the action step names it through its `version` input, and the GitLab job downloads that release. So the binary that CI runs moves only with the registry row, never with the action's own default. A project whose rule is that CI installs no project tool outside its own development environment records how a command runs there, in the `[dev_environment]` table of `.release-kit/config.toml`. release-kit assumes no environment manager and reads none from a file the target carries. The operator writes the table, and the next `rk upgrade --apply` renders the release jobs through it. With no table, the jobs render as they did before the table existed.

| Key                    | What it holds                                                                                                                                                                      |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `run`                  | The command prefix, such as `nix develop --command`, `mise exec --`, or `devbox run --`. An empty `run` states that the project gives no answer and clears a recorded one.         |
| `github.setup`         | The action steps that put the environment on a GitHub runner, in both release jobs.                                                                                                |
| `github.cache`         | The action steps that cache it, in the release-request job only.                                                                                                                   |
| `gitlab.image`         | The image of the GitLab release jobs.                                                                                                                                              |
| `gitlab.before_script` | Lines those jobs run first, where the image needs them.                                                                                                                            |
| `rk`                   | `environment`, the default, or `installer` where the environment carries no `rk`: each job that runs `rk` then installs it at the landing version and still runs it through `run`. |

Each step is `uses`, pinned to a full commit SHA, an optional `tag` that renders as the trailing comment, and optional `with` inputs. An unpinned reference refuses as `config-invalid` and names its key. A `run` with no `github.setup` refuses on GitHub, and one with no `gitlab.image` refuses on GitLab.

The cache stays out of the publishing job. That job holds `id-token: write` and a contents token, and any workflow that writes the same cache could feed it.

With an answer, the release jobs run `release-plz release` and `release-plz release-pr` through the prefix, and set the git identity of the release app with the runner's `gh`. The environment carries what the action installed before:

- release-plz and the Rust toolchain. No action `version` input reaches this path, so the environment owns the release-plz version. A crate that publishes to no registry needs release-plz 0.3.168 or later: from that release on, git-only mode reconstructs the last release without packaging it.
- `cargo-semver-checks`, where `release-plz.toml` sets `semver_check = true`.
- `dist`, at the pin of `dist-workspace.toml`, where the target builds artifacts. The dist jobs take it from the environment too, as [the artifact workflow pin](#the-artifact-workflow-pin) shows.

The prefix keeps the caller's environment, because release-plz reads the GitHub OIDC variables to issue its crates.io token. `nix develop`, `mise exec`, and `devbox run` keep it. On GitLab, the image carries `curl` and `sed`, which the token exchange calls outside the prefix.

Before the first release under the answer, prove that the environment carries release-plz:

```bash
nix develop --command release-plz --version
# check: prints the release-plz version
```

Two example answers follow. The Nix answer is complete, with the pins this release reviewed. The mise answer shows the shape, and you fill in the pin of the release you review.

```toml
[dev_environment]
run = "nix develop --command"

[[dev_environment.github.setup]]
uses = "DeterminateSystems/nix-installer-action@90bb610b90bf290cad97484ba341453bd1cbefea"
tag = "v19"

[[dev_environment.github.cache]]
uses = "DeterminateSystems/magic-nix-cache-action@565684385bcd71bad329742eefe8d12f2e765b39"
tag = "v13"
with = { use-flakehub = false, use-gha-cache = true }

[dev_environment.gitlab]
image = "nixos/nix:2.35.2"
```

On GitLab, the official `nixos/nix` image enables neither `nix-command` nor `flakes`. There, `run` carries `--extra-experimental-features 'nix-command flakes'` as the first option after `nix`.

```toml
[dev_environment]
run = "mise exec --"

[[dev_environment.github.setup]]
uses = "jdx/mise-action@<commit of the release you review>"
tag = "<that release>"
```

### A crate that publishes to no registry

A crate that publishes to no registry records `profile.release.registry = "none"` in `.release-kit/config.toml`. The answer is valid for the rust driver alone, and an absent answer reads as `crates-io`. Under `none`, the landing seeds `release-plz.toml` with these two lines:

```toml
publish = false
git_only = true
```

In git-only mode, release-plz reads the last release from the `v*` tags that `git_tag_name` writes, tags each new release, and publishes nothing. The GitHub release still comes from cargo-dist on the tag push. The rendered `release-plz.yml` requests no `id-token: write`, the GitLab release job reads no registry token, `package-check` does not apply, and `rk release status` reads the release page as the publication. `rk status --check` fails a `release-plz.toml` whose `publish` and `git_only` contradict each other or the answer.

A target that moves back to crates.io sets the answer to `crates-io`, removes `git_only`, and sets `publish = true` in the same change, because a landing never rewrites the seeded file. Then it runs `rk upgrade --apply`, and the registry steps of `rk guide setup` apply again.

## The changelog

release-plz writes `CHANGELOG.md` in its own form, and the seeded `release-plz.toml` carries no `[changelog]` section. Do not add one to satisfy a formatter or a prose gate: exclude the changelog from those checks, as [generated files](./README.md#generated-files) says, together with the other files that the landing and cargo-dist write.

## Setup specifics

- Step 0 is `cargo publish --dry-run` plus reading `cargo package --list`. crates.io hard-rejects a publish with no `description` and rejects a `categories` value that is not a canonical slug; both surface here without credentials. `rk setup step package-check` runs that listing itself where `cargo metadata --no-deps` selects one default package whose manifest is the target's root `Cargo.toml`, and reports whether the `.crate` carries `SECURITY.md`, where the target requests the reporting policy, and whether it ships any file release-kit lands or owns, naming the `[package].exclude` entry for each. A virtual workspace, several default members, or a sole nested member gets the packaging result alone with the inclusion named unproved: `cargo package --list` prints no stable delimiter across several packages, and a nested package cannot include a file above its own root. Read the listing by hand for those shapes, per package, before the first release.
- The `.crate` hard limit is 10 MB. For a binary crate no consumer reads any file in the tarball beyond build inputs, so `exclude` in `Cargo.toml` keeps it lean. `exclude` is the safer default over `include`: `include` is an allowlist that drops `README.md` and a plain `LICENSE` unless each is listed. Exclude release-kit's own files as well: `/.release-kit` for the record and the configuration, and every other landed path except `SECURITY.md`, such as `/GLOSSARY.md`, `/AGENTS.md`, and `/nix/package.nix`. A packaged file a landing rewrites makes that landing a release with no code change, and `rk setup step package-check` names each one the crate still ships.
- Publishing needs a verified email on the account: an unverified one fails at the upload, after the token is minted.

### The artifact workflow pin

`versions.toml` owns the cargo-dist pin and `dist-workspace.toml` carries it, beside `pr-run-mode = "skip"`. The generated workflow is tag-only, because the forge resolves a job's `needs` inside one workflow file and the trunk protection requires one project-owned check: a plan job in the generated file is in no gate's `needs`, so it reports a status nothing holds and a red one merges anyway. The two proofs run as a job of the project's own gated workflow instead. Where the target records `[dev_environment]`, `dist` comes from that environment, at the pin. Otherwise, install it at the pin with the installer the workflow itself uses. Then prove the committed workflow is what that pin produces, and read what a release will build. With a recorded environment, run each `dist` command below through its `run` prefix and skip the installer.

```bash
PIN="$(grep -m1 '^cargo-dist-version' dist-workspace.toml | cut -d'"' -f2)"
curl --proto '=https' --tlsv1.2 -LsSf \
  "https://github.com/axodotdev/cargo-dist/releases/download/v$PIN/cargo-dist-installer.sh" | sh
dist --version
# check: prints the pin
dist generate
git diff --stat .github/workflows/release.yml
# check: no diff
dist plan
# check: prints the artifact list for every target in dist-workspace.toml
```

The same two proofs, as the jobs the project's gate needs. Both ids join that gate's `needs` beside the project's other jobs, and the pin is read from the file so a `cargo-dist-version` bump moves the job with it. The tracked check runs before the generate, because `git diff` compares the index with the working tree and shows no untracked path: without it, a request deleting the workflow regenerates it and diffs clean. The extraction reads the one presentation the seed writes, so a requoted or indented key yields no pin; the emptiness check and the version assertion make that failure loud rather than a silently wrong version. The block below is the installer form, for a target with no `[dev_environment]`. The environment form follows it. A target large enough to split its CI across called workflows keeps the job in whichever called file the gate reaches, which is the one escape from a single gated file.

```yaml
dist-plan:
  runs-on: ubuntu-latest
  outputs:
    plan: ${{ steps.plan.outputs.plan }}
  steps:
    - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
    - name: install dist at the configured pin
      run: |
        set -euo pipefail
        pin="$(grep -m1 '^cargo-dist-version' dist-workspace.toml | cut -d'"' -f2)"
        [ -n "$pin" ] || { echo "dist-workspace.toml names no cargo-dist-version"; exit 1; }
        curl --proto '=https' --tlsv1.2 -LsSf \
          "https://github.com/axodotdev/cargo-dist/releases/download/v$pin/cargo-dist-installer.sh" | sh
        echo "$HOME/.cargo/bin" >> "$GITHUB_PATH"
        echo "DIST_PIN=$pin" >> "$GITHUB_ENV"
    - name: dist runs at the configured pin
      run: dist --version | grep -Fq "$DIST_PIN"
    - name: the committed workflow is what the pin produces
      run: |
        set -euo pipefail
        git ls-files --error-unmatch -- .github/workflows/release.yml > /dev/null
        dist generate
        git diff --exit-code -- .github/workflows/release.yml
    - name: the configuration produces a viable release
      id: plan
      run: |
        set -euo pipefail
        dist plan --output-format=json > plan-dist-manifest.json
        echo "plan=$(jq -c . plan-dist-manifest.json)" >> "$GITHUB_OUTPUT"

dist-build:
  needs: dist-plan
  strategy:
    fail-fast: false
    matrix: ${{ fromJson(needs.dist-plan.outputs.plan).ci.github.artifacts_matrix }}
  runs-on: ${{ matrix.runner }}
  container: ${{ matrix.container && matrix.container.image || null }}
  steps:
    - name: enable windows longpaths
      run: git config --global core.longpaths true
    - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
      with:
        persist-credentials: false
        submodules: recursive
    - name: install Rust where the container has none
      if: ${{ matrix.container }}
      run: |
        if ! command -v cargo > /dev/null 2>&1; then
          curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
          echo "$HOME/.cargo/bin" >> "$GITHUB_PATH"
        fi
    - name: install dist
      run: ${{ matrix.install_dist.run }}
    - name: dist runs at the configured pin
      shell: bash
      run: |
        set -euo pipefail
        pin="$(grep -m1 '^cargo-dist-version' dist-workspace.toml | cut -d'"' -f2)"
        dist --version | grep -Fq "$pin"
    - name: install the system packages the target needs
      run: ${{ matrix.packages_install }}
    - name: build the matrix target
      env:
        DIST_ARGS: ${{ matrix.dist_args }}
      shell: bash
      run: |
        set -euo pipefail
        # shellcheck disable=SC2086
        dist build $DIST_ARGS
```

`dist-build` builds every target before a merge. Its matrix is the `ci.github.artifacts_matrix` of the plan, the same matrix the generated `release.yml` builds from on the tag, so a target added to `dist-workspace.toml` joins the gate with no edit here, and a target the code cannot build fails the request instead of the release that already pushed its tag. A matrix job inherits nothing from `dist-plan`, so each one checks out, installs dist from the plan's own install step and proves the pin, runs in the matrix container where one is named, and installs the matrix's system packages, the way the generated template's `build-local-artifacts` job does.

A target that records `[dev_environment]` takes `dist` from that environment in both jobs and installs no `dist` of its own, because the environment owns the tool. Each job takes the recorded `github.setup` steps and may take the `github.cache` steps, since neither job publishes or holds a write token. The environment carries the toolchain and the system packages, so the job installs neither. The pin is still read from `dist-workspace.toml`, an empty pin still refuses, and a step still fails where the environment carries another `dist` than the pin. Every `dist` command runs after the recorded `run` prefix, word for word. `rk status --check` reads `dist build` and `dist plan` after exactly that prefix, or after `nix develop … --command`, `mise exec --`, or `devbox run --`, and reports `dist-build-unreadable` after any other words. The block shows the Nix answer above. Write the recorded prefix and steps in their place. A matrix runner that the environment cannot reach, such as Windows for Nix, keeps the installer form in a job of its own.

```yaml
# The environment form, for the answer run = "nix develop --command".
dist-plan:
  runs-on: ubuntu-latest
  outputs:
    plan: ${{ steps.plan.outputs.plan }}
  steps:
    - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
      with:
        persist-credentials: false
    - uses: DeterminateSystems/nix-installer-action@90bb610b90bf290cad97484ba341453bd1cbefea # v19
    - uses: DeterminateSystems/magic-nix-cache-action@565684385bcd71bad329742eefe8d12f2e765b39 # v13
      with:
        use-flakehub: false
        use-gha-cache: true
    - name: read the configured pin
      run: |
        set -euo pipefail
        pin="$(grep -m1 '^cargo-dist-version' dist-workspace.toml | cut -d'"' -f2)"
        [ -n "$pin" ] || { echo "dist-workspace.toml names no cargo-dist-version"; exit 1; }
        echo "DIST_PIN=$pin" >> "$GITHUB_ENV"
    - name: dist runs at the configured pin
      run: nix develop --command dist --version | grep -Fq "$DIST_PIN"
    - name: the committed workflow is what the pin produces
      run: |
        set -euo pipefail
        git ls-files --error-unmatch -- .github/workflows/release.yml > /dev/null
        nix develop --command dist generate
        git diff --exit-code -- .github/workflows/release.yml
    - name: the configuration produces a viable release
      id: plan
      run: |
        set -euo pipefail
        nix develop --command dist plan --output-format=json > plan-dist-manifest.json
        echo "plan=$(jq -c . plan-dist-manifest.json)" >> "$GITHUB_OUTPUT"

dist-build:
  needs: dist-plan
  strategy:
    fail-fast: false
    matrix: ${{ fromJson(needs.dist-plan.outputs.plan).ci.github.artifacts_matrix }}
  runs-on: ${{ matrix.runner }}
  steps:
    - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
      with:
        persist-credentials: false
        submodules: recursive
    - uses: DeterminateSystems/nix-installer-action@90bb610b90bf290cad97484ba341453bd1cbefea # v19
    - uses: DeterminateSystems/magic-nix-cache-action@565684385bcd71bad329742eefe8d12f2e765b39 # v13
      with:
        use-flakehub: false
        use-gha-cache: true
    - name: dist runs at the configured pin
      run: |
        set -euo pipefail
        pin="$(grep -m1 '^cargo-dist-version' dist-workspace.toml | cut -d'"' -f2)"
        [ -n "$pin" ] || { echo "dist-workspace.toml names no cargo-dist-version"; exit 1; }
        nix develop --command dist --version | grep -Fq "$pin"
    - name: build the matrix target
      env:
        DIST_ARGS: ${{ matrix.dist_args }}
      run: |
        set -euo pipefail
        # shellcheck disable=SC2086
        nix develop --command dist build $DIST_ARGS
```

By default, the dist artifacts build in CI alone, in `dist-build`. A full build with the dist profile is too costly for every push, and a target that needs another runner can build only in CI. So the binding teaches no local `dist build` hook. A target that wants one opts in explicitly and sets up the hook itself. The two proofs of `dist-plan`, the generate-and-diff check and `dist plan`, cost far less. Where the development environment carries `dist`, a target can also run them in a local pre-push hook. That hook is an option, not a default.

The job runs on every pull request. A job with an `if:` condition, or a workflow with a `paths` filter, does not prove every merge, so `rk status --check` reports `dist-build-conditional` as a limitation and counts no target for it. A macOS or Windows runner costs minutes on a private repository, and whether a target gets a supported way to run the build on fewer requests is an open question. Every GitHub target with an automatic release is public today, where the runners cost nothing.

`rk status --check` reports `dist-target-unbuilt` for each target of `dist-workspace.toml` that no job the gate needs builds. The gate is the job whose check context is `setup.required_check`; where that names nothing, every job of every pull-request workflow is judged, and the report states the limitation `gate-unnamed`. A gate it cannot resolve to one job reports `gate-unresolved`, a gate in a workflow that runs on neither `pull_request` nor `merge_group` reports `gate-not-on-requests`, and a `dist build` whose arguments or matrix it cannot read reports `dist-build-unreadable` rather than passing.

`rk status --check` judges the committed workflow against `dist-workspace.toml` without `dist` installed: every reference the workflow runs is immutable, it is the configuration's own value wherever the configuration pins that action, a step the check cannot resolve is reported rather than passed, and an attest step is present while `github-attestations` is true. It reads from the workflow to the configuration, so a pin the workflow never runs is the target's own tuning; a table entry naming a movable tag pins nothing, so every reference is judged for itself whatever the configuration says about it. It reads the grammar cargo-dist writes — block and flow steps, quoted and unquoted keys — and a workflow hand-authored in some further YAML presentation is beyond a text reader, which is one more reason the `dist generate` proof above stays the whole-file check. It is the gate a target carries after the landing, and the `dist generate` proof above stays the stronger check, because only regenerating sees the rest of the workflow body. It also faults a configuration whose `pr-run-mode` is not `skip`, and a generated workflow that still carries a pull-request trigger, because the two are the same defect at the two ends of the generator. A workflow that was never generated is reported by nothing: `rk init` writes none, so generating it is a step the operator owes. The generated workflow always builds with `--profile dist`; only `dist init` writes `[profile.dist]`, while `dist generate --mode ci` never touches `Cargo.toml`, and cargo-dist fixes `dist` as a constant with no configuration key. `rk status --check` therefore requires that root profile whenever parsed configuration selects GitHub CI.

### When the generated workflow fails the project's own gates

cargo-dist's output does not pass a strict workflow audit. It interpolates `${{ }}` expressions into `run:` bodies, and it leaves several shell expansions unquoted. A project that runs zizmor or actionlint over `.github/workflows/` therefore sees findings it did not author. Both defects are open upstream, so no `cargo-dist-version` bump removes them.

The proof above and a hand-hardened workflow cannot both hold, because only cargo-dist's unmodified output satisfies the proof. The project chooses one, and the choice is the project's, not this convention's.

- Keep the proof: the project commits the generated file as it is, and records each accepted finding in its own audit configuration, with the upstream issue that retires it. The workflow stays provably equal to what the pin produces.
- Keep the hardening: the project sets `allow-dirty = ["ci"]` in `dist-workspace.toml`, edits the workflow, and runs `dist plan` and `dist build` alone in CI. The `dist generate` proof comes out of the gate, and `rk status --check` becomes the only judge the workflow still has.

The second path carries an obligation that the first one automates. At every `cargo-dist-version` bump the operator regenerates into a scratch copy, reads the whole diff, and ports every change except the hardening. The project records that duty where its operator meets it. A project that takes this path silently keeps the hardening for one release and loses it at the next bump.

### The first version

The first publish is manual: the placeholder 0.0.1 of `rk guide setup` step 5, with no code of the project. The release workflow then publishes the first real version and tags it. That rests on the [source of release-plz 0.4.3](https://github.com/release-plz/release-plz/blob/release-plz-v0.4.3/crates/release_plz_core/src/command/release.rs#L701-L704) and on one local run of `release-plz update`, not on a live first release.

### The bootstrap token

The registry exposes token creation in the browser only: the New API Token form at `crates.io/settings/tokens`. Mint the narrowest token that can do the job.

1. Click New Token.
2. Name: the crate and the job, `<crate> bootstrap publish`.
   - the field grants nothing; it is the label the token list shows
3. Expiration: pick 7 days from the dropdown.
   - it defaults to 90 days, and 7 is the shortest preset; the token has one job
   - the line beside the dropdown reads "The token will expire on" the date seven days out
4. Scopes: check `publish-new`, Publish new crates. Leave the other four unchecked.
   - `publish-update`, `yank`, `change-owners`, and `trusted-publishing` are jobs this token never does; the trusted publisher is registered in the crate's own settings, with no token
5. Crates: click Add pattern, then enter the crate's name.
   - a pattern also matches crates published after the token is created, so the unclaimed name binds
   - an empty list reads Unrestricted, which is wider than the job
6. Click Generate Token.
7. Copy the value from the new row.
   - the copy icon renders only where the browser exposes a clipboard; without one, select the shown value and copy it by hand
   - the value is shown this once; a token left uncopied is revoked and reminted, never guessed
   - check: the row reads Scopes: publish-new, Crates: the crate's name, and Expires in 7 days

One command then takes the value from a hidden prompt, in bash and in zsh. The variable lives in that subshell alone, and nothing writes the token to the disk, as `cargo login` does:

```bash
( printf 'crates.io token: '; read -rs CARGO_REGISTRY_TOKEN && echo && export CARGO_REGISTRY_TOKEN && cargo publish )
# check: prompts, then cargo reports the upload
```

### The trusted publisher

crates.io exposes this in the browser only, once per package.

1. Open `crates.io/crates/<crate>/settings`.
2. Under Trusted Publishing, choose Add, then GitHub.
3. Fill the form.
   - Repository owner: the account or organization
   - Repository name: the repository
   - Workflow filename: `release-plz.yml`
   - Environment: the name that `protection.release_environment` gives, `release` by default
     - leave it empty where the publishing jobs of `release-plz.yml` name no environment
     - on GitLab, leave it empty, because the rendered jobs name none
4. Choose Add.
5. Read the Trusted Publishing table back on that page.
   - check: it lists the owner, the repository, `release-plz.yml`, and the environment where you named one

With the environment named, no job outside it can publish. Both jobs that publish, `release-plz-release` and `release-candidate`, run in it. A publisher registered with an empty field keeps working and needs no step.

The filename is the invariant: `release-plz.yml` publishes, `release.yml` builds installers and is never registered. The `release-candidate` job runs in `release-plz.yml` for the same reason: the publisher names that file, so a second workflow file could not publish. Its second release-plz config, with `release_always = true`, is a config the job derives from `release-plz.toml` at run time, not a second workflow and not a landed file. That one key releases the candidate's commit, which no release request carries. The workflow needs nothing added — `release-plz.yml` already carries `id-token: write` on its release job and sets no `CARGO_REGISTRY_TOKEN`, which is the trusted-publishing form release-plz documents; `rust-lang/crates-io-auth-action` belongs to hand-written publish workflows, not to this one.

Enforcement is the separate "Require trusted publishing for all new versions" checkbox on the same settings page, enabled only after one proven OIDC release; reload the page and the setting reads as enabled. From there every token publish is rejected, and the hand-publish escape in [recovery](../method/04-recovery.md) starts by turning it off.

### Revoking the bootstrap token

Open `crates.io/settings/tokens`, then click Revoke next to the bootstrap token.

- check: the list shows the token as revoked, or no longer shows it
- only where you ran `cargo login`: run `cargo logout`, which clears the copy on this host

The package then has exactly one publishing path.

### The Nix capability

An opt-in beside the release automation, off by default: `rk init --nix-packaging` lands `nix/package.nix` (seeded — a starting point the project tunes) and a seed `flake.nix` and `flake.lock` pair where the target has none (a target's own flake is never touched, and `rk init` reports what it withholds and why). The landed set is the same on both forges, because the proof is a job of the project's own gated pipeline rather than a landed one; the binding serves that job for each forge below. A shape the seed cannot serve lands nothing, with the missing piece named — the seed reads `Cargo.toml` through `importTOML`, builds from the committed `Cargo.lock`, and smokes the crate's binary, so it supports one crate with a `[package]` table, a lock, and an implicit `src/main.rs` binary or an explicit `[[bin]]` entry; a workspace root, a lib-only crate, or an uncommitted lock is withheld. The capability promises a buildable flake and its proof, never presence in nixpkgs; registry distribution is the target's own later step. After landing: run `nix build .#default` once, resolve the license `TODO(release-kit)` in the seed, and commit the pair with the record. A consumer then pins the project as a flake input at a release tag, `github:<owner>/<repo>/vX.Y.Z`, and bumps by editing the tag and running `nix flake update <input>`; a later `nix flake update` in the target itself refreshes the seed lock. Deeper distribution tiers — a nixpkgs submission, a binary cache — carry maintainer commitments and stay deliberate, separate steps.

On github, the job that proves the same build in CI. Its id joins the gate's `needs` like any other. `nix build .#default` runs first, because `nix flake check` builds only the `checks` output, so without it a repository whose flake release-kit did not author goes green having never compiled `nix/package.nix`.

```yaml
nix:
  runs-on: ubuntu-latest
  steps:
    - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
    - uses: DeterminateSystems/nix-installer-action@90bb610b90bf290cad97484ba341453bd1cbefea # v19
    - uses: DeterminateSystems/magic-nix-cache-action@565684385bcd71bad329742eefe8d12f2e765b39 # v13
      with:
        use-flakehub: false
        use-gha-cache: true
    - run: nix build .#default
    - run: nix flake check
```

On gitlab, the same proof as a job of `.gitlab/ci/project.yml`, the file the project owns and the landed pipeline triggers as a child pipeline; [the forge document](../forges/gitlab.md) carries the rules that file follows.

```yaml
nix:
  image: nixos/nix:2.35.2
  script:
    - nix --extra-experimental-features 'nix-command flakes' build .#default
    - nix --extra-experimental-features 'nix-command flakes' flake check
```

Three things the shape rests on. The official `nixos/nix` image enables neither `nix-command` nor `flakes`, and both commands need them, so without the flags the job fails on every target. The job carries no `stage:` and no `merge_request_event` rule: it runs inside the child pipeline, where `CI_PIPELINE_SOURCE` reads `parent_pipeline`, so that rule could never match, and the bridge already restricts the child to merge requests — use `CI_MERGE_REQUEST_ID` where a rule is wanted. And `nix build` runs before `nix flake check` for the same reason it does on github.

### The code scanning capability

`rk init --code-scanning <provider>` lands one static analysis workflow, and the provider is the target's choice between two answers with different costs.

`codeql` is GitHub's own analyzer and this binding's best result. It scans `rust` with `build-mode: none`, so no toolchain and no build runs in the job. Its terms cover an open-source codebase alone, so the landing reads this binding's declared licence first: the `license` field of the target's `Cargo.toml`. That SPDX expression must state an open-source codebase, which is two conditions at once: every reader of it obtains an OSI-approved grant, and every identifier in it is one this release recognizes, either OSI-approved or a Creative Commons term over material that is not code. A conjunction of the two states one, because a project that licenses its prose apart from its source adds an obligation over the prose and withdraws no grant over the code; a disjunction carrying an unapproved arm does not, because the reader may take that arm. A licence that states no such codebase, a `license-file` in place of a `license`, and an absent field each refuse the pair by name and land nothing, because a workflow whose terms the codebase does not satisfy is a licence violation this convention does not commit on a target's behalf. Both lists are compiled rather than fetched, so an identifier neither carries reads as unrecognized and the refusal says so.

`semgrep` is Semgrep Community Edition and carries no licence condition on the codebase it scans, so it is the answer for a target whose licence codeql cannot cover. It runs on either forge. The job names the public `p/rust` ruleset rather than `--config auto`, which asks the registry which rules apply and needs an account token this convention does not ask a target to hold.

A licence that lapses after the landing is a warning in `rk status`, under the code `code-scanning-licence`, and `rk status --check` still exits 0. The target is not broken, and the licensing decision is the operator's.

The scan reads this binding's own language and no other. The CodeQL arm fixes `languages: rust` and both Semgrep arms name the `p/rust` ruleset, so the workflows live in this binding's own pairs rather than in a forge's technology-independent shared zone, and a landing for a binding that ships no scanner refuses `--code-scanning` by name. The `actions` language is left out: the exclusion that would spare the generated release workflow is undocumented for it, so a scan there reports findings on a file this convention does not write.

Three providers were considered and refused, named here rather than left for each target to rediscover.

- Sonar: its Rust analyzer works through Clippy and needs Cargo and Clippy on the analysis machine, so adopting it routes analysis a landed target already runs through a third-party service to earn credit for it.
- Qodana: `qodana-rust` is a paid linter that cannot run under the Community licence, though `JetBrains/qodana-action` is the cheapest route to a maximum score.
- Snyk: an account and a quota.

## Operate specifics

- release-plz counts a commit toward the crate only where the commit changes a file `cargo package --list` prints. A commit changing only excluded files is invisible to the bot: a `feat`, `fix`, or `perf` there reaches neither the changelog nor a release, so give it a packaged change or a type that states no release intent. `rk integrate` warns before its gate when a local integration would land one.
- A counted commit asks for a release only with a releasing type. The request job runs `rk release eligible` before release-plz `release-pr`, and skips `release-pr` with the reason logged unless a commit since the last release tag that touched the packed files is a `feat`, `fix`, or `perf` commit or marks a breaking change. The packed files are `cargo package --list` at `HEAD` and at the tag, and `Cargo.lock` for a package with a binary target, whose real commits the verb reads from git. A counted `build:` or `chore:` commit still rides in the changelog of the next request. The seeded `release-plz.toml` takes no `release_commits` key: release-plz shows a lock-only change only as its synthetic `chore: update Cargo.lock dependencies` line, so that filter would never release a lock-only security update.
- The verb judges the one member release-plz releases: a member whose `release` key is not `false`, and that Cargo lets publish or that is `git_only`. An `xtask` with `publish = false` beside a registry crate is skipped, and a single `git_only` crate with `publish = false` is judged. A workspace that releases more than one package refuses, because the tag shape below names one.
- Three limits stand. release-plz counts a lock change only where an entry the last release had moves, so an added lock entry can answer eligible and still open nothing. Its changelog shows the synthetic lock line rather than the `fix(deps)` subject, so the release request's changelog is corrected by hand where an advisory must show. `cargo package --list` lists `Cargo.lock` for a library too, and the verb counts it only for a binary, as release-plz does.
- A dependency update that changes what ships is `fix(deps)`, and one for development only is `chore(deps-dev)` or `build(deps-dev)`. A security update is always `fix(deps)`, a lock-only one included, and its body names the advisory ID; the landed `rk-message` hook and the title check refuse an advisory under any other type.
- `release_always = false` in `release-plz.toml`: the release half fires only on the merge of the bot's own request, which the branch heuristic recognizes by its `release-plz-*` head branch, so an ordinary work merge publishes nothing and the release decision stays on the one merge button.
- `git_tag_name = "v{{ version }}"`: this tag shape assumes one released package and keeps GitHub tags inside the protection installed for `refs/tags/v*`. Because `release-plz.toml` is seeded, an existing target adds the line by hand. A target already releasing under the package-prefixed form moves its next tag to the `v{{ version }}` shape and splits its history across two conventions; an existing single-crate target changes nothing.
- `git_release_enable = false`: cargo-dist owns the GitHub release, because it is the half holding the installers. Both creating it leaves dist failing on an existing tag name and every release page empty. The tag stays release-plz's.
- `semver_check = false` for a binary-only crate, or one whose lib target exists only for its own tests; cargo-semver-checks gates the bump only when external consumers hold the API.
- `cargo binstall <crate>` resolves cargo-dist's artifacts from the first release with no configuration.
- The pinned release-plz is 0.4.3. Between 0.3.160 and the pin, no configuration key that the seed sets changed its meaning. The breaking entry of 0.4.0, pull request 3263, changes a library function and no key. Pull request 3280 in 0.4.2 rejects only an explicit `publish = true` on a package that Cargo cannot publish. Pull request 3282 in 0.4.1 concerns `changelog_include`, which the seed does not set.
- Two changes in that range move which commits ask for a release under the seed, with no key involved. From 0.4.2, a change to a dev-dependency requirement that a package takes from the workspace `Cargo.toml` through `workspace = true` asks for no release, unless it updates the `Cargo.lock` dependencies of a package with binaries. From 0.3.170, release-plz reads the package history across merged branches, and keeps a change that survives through another merge lineage.
- The git-only fixes are why the pin moved: pull request 3039 in 0.3.164 reconstructs a git-only package without verifying it, and pull request 3058 in 0.3.168 builds no crate archive for it.

## Provenance

- crates.io offers none. Trusted publishing authenticates the upload and stores no signature and no attestation, so a published crate gives a consumer nothing beyond the SHA-256 that `Cargo.lock` already records. Sigstore signing for crates.io remains a proposal, so this is the state to design around rather than wait out.
- The release artifacts carry it instead, which makes them the only verifiable half of a Rust release. `github-attestations = true` in `dist-workspace.toml` turns on GitHub Artifact Attestations. Only public repositories, and private repositories of an Enterprise-plan organization, are supported.
- The flag alone is not enough. Its default phase, `build-local-artifacts`, attests only the per-platform archives, because that phase's attest glob is scoped to the matrix target. The installers and the source tarball are global artifacts built in a later job, so the default leaves the documented `curl … | sh` install path unattested.
- The binding therefore sets `github-attestations-phase = "host"`: the host phase is the first point where every asset that will reach the release page is gathered in one place, and its attest step runs before the release is created, so nothing publicly reachable ever points at an unattested file. `github-release = "host"` pairs the release creation with that phase, as cargo-dist's reference asks.
- A second benefit of the host phase: the `host` job runs no project build steps, so the job holding the signing identity is isolated from the code it signs, which the default build phase is not.
- Every action this binding's workflows execute is pinned by full commit SHA, per [the invariants](../method/01-invariants.md); the readable tag beside each pin is the discovery ref `versions.toml` classifies and `rk versions --check` resolves.
- A consumer's minimum identity check is `gh attestation verify <file> --repo <owner>/<repo>`, which proves the repository alone; the release gate in `rk guide release` step 6 is the stronger form, binding the evidence to the release commit and the signing workflow. Nothing in the default install path runs either for them: `cargo binstall` supports minisign signatures only and does not check attestations, so the evidence is available on demand and enforced by no installer.

## Recovery specifics

- Withdraw with `cargo yank --version <v>`; reverse with `cargo yank --version <v> --undo`. Yank stops new resolution and breaks no existing lockfile.
- The hand-publish path is `cargo publish` with a token, and it fails against enforcement with a message that points at `cargo login`, not at the switch; turn enforcement off first, as [recovery](../method/04-recovery.md) orders.
