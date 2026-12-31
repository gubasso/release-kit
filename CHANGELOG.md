# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.12.9](https://github.com/gubasso/release-kit/compare/v0.12.8...v0.12.9) - 2026-12-31

### Fixed

- *(setup)* publish no python version by hand
- *(setup)* name only what rk needs in the guides
- *(setup)* retire only the configured branches

## [0.12.8](https://github.com/gubasso/release-kit/compare/v0.12.7...v0.12.8) - 2026-12-31

### Added

- *(landing)* let a project fold its corrections
- *(landing)* take the workflow guards by default

### Fixed

- *(setup)* upload a placeholder first on crates.io
- *(adopt)* name the workflow guards flag in the refusal
- *(branches)* prune merged branches with no upstream

## [0.12.7](https://github.com/gubasso/release-kit/compare/v0.12.6...v0.12.7) - 2026-12-27

### Fixed

- *(setup)* report hidden bypass actors as unknown

## [0.12.6](https://github.com/gubasso/release-kit/compare/v0.12.5...v0.12.6) - 2026-12-14

### Added

- *(landing)* state no agent policy in landed text ([#277](https://github.com/gubasso/release-kit/pull/277))

## [0.12.5](https://github.com/gubasso/release-kit/compare/v0.12.4...v0.12.5) - 2026-12-14

### Added

- *(setup/protection)* let merge apps merge under forge mode ([#274](https://github.com/gubasso/release-kit/pull/274))

### Fixed

- *(setup/protection)* judge release lines only where they apply ([#276](https://github.com/gubasso/release-kit/pull/276))
- *(detect)* read the forge from the configured remote URL ([#272](https://github.com/gubasso/release-kit/pull/272))
- *(deps)* update serde_json past three advisories ([#273](https://github.com/gubasso/release-kit/pull/273))

## [0.12.4](https://github.com/gubasso/release-kit/compare/v0.12.3...v0.12.4) - 2026-12-03

### Fixed

- *(snippets/github)* run the request gates on pull_request

## [0.12.3](https://github.com/gubasso/release-kit/compare/v0.12.2...v0.12.3) - 2026-11-28

### Fixed

- *(guidance)* apply the 0.12.0 setup before its commit

## [0.12.2](https://github.com/gubasso/release-kit/compare/v0.12.1...v0.12.2) - 2026-11-28

### Fixed

- *(setup)* refuse a trunk protection before it writes

## [0.12.1](https://github.com/gubasso/release-kit/compare/v0.12.0...v0.12.1) - 2026-11-28

### Fixed

- *(setup)* checkpoint an upgrade before the trunk runs it

## [0.12.0](https://github.com/gubasso/release-kit/compare/v0.11.0...v0.12.0) - 2026-11-27

### Added

- *(setup)* [**breaking**] refuse every identity but the operator and the release bot

### Fixed

- *(message)* skip paths outside the repository

## [0.11.0](https://github.com/gubasso/release-kit/compare/v0.10.3...v0.11.0) - 2026-11-22

### Added

- *(self-depend)* [**breaking**] remove the consumer-pin verb

### Other

- *(devshell)* run exobrain outdated on shell load

## [0.10.3](https://github.com/gubasso/release-kit/compare/v0.10.2...v0.10.3) - 2026-11-19

### Added

- *(landing/hooks)* group the guards CI cannot run
- *(integrate)* run the commit-msg hook on the squash

### Other

- *(cargo)* build through kache with a lean dev profile
- *(hooks)* adopt the exobrain-tech v1.2.0 hook sets

## [0.10.2](https://github.com/gubasso/release-kit/compare/v0.10.1...v0.10.2) - 2026-11-17

### Fixed

- *(deps)* replace the unmaintained humantime with jiff (RUSTSEC-2026-0542)

### Other

- *(landing)* hold the routing block to 20 lines in every shape
- *(release)* run rk 0.10.1 and sdd 0.18.1 and land their skills

## [0.10.1](https://github.com/gubasso/release-kit/compare/v0.10.0...v0.10.1) - 2026-11-15

### Added

- *(self-depend)* warn when the rk pin is behind and route a pin move through the new rk-setup skill

### Fixed

- *(integrate)* judge the version gate against the record of the branch
- *(skills/rk-setup)* name the doctor probes that exist and exclude only the landed skill folders

### Other

- *(guidance)* tell adopters of 0.10.1 that rk integrate judges the record of the branch

## [0.10.0](https://github.com/gubasso/release-kit/compare/v0.9.15...v0.10.0) - 2026-11-14

### Added

- *(landing)* [**breaking**] land the agent skills at each project's pin and gate every command

### Fixed

- *(assess)* detect semantic-release's TypeScript configuration files
- *(self-depend)* read the locked rk through the root input of flake.lock

### Other

- *(assess)* read the GoReleaser configuration names from the migration inventory
- *(setup)* state that a GITHUB_TOKEN pull request waits for approval
- *(method)* write the hook and integration pages in the adopted style

## [0.9.15](https://github.com/gubasso/release-kit/compare/v0.9.14...v0.9.15) - 2026-11-13

### Added

- *(release)* release only on the operator's order
- *(release/engine)* open a release request only for a releasing change to the packed files
- *(integrate)* run the clone's pre-merge-commit hook as the gate
- *(landing)* install rk where a recorded environment carries none

## [0.9.14](https://github.com/gubasso/release-kit/compare/v0.9.13...v0.9.14) - 2026-11-12

### Added

- *(landing)* retire an unedited destination the release stops landing
- *(lines)* cut a release candidate on the bash and python pairs
- *(release/python)* release a uv project through rk on GitHub and GitLab
- *(release/bash)* run the bash release through rk release request, build, and publish

### Fixed

- *(setup)* keep checking a python target on a host without uv

### Other

- *(hooks)* keep prek from running the test fixture configurations

## [0.9.13](https://github.com/gubasso/release-kit/compare/v0.9.12...v0.9.13) - 2026-11-12

### Added

- *(lines)* mint and promote release candidates on the rust pairs
- *(release/bash)* land and run the bash release on GitLab Free

## [0.9.12](https://github.com/gubasso/release-kit/compare/v0.9.11...v0.9.12) - 2026-11-12

### Added

- *(integrate)* run the pre-integrate suite with prek when it is on PATH
- *(bindings/rust)* take dist from a recorded dev environment

## [0.9.11](https://github.com/gubasso/release-kit/compare/v0.9.10...v0.9.11) - 2026-11-11

### Other

- *(dist)* take dist from the devshell and run each check at one git stage

## [0.9.10](https://github.com/gubasso/release-kit/compare/v0.9.9...v0.9.10) - 2026-11-11

### Added

- *(landing)* let SECURITY.md state what a project does not own

## [0.9.9](https://github.com/gubasso/release-kit/compare/v0.9.8...v0.9.9) - 2026-11-11

### Added

- *(release)* report release tags the clone holds stale against the forge

## [0.9.8](https://github.com/gubasso/release-kit/compare/v0.9.7...v0.9.8) - 2026-11-11

### Added

- *(landing)* report the release failures a landing left silent

## [0.9.7](https://github.com/gubasso/release-kit/compare/v0.9.6...v0.9.7) - 2026-11-10

### Fixed

- *(setup)* pass the gitlab.com version floor and excluded prerequisites

## [0.9.6](https://github.com/gubasso/release-kit/compare/v0.9.5...v0.9.6) - 2026-11-06

### Other

- *(guidance)* add the CI skip of the trunk guards as an upgrade step

## [0.9.5](https://github.com/gubasso/release-kit/compare/v0.9.4...v0.9.5) - 2026-11-06

### Fixed

- *(target-config)* keep the form a formatter gave the configuration

## [0.9.4](https://github.com/gubasso/release-kit/compare/v0.9.3...v0.9.4) - 2026-11-05

### Added

- *(landing)* run the rust release jobs through a recorded dev environment

## [0.9.3](https://github.com/gubasso/release-kit/compare/v0.9.2...v0.9.3) - 2026-11-03

### Other

- *(registry)* raise the conventional-pre-commit pin to v4.5.0

## [0.9.2](https://github.com/gubasso/release-kit/compare/v0.9.1...v0.9.2) - 2026-11-02

### Fixed

- *(snippets)* let release-plz write its native changelog

## [0.9.1](https://github.com/gubasso/release-kit/compare/v0.9.0...v0.9.1) - 2026-10-28

### Added

- *(landing)* land the Git workflow alone, with a rebase merge form

## [0.9.0](https://github.com/gubasso/release-kit/compare/v0.8.7...v0.9.0) - 2026-10-11

### Added

- *(skills)* [**breaking**] rebuild the skills around a task gate and migrations

## [0.8.7](https://github.com/gubasso/release-kit/compare/v0.8.6...v0.8.7) - 2026-09-27

### Added

- *(setup/proof)* record a portable setup proof and read it offline

## [0.8.6](https://github.com/gubasso/release-kit/compare/v0.8.5...v0.8.6) - 2026-09-27

### Fixed

- *(setup/package-check)* ask no reporting policy of a target that opted out

## [0.8.5](https://github.com/gubasso/release-kit/compare/v0.8.4...v0.8.5) - 2026-09-27

### Fixed

- *(setup/package-check)* fault a crate that ships release-kit's own files

## [0.8.4](https://github.com/gubasso/release-kit/compare/v0.8.3...v0.8.4) - 2026-09-17

### Fixed

- *(integration)* read every page of release requests with a filter the forge CLI accepts
- *(setup/protection)* keep the trunk's unbypassable rules out of the bypassed ruleset
- *(integration)* preserve release request freshness

## [0.8.3](https://github.com/gubasso/release-kit/compare/v0.8.2...v0.8.3) - 2026-09-16

### Added

- *(integration)* hold the release request where the trunk cannot hold it

## [0.8.2](https://github.com/gubasso/release-kit/compare/v0.8.1...v0.8.2) - 2026-09-15

### Fixed

- *(landing)* correct the landed text and pins that outlived the answers they describe

## [0.8.1](https://github.com/gubasso/release-kit/compare/v0.8.0...v0.8.1) - 2026-09-15

### Fixed

- *(landing/code-scanning)* read a conjunction of code and content terms as an open-source codebase

## [0.8.0](https://github.com/gubasso/release-kit/compare/v0.7.1...v0.8.0) - 2026-09-15

### Added

- *(integrate)* [**breaking**] make the authority that carries an implementation onto the trunk a recorded answer ([#232](https://github.com/gubasso/release-kit/pull/232))

## [0.7.1](https://github.com/gubasso/release-kit/compare/v0.7.0...v0.7.1) - 2026-09-15

### Fixed

- *(distribution/guidance)* make the authoring gate prove the release about to ship carries its guidance ([#231](https://github.com/gubasso/release-kit/pull/231))

## [0.7.0](https://github.com/gubasso/release-kit/compare/v0.6.2...v0.7.0) - 2026-09-15

### Added

- *(target-config)* [**breaking**] type the target configuration by domain and derive every landing from it ([#229](https://github.com/gubasso/release-kit/pull/229))

## [0.6.2](https://github.com/gubasso/release-kit/compare/v0.6.1...v0.6.2) - 2026-09-15

### Added

- *(landing)* land the scorecard and code scanning capabilities as recorded opt-ins ([#226](https://github.com/gubasso/release-kit/pull/226))

### Other

- *(guidance)* name the file for the version the release mints ([#228](https://github.com/gubasso/release-kit/pull/228))

## [0.6.1](https://github.com/gubasso/release-kit/compare/v0.6.0...v0.6.1) - 2026-09-15

### Added

- *(rk-setup)* ask how a target with no manager obtains rk before the landing closes ([#225](https://github.com/gubasso/release-kit/pull/225))
- *(rk-setup)* offer the freshness wire where a target's pin has nothing moving it ([#223](https://github.com/gubasso/release-kit/pull/223))

## [0.6.0](https://github.com/gubasso/release-kit/compare/v0.5.0...v0.6.0) - 2026-09-14

### Other

- *(distribution)* [**breaking**] remove cross-release bundles and stored reconciliation

## [0.5.0](https://github.com/gubasso/release-kit/compare/v0.4.0...v0.5.0) - 2026-09-14

### Added

- *(landing)* [**breaking**] land every front directly from the installed binary's projection
- *(stage)* stage the candidate an agent studies and clean it on request
- *(distribution)* [**breaking**] support x86_64 linux as the only release and landed target

### Other

- *(skills/setup)* make the setup skill own the migration from the installed binary's stage
- *(landing)* project the candidate tree from the embedded sources through one pure boundary

## [0.4.0](https://github.com/gubasso/release-kit/compare/v0.3.32...v0.4.0) - 2026-09-14

### Added

- *(landing/glossary)* [**breaking**] land the glossary and move the payload schema to 2 ([#195](https://github.com/gubasso/release-kit/pull/195))

### Fixed

- *(reconcile/lock)* refuse a lock path that names a link or another file type ([#198](https://github.com/gubasso/release-kit/pull/198))

### Other

- *(skills/glossary)* let the gate read a term as the actions it names ([#197](https://github.com/gubasso/release-kit/pull/197))

## [0.3.32](https://github.com/gubasso/release-kit/compare/v0.3.31...v0.3.32) - 2026-09-13

### Fixed

- *(reconcile)* let the kernel hold the target, so a killed apply frees it ([#193](https://github.com/gubasso/release-kit/pull/193))

## [0.3.31](https://github.com/gubasso/release-kit/compare/v0.3.30...v0.3.31) - 2026-09-13

### Fixed

- *(reconcile)* let a front take its target before it observes it ([#190](https://github.com/gubasso/release-kit/pull/190))

## [0.3.30](https://github.com/gubasso/release-kit/compare/v0.3.29...v0.3.30) - 2026-09-12

### Fixed

- *(reconcile)* bind the target, verify every byte, and hold the target alone ([#188](https://github.com/gubasso/release-kit/pull/188))

## [0.3.29](https://github.com/gubasso/release-kit/compare/v0.3.28...v0.3.29) - 2026-09-12

### Fixed

- *(reconcile/apply)* revalidate against the frozen release and never the selector ([#185](https://github.com/gubasso/release-kit/pull/185))

## [0.3.28](https://github.com/gubasso/release-kit/compare/v0.3.27...v0.3.28) - 2026-09-12

### Added

- *(skills/setup)* route every arrival through one skill over the plan ([#183](https://github.com/gubasso/release-kit/pull/183))

## [0.3.27](https://github.com/gubasso/release-kit/compare/v0.3.26...v0.3.27) - 2026-09-12

### Other

- *(method/reconcile)* own the plan, decide, apply lifecycle in one chapter and runbook ([#181](https://github.com/gubasso/release-kit/pull/181))

## [0.3.26](https://github.com/gubasso/release-kit/compare/v0.3.25...v0.3.26) - 2026-09-12

### Added

- *(reconcile/compatibility)* ship compatibility and guidance in the bundle ([#179](https://github.com/gubasso/release-kit/pull/179))

## [0.3.25](https://github.com/gubasso/release-kit/compare/v0.3.24...v0.3.25) - 2026-09-12

### Added

- *(reconcile/apply)* apply only a stored plan ([#177](https://github.com/gubasso/release-kit/pull/177))

## [0.3.24](https://github.com/gubasso/release-kit/compare/v0.3.23...v0.3.24) - 2026-09-12

### Added

- *(reconcile/plan)* plan every landing write as one typed document ([#175](https://github.com/gubasso/release-kit/pull/175))

## [0.3.23](https://github.com/gubasso/release-kit/compare/v0.3.22...v0.3.23) - 2026-09-12

### Other

- *(payload/source)* read every release through one seam ([#173](https://github.com/gubasso/release-kit/pull/173))

## [0.3.22](https://github.com/gubasso/release-kit/compare/v0.3.21...v0.3.22) - 2026-09-12

### Added

- *(self-depend/venues)* cross the venue and the manager in one matrix ([#171](https://github.com/gubasso/release-kit/pull/171))

## [0.3.21](https://github.com/gubasso/release-kit/compare/v0.3.20...v0.3.21) - 2026-09-12

### Added

- *(self-depend/managers)* read the rk pin through a manager axis ([#169](https://github.com/gubasso/release-kit/pull/169))

## [0.3.20](https://github.com/gubasso/release-kit/compare/v0.3.19...v0.3.20) - 2026-09-12

### Other

- *(forges/github)* state what a Scorecard run scores under this convention ([#167](https://github.com/gubasso/release-kit/pull/167))

## [0.3.19](https://github.com/gubasso/release-kit/compare/v0.3.18...v0.3.19) - 2026-09-12

### Other

- *(self-depend)* rename rk devshell to rk self-depend ([#165](https://github.com/gubasso/release-kit/pull/165))

## [0.3.18](https://github.com/gubasso/release-kit/compare/v0.3.17...v0.3.18) - 2026-09-11

### Added

- *(setup/package-check)* prove the reporting policy reaches the published artifact ([#163](https://github.com/gubasso/release-kit/pull/163))
- *(landing/security)* let a target state its own reporting contact and response ([#161](https://github.com/gubasso/release-kit/pull/161))

## [0.3.17](https://github.com/gubasso/release-kit/compare/v0.3.16...v0.3.17) - 2026-09-11

### Other

- *(lints)* state the test exemption once and give every suppression its reason ([#159](https://github.com/gubasso/release-kit/pull/159))

## [0.3.16](https://github.com/gubasso/release-kit/compare/v0.3.15...v0.3.16) - 2026-09-11

### Added

- *(setup/check)* let a target declare the setup steps it runs ([#157](https://github.com/gubasso/release-kit/pull/157))

## [0.3.15](https://github.com/gubasso/release-kit/compare/v0.3.14...v0.3.15) - 2026-09-11

### Added

- *(setup/protection)* give every protection value a floored config key ([#155](https://github.com/gubasso/release-kit/pull/155))

## [0.3.14](https://github.com/gubasso/release-kit/compare/v0.3.13...v0.3.14) - 2026-09-11

### Added

- *(setup/protection)* make the three ruleset names and the title check the project's own ([#153](https://github.com/gubasso/release-kit/pull/153))
- *(setup/facts)* commit the four setup facts a target kept retyping ([#151](https://github.com/gubasso/release-kit/pull/151))

## [0.3.13](https://github.com/gubasso/release-kit/compare/v0.3.12...v0.3.13) - 2026-09-11

### Added

- *(landing/trunk)* make the trunk and the line prefix landing parameters ([#150](https://github.com/gubasso/release-kit/pull/150))
- *(landing/config)* the landing verbs write and read the config
- *(config)* read the target config, refuse a bad one

### Other

- *(landing/params)* collapse the projection parameter tail

## [0.3.12](https://github.com/gubasso/release-kit/compare/v0.3.11...v0.3.12) - 2026-09-10

### Added

- *(setup)* give a landed target a private vulnerability reporting channel ([#144](https://github.com/gubasso/release-kit/pull/144))

## [0.3.11](https://github.com/gubasso/release-kit/compare/v0.3.10...v0.3.11) - 2026-09-09

### Other

- *(method)* give the repair figure its measured clock ([#141](https://github.com/gubasso/release-kit/pull/141))

## [0.3.10](https://github.com/gubasso/release-kit/compare/v0.3.9...v0.3.10) - 2026-09-09

### Other

- *(method)* correct the freshness cost and the refusal an operator reads ([#138](https://github.com/gubasso/release-kit/pull/138))

## [0.3.9](https://github.com/gubasso/release-kit/compare/v0.3.8...v0.3.9) - 2026-09-09

### Added

- *(setup)* require a request to carry the trunk's tip before it merges ([#134](https://github.com/gubasso/release-kit/pull/134))

## [0.3.8](https://github.com/gubasso/release-kit/compare/v0.3.7...v0.3.8) - 2026-09-09

### Fixed

- *(snippets)* pin a one-line changelog header in the rust seeds ([#129](https://github.com/gubasso/release-kit/pull/129))
- *(setup)* let the exit status decide the single-trunk check ([#128](https://github.com/gubasso/release-kit/pull/128))

### Other

- *(runbooks)* state the sanctioned trunk push at migration step 3b ([#127](https://github.com/gubasso/release-kit/pull/127))

## [0.3.7](https://github.com/gubasso/release-kit/compare/v0.3.6...v0.3.7) - 2026-09-09

### Fixed

- *(snippets)* pin the rust release-plz tag name to the protected shape ([#124](https://github.com/gubasso/release-kit/pull/124))

## [0.3.6](https://github.com/gubasso/release-kit/compare/v0.3.5...v0.3.6) - 2026-09-09

### Fixed

- *(landing)* fault a rust target whose Cargo.toml defines no [profile.dist] ([#122](https://github.com/gubasso/release-kit/pull/122))

## [0.3.5](https://github.com/gubasso/release-kit/compare/v0.3.4...v0.3.5) - 2026-09-09

### Fixed

- *(landing)* prompt an upgrade from what it would change ([#111](https://github.com/gubasso/release-kit/pull/111))

## [0.3.4](https://github.com/gubasso/release-kit/compare/v0.3.3...v0.3.4) - 2026-09-08

### Other

- *(bindings/rust)* name the trade the generated release.yml forces ([#109](https://github.com/gubasso/release-kit/pull/109))
- *(landing)* take the record to the version that shipped ([#108](https://github.com/gubasso/release-kit/pull/108))

## [0.3.3](https://github.com/gubasso/release-kit/compare/v0.3.2...v0.3.3) - 2026-09-08

### Fixed

- *(snippets)* mint each app token with the permissions its job needs ([#102](https://github.com/gubasso/release-kit/pull/102))

### Other

- *(ci)* audit the workflows this project ships and the ones it runs ([#106](https://github.com/gubasso/release-kit/pull/106))

## [0.3.2](https://github.com/gubasso/release-kit/compare/v0.3.1...v0.3.2) - 2026-09-08

### Added

- *(issue)* start work from a forge issue with the forge naming the branch ([#100](https://github.com/gubasso/release-kit/pull/100))

## [0.3.1](https://github.com/gubasso/release-kit/compare/v0.3.0...v0.3.1) - 2026-09-08

### Added

- *(landing)* give a gitlab target a child pipeline of its own ([#97](https://github.com/gubasso/release-kit/pull/97))

## [0.3.0](https://github.com/gubasso/release-kit/compare/v0.2.23...v0.3.0) - 2026-09-08

### Added

- *(landing)* [**breaking**] hold the commit scope by shape and not by vocabulary ([#95](https://github.com/gubasso/release-kit/pull/95))

## [0.2.23](https://github.com/gubasso/release-kit/compare/v0.2.22...v0.2.23) - 2026-09-07

### Fixed

- *(landing)* render the routing block in plain sentences ([#92](https://github.com/gubasso/release-kit/pull/92))

## [0.2.22](https://github.com/gubasso/release-kit/compare/v0.2.21...v0.2.22) - 2026-09-07

### Added

- *(landing)* run every merge proof inside the gated workflow ([#90](https://github.com/gubasso/release-kit/pull/90))

## [0.2.21](https://github.com/gubasso/release-kit/compare/v0.2.20...v0.2.21) - 2026-09-06

### Fixed

- *(setup)* report the request jobs a one-name required check leaves ungated ([#87](https://github.com/gubasso/release-kit/pull/87))

## [0.2.20](https://github.com/gubasso/release-kit/compare/v0.2.19...v0.2.20) - 2026-09-06

### Added

- *(cli)* add rk depend and the rk-depend skill ([#86](https://github.com/gubasso/release-kit/pull/86))
- *(landing)* judge the generated artifact workflow against its configuration ([#83](https://github.com/gubasso/release-kit/pull/83))

### Other

- *(method)* name the project CI as the second half of the line wiring ([#84](https://github.com/gubasso/release-kit/pull/84))

## [0.2.19](https://github.com/gubasso/release-kit/compare/v0.2.18...v0.2.19) - 2026-09-05

### Added

- *(cli)* add rk assess and the migration chapter ([#69](https://github.com/gubasso/release-kit/pull/69))

## [0.2.18](https://github.com/gubasso/release-kit/compare/v0.2.17...v0.2.18) - 2026-09-04

### Other

- *(method)* rename the container layout to a workspace ([#67](https://github.com/gubasso/release-kit/pull/67))

## [0.2.17](https://github.com/gubasso/release-kit/compare/v0.2.16...v0.2.17) - 2026-09-04

### Added

- *(cli)* add rk devshell, the consumer pin kept fresh from .envrc ([#65](https://github.com/gubasso/release-kit/pull/65))

## [0.2.16](https://github.com/gubasso/release-kit/compare/v0.2.15...v0.2.16) - 2026-09-04

### Added

- *(snippets)* render the nix workflow and pin its actions ([#57](https://github.com/gubasso/release-kit/pull/57))

### Fixed

- *(landing)* honor dep-edge suppression of the implicit feature ([#64](https://github.com/gubasso/release-kit/pull/64))
- *(landing)* enable a strong edge's implicit feature only when optional ([#63](https://github.com/gubasso/release-kit/pull/63))
- *(landing)* honor strong dependency edges in the default features ([#62](https://github.com/gubasso/release-kit/pull/62))
- *(landing)* judge required features against the default set ([#61](https://github.com/gubasso/release-kit/pull/61))
- *(landing)* refine the shape gate and the record-drift count ([#60](https://github.com/gubasso/release-kit/pull/60))
- *(landing)* close the review findings on the nix capability ([#59](https://github.com/gubasso/release-kit/pull/59))

## [0.2.15](https://github.com/gubasso/release-kit/compare/v0.2.14...v0.2.15) - 2026-09-04

### Added

- *(landing)* land the nix capability as a recorded opt-in ([#55](https://github.com/gubasso/release-kit/pull/55))

## [0.2.14](https://github.com/gubasso/release-kit/compare/v0.2.13...v0.2.14) - 2026-09-04

### Other

- *(distribution)* bind user-scope skills and per-project placement ([#53](https://github.com/gubasso/release-kit/pull/53))

## [0.2.13](https://github.com/gubasso/release-kit/compare/v0.2.12...v0.2.13) - 2026-09-04

### Added

- *(distribution)* declare git in the packaged runtime closure ([#52](https://github.com/gubasso/release-kit/pull/52))
- *(distribution)* package the binary through the nix flake ([#50](https://github.com/gubasso/release-kit/pull/50))

## [0.2.12](https://github.com/gubasso/release-kit/compare/v0.2.11...v0.2.12) - 2026-09-03

### Other

- *(instance)* record the trunk style and take the landing to 0.2.11 ([#48](https://github.com/gubasso/release-kit/pull/48))

## [0.2.11](https://github.com/gubasso/release-kit/compare/v0.2.10...v0.2.11) - 2026-09-03

### Fixed

- *(landing)* keep the arm off the lines and complete the replayed commands ([#45](https://github.com/gubasso/release-kit/pull/45))

## [0.2.10](https://github.com/gubasso/release-kit/compare/v0.2.9...v0.2.10) - 2026-09-03

### Added

- *(landing)* record the release style, arm the trunk request, and support release lines ([#43](https://github.com/gubasso/release-kit/pull/43))

## [0.2.9](https://github.com/gubasso/release-kit/compare/v0.2.8...v0.2.9) - 2026-09-02

### Added

- *(distribution)* probe the installed skills and gate on the host ([#41](https://github.com/gubasso/release-kit/pull/41))

## [0.2.8](https://github.com/gubasso/release-kit/compare/v0.2.7...v0.2.8) - 2026-09-02

### Added

- *(cli)* separate a worktree's project and branch with @ ([#37](https://github.com/gubasso/release-kit/pull/37))

### Other

- *(method)* state the worktree layouts the sibling rule admits ([#39](https://github.com/gubasso/release-kit/pull/39))

## [0.2.7](https://github.com/gubasso/release-kit/compare/v0.2.6...v0.2.7) - 2026-09-02

### Added

- *(setup)* assert the squash body source and gate the request body ([#36](https://github.com/gubasso/release-kit/pull/36))
- *(cli)* guard the commit and request content with rk message ([#35](https://github.com/gubasso/release-kit/pull/35))

### Other

- *(distribution)* author the host-written block texts under a blocks root ([#33](https://github.com/gubasso/release-kit/pull/33))

## [0.2.6](https://github.com/gubasso/release-kit/compare/v0.2.5...v0.2.6) - 2026-09-02

### Other

- *(instance)* Land this repository in worktree mode ([#31](https://github.com/gubasso/release-kit/pull/31))

## [0.2.5](https://github.com/gubasso/release-kit/compare/v0.2.4...v0.2.5) - 2026-09-02

### Fixed

- *(landing)* Render the worktree guard as valid YAML and act on the named target from hooks ([#29](https://github.com/gubasso/release-kit/pull/29))

## [0.2.4](https://github.com/gubasso/release-kit/compare/v0.2.3...v0.2.4) - 2026-09-02

### Added

- *(cli)* Land the worktree workflow ([#27](https://github.com/gubasso/release-kit/pull/27))

## [0.2.3](https://github.com/gubasso/release-kit/compare/v0.2.2...v0.2.3) - 2026-09-02

### Added

- *(snippets)* pin every action by commit SHA ([#26](https://github.com/gubasso/release-kit/pull/26))
- *(landing)* a seeded file still carries the invariants ([#25](https://github.com/gubasso/release-kit/pull/25))
- *(method)* a release is not done until its provenance verifies ([#24](https://github.com/gubasso/release-kit/pull/24))
- *(snippets)* sign the GitLab runner's provenance statement ([#23](https://github.com/gubasso/release-kit/pull/23))
- *(cli)* Prune gone branches and remind after a pull ([#21](https://github.com/gubasso/release-kit/pull/21))
- *(runbooks)* Move the release procedure's how into the shipped runbooks ([#19](https://github.com/gubasso/release-kit/pull/19))

### Fixed

- *(snippets)* attest every artifact a consumer downloads ([#22](https://github.com/gubasso/release-kit/pull/22))

## [0.2.2](https://github.com/gubasso/release-kit/compare/v0.2.1...v0.2.2) - 2026-09-02

### Fixed

- *(landing)* Bound the agent's initiative in the routing block ([#17](https://github.com/gubasso/release-kit/pull/17))

## [0.2.1](https://github.com/gubasso/release-kit/compare/v0.2.0...v0.2.1) - 2026-09-01

### Fixed

- *(landing)* Keep the commit-time branch guard out of CI sweeps ([#13](https://github.com/gubasso/release-kit/pull/13))

## [0.2.0](https://github.com/gubasso/release-kit/compare/v0.1.0...v0.2.0) - 2026-09-01

### Added

- *(landing)* [**breaking**] land the commit contract and its local mirrors
- *(setup)* Delete every branch its merge retires ([#5](https://github.com/gubasso/release-kit/pull/5))

### Fixed

- *(landing)* close the review findings on the commit contract
