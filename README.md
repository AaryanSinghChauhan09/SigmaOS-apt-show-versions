# SigmaOS-apt-show-versions

No GitHub description is set; component scope remains unclassified.

- **Category:** Package Management
- **Engine:** package_manager
- **Language:** Rust

## Packaging

`scripts/build-deb.sh` builds the binary with cargo and packs it as
`sigmaos-apt-show-versions_<ver>_<arch>.deb` via `dpkg-deb` for the
SigmaOS Debian overlay (`SigmaOS-pkgs-deb`, suite `trixie-sigmaos`).
The binary installs as `/usr/bin/sigmaos-apt-show-versions` —
deliberately **not** `/usr/bin/apt-show-versions` — so it cannot
collide with the archive package. `tests/build-deb.sh` verifies the
package. Flags: `--debug`, `--output=DIR`, `--version=VER` (default
`0.1.0-1` from `Cargo.toml`).

## Build & Test

```sh
cargo build
cargo test
```

Part of the SigmaOS multi-repository component ecosystem.
