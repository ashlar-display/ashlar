# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.7.0] - 2026-12-26

### Breaking changes

- **Requires piaf 0.12, concordance 0.6, cartouche 0.5, culvert 0.6, culvert-async 0.6,
  plumbob 0.7, plumbob-async 0.6, spiritlevel 0.4, spiritlevel-async 0.3 and
  hdmi-hal-i2c-dev 0.8** (the requirements were `0.11`, `0.5`, `0.4`, `0.5`, `0.5`, `0.6`,
  `0.5`, `0.3`, `0.2` and `0.7`), each a breaking release. The other crates are unchanged.
  Each crate's changelog says what changed.

### Changed

- **The README and crate documentation show `ashlar` 0.7** in their examples.

### Internal

- Mutation testing (cargo-mutants) runs the shared workflow in `ashlar-display/.github`: on
  pull requests for the changed lines, weekly in full.
- A test takes an EDID through piaf, concordance, culvert and plumbob against maquette's
  simulated sink, so that a change to one of the four that the others do not follow fails
  here.
- CI fails if the build holds two versions of a stack crate.

## [0.6.0] - 2026-12-21

### Breaking changes

- **Requires the latest release of every crate**: display-types 0.8.1, piaf 0.11,
  concordance 0.5, cartouche 0.4, culvert 0.5, culvert-async 0.5, plumbob 0.6, plumbob-async
  0.5, spiritlevel 0.3, spiritlevel-async 0.2, hdmi-hal 0.8, hdmi-hal-async 0.5 and
  hdmi-hal-i2c-dev 0.7, each a breaking release. They share one display-types again, so the
  types one crate passes to another (the FRL rate concordance chooses and plumbob trains to,
  for one) are the same type. Each crate's changelog says what changed.

### Changed

- **The README and crate documentation show `ashlar` 0.6** and piaf 0.11 in their examples.

### Internal

- Release Tag and Publish use the shared workflows from `ashlar-display/.github`. Release
  Tag waits for CI; publish runs `ci.yml` itself on the release tag and refuses
  a git dependency. Releases verify with `gh attestation verify` as before.
- **Release Prep calls the shared workflow in `ashlar-display/.github`** (pinned to v1.0.0),
  which the crates keep in one place. Besides `cargo semver-checks`, it finds breaking changes
  that the check cannot see: a public dependency whose requirement no longer accepts a release
  the last one accepted, and a `### Breaking changes` heading under `[Unreleased]`; either one
  makes the release at least minor. A requested minor bump is no longer refused for a breaking
  change, and the checkout keeps no git credentials while the crate builds.

## [0.5.0] - 2026-11-30

### Breaking changes

- **Requires display-types 0.6, piaf 0.8, concordance 0.4 and hdmi-hal-i2c-dev 0.6**, each
  a breaking release: display-types' `VideoMode` describes interlaced modes by their frame
  height and field rate (its `scan` replaces `interlaced`), and piaf and concordance follow
  it; hdmi-hal-i2c-dev accepts piaf 0.8. Each crate's changelog says what changed.

### Changed

- **Requires the releases of the other crates that accept display-types 0.6**: cartouche
  0.3.2, culvert 0.4.2, plumbob 0.5.1, plumbob-async 0.4.1, spiritlevel 0.2.1, hdmi-hal
  0.7.1 and hdmi-hal-async 0.4.1, so every enabled crate shares one display-types.
- **The README and crate documentation show `ashlar` 0.5** and piaf 0.8 in their examples.

## [0.4.1] - 2026-11-25

### Added

- **`spiritlevel-async` feature** — re-exports
  [spiritlevel-async](https://github.com/ashlar-display/spiritlevel-async) 0.1, the async
  companion to spiritlevel: it runs spiritlevel's TMDS procedures over hdmi-hal-async's
  traits. With `display-types` enabled too, its sink facts convert from `HdmiForumSinkCap`;
  with `culvert-async` enabled too, culvert-async's `Scdc` implements its `TmdsScdc`. Part
  of `full`, and of the `no_std` build in CI.

### Changed

- **Every feature names its crate with `dep:`**: `piaf`, `concordance`, `cartouche`,
  `culvert-async`, `hdmi-hal`, `hdmi-hal-async` and `hdmi-hal-i2c-dev` were features only
  implicitly, because their optional dependencies were; they are now declared, with the same
  names, so every feature in `Cargo.toml` is one the crate means to offer.
- **The crates.io description says "TMDS link bring-up"**, as spiritlevel has done since
  0.2, where it said "TMDS link parameters".

## [0.4.0] - 2026-11-22

### Breaking changes

- **Requires the crates' releases on hdmi-hal 0.7**: hdmi-hal 0.7, hdmi-hal-async 0.4,
  hdmi-hal-i2c-dev 0.5, plumbob 0.5, plumbob-async 0.4, culvert 0.4 and culvert-async 0.4,
  each a breaking release (hdmi-hal's PHY trait split by link mode, `HdmiPhy` renamed
  `FrlPhy`, and its DDC bus trait); and piaf 0.7. Each crate's changelog says what changed.

### Added

- **`spiritlevel` feature** — re-exports [spiritlevel](https://github.com/ashlar-display/spiritlevel)
  0.2, the TMDS link bring-up: it chooses the link (the bit clock ratio, scrambling and the
  sink's `TMDS_Config`) and brings it up, tears it down and checks it after a reconnect,
  over hdmi-hal's PHY traits and the sink's SCDC. With `display-types` enabled too, its
  `SinkTmdsFacts` converts from `HdmiForumSinkCap`; with `culvert` enabled too, culvert's
  `Scdc` implements its `TmdsScdc`. Part of `full`, and of the `no_std` build in CI.
- **docs.rs marks each re-exported crate with the feature that enables it** (the `doc_cfg`
  badge, enabled only in docs.rs builds).

### Changed

- **crates.io lists `ashlar` under `no-std::no-alloc`** as well: with default features off
  it builds without an allocator, as its re-exported crates do.

### Internal

- **The published `.crate` holds only what the crate needs**: `include` in `Cargo.toml`
  limits it to the sources, `doc/`, the README, changelog and license; it also shipped the
  CI workflows, Dependabot configuration and `.gitignore`.
- **`#![deny(missing_docs)]` in `lib.rs`**: an undocumented public item fails a local
  build, not only CI's rustdoc step.
- **The documentation is built as docs.rs builds it, weekly**: `docs.yml` runs
  `cargo doc --all-features` with nightly and `--cfg docsrs` (and `-D warnings`), so a
  nightly change to the `doc_cfg` feature badges shows up before it breaks a docs.rs build.
- **The README follows the stack's crate layout**: Usage, a table of the features and the
  crates they enable, `no_std` builds, Out of scope, Documentation, Verifying releases
  (with this crate's release history) and License. Its Rust examples, if it gains any, run
  as doctests (`ReadmeDoctests` in `lib.rs`).
- **CI runs with a read-only token**: `ci.yml` sets `permissions: contents: read`; its jobs
  ran with the repository's default token permissions.
- **CI's test job does not keep the checkout's git credentials** (`persist-credentials:
  false`); it never pushes.
- **CI fails on a `[patch]` section in `Cargo.toml`**, on `main` and in the publish
  workflow's `verify` job: `cargo package` drops it, so a release built with one would not
  build from crates.io.
- **Clippy lints all targets, with every feature and with none**, in CI and in the
  publish workflow's `verify` job; it linted only the library, with every feature.
- **rustdoc runs with `-D warnings`**, as docs.rs builds, in CI and in the publish
  workflow's `verify` job: `-D missing_docs` alone let broken intra-doc links through.
- **The MSRV is checked**: an `MSRV` job in CI and in the publish workflow (which waits for
  it) runs the tests with every feature and the `no_std` build of every crate that has one
  on the `rust-version` from `Cargo.toml` (1.85) with `cargo msrv verify`; the crate
  declared it, and nothing checked it.
- **`CONTRIBUTING.md` and `doc/setup.md`**: how to contribute (and where a change to a
  re-exported crate belongs), the checks CI runs, building each feature on its own, the
  `no_std` build, the MSRV check, and how a crate's release reaches `ashlar`.
- **The README and `doc/setup.md` say what is required and tested**: a release requires a
  semver-compatible version range of each crate, not one version, and `cargo test` compiles
  every feature (there are no tests of its own yet).

## [0.3.0] - 2026-11-03

### Breaking changes

- **display-types 0.5 across the stack.** The re-exported crates move to releases that
  agree on one display-types, so values pass from one layer to the next (piaf →
  concordance → cartouche → culvert → plumbob); with display-types 0.4.3 for some layers
  and 0.5 for others, rustc saw two `HdmiForumFrl` types. Across a breaking version:
  display-types 0.5 (DTD sources name their block, `VideoMode::h_blank`, the preferred
  timing), piaf 0.6 (new warnings and decode options; see its 0.5.0 and 0.6.0 entries) and
  concordance 0.3 (the FRL capacity check in the default rules). hdmi-hal-i2c-dev goes to
  0.4.0 with no API change. The rest are patch releases that accept display-types 0.5:
  cartouche 0.3.1, culvert 0.3.1, culvert-async 0.3.1, plumbob 0.4.1, plumbob-async 0.3.1,
  hdmi-hal 0.6.1 and hdmi-hal-async 0.3.1. Each crate's changelog has the details and the
  migration. Code that names these crates both directly and through `ashlar` moves them
  together.

### Fixed

- **The `piaf` feature builds without `std`.** piaf 0.4.2 took display-types and
  thiserror with their default features, so `ashlar` with `piaf` and no default features
  failed on a `no_std` target; piaf 0.5 fixed that.

- **`culvert` and `plumbob` together now connect.** Enabling both features turns on
  culvert's `plumbob` feature, so culvert's `Scdc` implements plumbob's `ScdcClient` and
  can be handed to `FrlTrainer`; before, it could not without naming culvert directly.
  `culvert-async` and `plumbob-async` likewise.

### Internal

- **CI builds `piaf` for `thumbv7em-none-eabi`** with the other `no_std` features, in
  `ci.yml` and in the verify job of `publish.yml`; it was left out while piaf needed `std`.

## [0.2.0] - 2026-10-25

### Breaking changes

- **The re-exported crates move to their October 2026 releases**, most across a breaking
  version: hdmi-hal 0.6, hdmi-hal-async 0.3, hdmi-hal-i2c-dev 0.3, plumbob 0.4,
  plumbob-async 0.3, culvert 0.3 and culvert-async 0.3, with display-types 0.4.3
  (additive). They carry the SCDC block reads and the CED checksum: `read_block` is a
  required method, `read_ced` takes the lane count and returns a checked reading, and
  plumbob's `ScdcClient` no longer reads CED; each crate's changelog has the details and
  the migration. piaf 0.4.2, concordance 0.2.0 and cartouche 0.3.0 are unchanged. Code
  that names these crates both directly and through `ashlar` moves them together.

### Added

- CI, security audit, Dependabot and the release workflows (release prep, release tag,
  publish with SLSA provenance and crates.io trusted publishing), matching the other
  crates in the stack.

### Changed

- **Points to the Ashlar website.** `homepage`, the README and the crate documentation link
  to [ashlar-display.org](https://ashlar-display.org) instead of the GitHub organisation.
  Keywords are aligned with the rest of the stack: `ashlar` is added, `frl` is dropped.
- The README's and the crate documentation's dependency example asks for `ashlar` 0.2.

## [0.1.0] - 2026-10-19

### Added

- Initial release: the `ashlar` facade crate. One optional feature per stack crate
  (`display-types`, `piaf`, `concordance`, `cartouche`, `culvert`, `culvert-async`,
  `plumbob`, `plumbob-async`, `hdmi-hal`, `hdmi-hal-async`, `hdmi-hal-i2c-dev`), each
  re-exported under its own name; `full` enables all of them. `std` (default) and `alloc`
  are forwarded to the enabled crates that have them.
