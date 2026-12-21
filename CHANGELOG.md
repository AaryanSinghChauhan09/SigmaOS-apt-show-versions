# Changelog

## Unreleased

### Added

- ship changelog.Debian.gz in .deb payload (2026-12-20, `e7e27c3`)
- dpkg-deb packaging for the SigmaOS Debian overlay (2026-12-19, `8a4a26c`)
- Add change classification matching apt-show-versions -u/-d/-m/-o/-i (2026-12-09, `70049a3`)
- real apt-show-versions — installed vs candidate report (2026-12-04, `92f9ec4`)

### Fixed

- strip ELF payload and repair changelog test (2026-12-20, `5fe84cf`)
- reference common-licenses/GPL-3 in copyright (2026-12-20, `0b26916`)
- --help prints usage to stdout and exits 0 (2026-12-14, `c64a378`)

### Changed

- elide explicit lifetime in by_change (2026-12-09, `09e1c71`)
- show-versions: fix revision-vs-absent comparison to match dpkg (2026-12-09, `ec32795`)
- Refresh AI-AGENT-STATUS.md (2026-12-09, `05daa7f`)
- apt-show-versions: digits sort before letters in verrevcmp (2026-12-09, `da99442`)
- Remove wiki staging files (docs live in GitHub Wiki) (2026-11-21, `afec1c4`)
