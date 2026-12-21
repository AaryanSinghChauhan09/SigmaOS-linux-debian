# Changelog

## Unreleased

### Added

- replace stub main with DebControl/DpkgQuery CLI and AAA tests (2026-12-19, `a1eae5f`)
- emit .deb archives via sigmaos-dpkg builder (2026-12-03, `775fcae`)

### Fixed

- implement Default for scaffold state type (clippy new_without_default) (2026-12-15, `b9d1c63`)
- close Debian parity & test gaps and update STATUS.md (2026-12-09, `a2cb813`)
- remove duplicate description key breaking cargo metadata (2026-12-07, `60354ae`)

### Changed

- Expand DebSection to full archive set; canonical control field order (2026-12-09, `cf848dd`)
- Remove wiki staging files (docs live in GitHub Wiki) (2026-11-21, `20f185f`)
