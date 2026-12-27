{
  description = "release-kit development shell and package";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # This repository's docs gate, taken as a dev dependency through a flake
    # input. The tag in this URL is the version and flake.lock is
    # the content pin; nothing else in this repository names an sdd version.
    # The predecessor was a revision installed by a CI step, because the last
    # release then carried neither a Nix package nor the gates this instance
    # runs. A released tag carries both now, so the pin is a tag and the CI
    # step is gone. Freshness is the manager's own verb: nix flake update
    # spec-driven-docs, with the URL's tag moved to match, followed by sdd
    # upgrade where the release moves the canon. The pinned release carries
    # a spec-driven-docs input of its own, its previous release; the empty
    # string points it at this flake, so flake.lock holds one sdd node.
    spec-driven-docs = {
      url = "github:gubasso/spec-driven-docs/v0.20.2";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.spec-driven-docs.follows = "";
      # Its rk serves only its own devShell, so it follows this flake's
      # input, and flake.lock nests no second rk.
      inputs.release-kit.follows = "release-kit";
      inputs.rust-overlay.follows = "rust-overlay";
    };
    # The rk that manages this repository: a released tag, as in every
    # consumer. It runs the hooks, rk worktree, rk integrate, and this
    # repository's own landing. The rk built from the tree runs only under
    # test, where a caller names target/debug/rk or cargo run. The tag in
    # this URL is the version and flake.lock is the content pin. The
    # `exobrain outdated` line of .envrc warns about a newer release, and
    # `flake-edit update release-kit` moves the tag to it.
    #
    # The pinned release carries a release-kit input of its own, its previous
    # release. The empty string points it at this flake, so a pin move does
    # not nest the older release in flake.lock, one node per release.
    release-kit = {
      url = "github:gubasso/release-kit/v0.12.7";
      inputs.release-kit.follows = "";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.rust-overlay.follows = "rust-overlay";
      inputs.spec-driven-docs.follows = "spec-driven-docs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      spec-driven-docs,
      release-kit,
    }:
    let
      # The support claim, not a convenience: the one system named here is
      # the one CI natively builds and smokes, and the only platform this
      # project supports (packaging:an-advertised-system-is-a-proven-system).
      systems = [
        "x86_64-linux"
      ];
      eachSystem =
        f:
        nixpkgs.lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ (import rust-overlay) ];
            }
          )
        );
    in
    {
      packages = eachSystem (pkgs: rec {
        release-kit = pkgs.callPackage ./nix/package.nix { };
        default = release-kit;
      });

      devShells = eachSystem (
        pkgs:
        let
          toolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
          # The release jobs run this release-plz, so it stays at or above the
          # registry's pin in versions.toml: git-only mode packages no earlier
          # release from 0.3.168 on. nixpkgs carries 0.4.1, so the flake builds
          # the pinned release over the nixpkgs package. Drop the override once
          # nixpkgs carries the pin.
          release-plz = pkgs.release-plz.overrideAttrs (
            finalAttrs: prev: {
              version = "0.4.3";
              src = pkgs.fetchFromGitHub {
                owner = "release-plz";
                repo = "release-plz";
                rev = "release-plz-v${finalAttrs.version}";
                hash = "sha256-lUyhbf4KD9QVUBebgcrfTWkHV4PBxvNZMQlObCU8jwM=";
              };
              cargoDeps = pkgs.rustPlatform.fetchCargoVendor {
                inherit (finalAttrs) pname version src;
                hash = "sha256-wYDAx23ayZCHFTTB3bLHt7ar6FOh+9kIR0WexbvGeyc=";
              };
              buildInputs = prev.buildInputs ++ [
                pkgs.aws-lc
                pkgs.libgit2
                pkgs.sqlite
                pkgs.zstd
              ];
            }
          );
        in
        {
          # What belongs here: a tool this project pins that no more specific
          # owner declares, and a runtime the hook runner needs to build or run
          # a hook. A hook tool that the runner can build (typos, zizmor,
          # actionlint, md-toc, ...) is pinned in .pre-commit-config.yaml, and a
          # language library never enters this shell. What does not: the host
          # baseline. git and the hook runner, prek, come from the host:
          # .pre-commit-config.yaml declares the oldest prek it accepts, and
          # ci.yml installs that version. The exobrain CLI comes from the host
          # too, because a copy here would come first on PATH and hide a newer
          # host CLI. host-requirements.toml lists every host tool, and ci.yml
          # installs exobrain at the exobrain-tech tag that
          # .pre-commit-config.yaml pins. The Rust toolchain comes from
          # rust-toolchain.toml through the overlay so CI and local development
          # share one compiler. The installed package owns its own runtime
          # closure in nix/package.nix.
          #
          # rk is the pinned release of the release-kit input, not the tree's
          # build. The pinned rk judges only its own landing against its own
          # embedded sources, and the tests judge the tree's snippets.
          default = pkgs.mkShell {
            packages = [
              toolchain
              # rk, the previous release that manages this repository.
              release-kit.packages.${pkgs.stdenv.hostPlatform.system}.default
              spec-driven-docs.packages.${pkgs.stdenv.hostPlatform.system}.default
              pkgs.cargo-nextest
              pkgs.cargo-deny
              pkgs.just
              pkgs.dprint
              # The markdownlint-cli2 hook builds on this nodejs
              # (default_language_version in .pre-commit-config.yaml).
              pkgs.nodejs
              # The Verify lines of the specs that sdd ships call rg.
              pkgs.ripgrep
              pkgs.lychee
              # The shellcheck hook runs it from PATH, and the actionlint hook
              # runs it through ACTIONLINT_SHELLCHECK, below.
              pkgs.shellcheck
              # The nixfmt hook runs the nixfmt that `nix fmt` runs, the
              # formatter output below. statix has no hook in a language that
              # the hook runner builds.
              pkgs.nixfmt
              pkgs.statix
              pkgs.jq
              # The changelog test renders the landed cliff.toml seeds through
              # the git-cliff the release pipelines install: the same release
              # tarball at the pin versions.toml names, not the nixpkgs build,
              # which moves with the lock. The rk release engine refuses any
              # other version.
              (pkgs.stdenvNoCC.mkDerivation rec {
                pname = "git-cliff";
                version = "2.14.2";
                src = pkgs.fetchurl {
                  url = "https://github.com/orhun/git-cliff/releases/download/v${version}/git-cliff-${version}-x86_64-unknown-linux-musl.tar.gz";
                  hash = "sha256-+iHi/HAEb8/Q5D5eRhOHOreZr/PZ3IVZwA0xsnDkF9A=";
                };
                installPhase = ''
                  install -Dm755 git-cliff $out/bin/git-cliff
                '';
              })
              # The release jobs run release-plz from this shell, as
              # .release-kit/config.toml records, so CI installs no release
              # tool of its own.
              release-plz
              # dist, the latest cargo-dist release. Its callers: the dist-plan
              # and dist-build jobs of ci.yml, and the dist hook of
              # .pre-commit-config.yaml. dist-workspace.toml pins the same
              # version, and a CI step fails when the two differ. Should
              # nixpkgs lag the latest release, build it here over the nixpkgs
              # package, the way release-plz is built above.
              pkgs.cargo-dist
            ];
            # The shellcheck that the actionlint hook runs on the `run:` scripts
            # of the workflows. prek puts the folder of the go it uses first on
            # the PATH of a golang hook. Where the host go sits in /usr/bin, a
            # lookup by name finds the host shellcheck, so the hook takes a path.
            ACTIONLINT_SHELLCHECK = pkgs.lib.getExe pkgs.shellcheck;
          };
        }
      );

      checks = eachSystem (
        pkgs:
        let
          pkg = self.packages.${pkgs.stdenv.hostPlatform.system}.release-kit;
        in
        {
          # nix flake check builds only the checks output; packages are merely
          # evaluated, so the package itself is the first check.
          package = pkg;
          # The served-content canary plus the wrapper proof, offline. HOME is set
          # because the state-root probe is Hard by design with no home; only
          # PATH is cleared, so a failure here means the wrapper lost a tool,
          # not that the sandbox lost a variable. The greps hold the git
          # probe's own line, never doctor's exit code, so an unrelated soft
          # probe cannot flip the result.
          smoke = pkgs.runCommand "release-kit-smoke" { } ''
            export HOME=$TMPDIR
            PATH= ${pkgs.lib.getExe pkg} --version
            PATH= ${pkgs.lib.getExe pkg} method --list > /dev/null
            # the wrapper's PATH suffix supplies git and sh
            PATH= ${pkgs.lib.getExe pkg} doctor | grep -E '^  ok +git: '
            PATH= ${pkgs.lib.getExe pkg} doctor | grep -E '^  ok +sh: '
            # an operator's own override wins over the wrapped git
            PATH= RK_GIT_BIN=/nonexistent/git ${pkgs.lib.getExe pkg} doctor \
              | grep -E '^  failed +git: '
            touch $out
          '';
        }
      );

      formatter = eachSystem (pkgs: pkgs.nixfmt);
    };
}
