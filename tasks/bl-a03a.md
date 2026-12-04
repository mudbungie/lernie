+++
title = "release-plz macOS artifact job: macos-14 runner image retired 2026-11-02 — move to macos-26"
created = 1796356888
updated = 1796356889
claimant = "Kestrel-mac"
root_commit = "3efc0d263898c425a0ff2bb042938233e838f436"
+++
GitHub retired macos-14; the macOS artifact job is cancelled in seconds, so the latest release has no macOS verdict. runner-images README (2026-12-03) lists arm64 labels macos-15 and macos-26 (macos-latest -> 26). Move release-plz.yml's macos job and docs/DESIGN.md to macos-26; first macOS proof of the aws-lc-rs provider (bl-e800).