# Changelog

All notable changes to this project will be documented in this file.

This project adheres to [Keep a Changelog](https://keepachangelog.com/en/1.0.0/)
and follows [Semantic Versioning](https://semver.org/).

## [0.3.0] - 2026-12-24

### Breaking changes 💥

- Leave resource requests and limits to each deployment (#48)

### Build system 🛠️

- Update sliplib to v0.45.0 (#47)

### Tests ✅

- Keep one test per break and pin what none caught (#46)

## [0.2.4] - 2026-12-23

### Build system 🛠️

- Update sliplib to v0.43.0 (#44)

## [0.2.3] - 2026-12-22

### Build system 🛠️

- Update sliplib to v0.36.1 (main) (#33)
- Update non-major (#34)
- Update sliplib to v0.39.0 (#35)
- Update sliplib to v0.41.0 (#39)
- Update rust crate serde to 1.0.230 (#36)
- Update pin-project-lite to 0.2.19 (#40)
- Update rust crate tokio to 1.55.0 (#41)
- Update sliplib to v0.42.1 (#38)

### CI/CD ⚙️

- Call the shared workflows from SvarogLab/.github v4.1.0 (#42)

### Changed 🔧

- Drop the resolver's unused derives, checks and URL parameter (#37)

## [0.2.2] - 2026-12-07

### Build system 🛠️

- Update sliplib to v0.32.0 (#26)
- Update sliplib to v0.36.0 (#27)
- Update non-major (#28)
- Update rust crate kube to 5.3.0 (#30)

### CI/CD ⚙️

- Move the shared workflows to v4.0.3 (#31)

### Documentation 📚

- Drop the note on the router's copy of the resolver (#25)

### Fixed 🐛

- Say when the node gives no route table (#24)
- Convert run's error into main's (#29)

## [0.2.1] - 2026-11-30

### Build system 🛠️

- Update sliplib to v0.29.0 (#19)

### Documentation 📚

- Shorten the README (#21)

### Fixed 🐛

- Update curve25519-dalek to 5.1.0 (#20)
- Install each route on-link when it has a gateway (#22)

## [0.2.0] - 2026-11-28

### Added ✨

- Report each source's last answer in the status (#17)

### Build system 🛠️

- Update sliplib to v0.28.2 (#16)

## [0.1.0] - 2026-11-27

### Breaking changes 💥

- Remove via from the Egress resource (#7)

### Added ✨

- Define the Egress resource and print its CRD (#2)
- Print the Egress resources of a version 1 file's bypass lists (#3)
- Resolve a list's sources to networks of both families (#4)
- Resolve each Egress that names the node and report its status (#9)
- Install each list's routes on the nodes it names (#11)
- Leave every node's endpoint out of each list (#13)

### Build system 🛠️

- Update sliplib to v0.28.1 (#12)
- Update non-major (#5)

### CI/CD ⚙️

- Keep renovate off the version 1 pins of egress-export (#8)
- Attach the deploy files to the release (#14)

### Changed 🔧

- Remove egress-export (#10)

### Miscellaneous 🧹

- Start the repository
- Lay out the repository (#1)
