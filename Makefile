.PHONY: all build release test coverage lint fmt fmt-check check ci \
        line-cap leak-scan protocol-gate alarm-selftest rules-audit deny advisories mend-advisories corpus snapshots install-hooks install \
        uninstall icon icon-seats deploy-seat deploy-selftest clean

# The build authority. Every gate step has ONE home here, and the pre-commit
# hook calls the same targets — so the hook, a hand-run `make check` and any
# future CI cannot drift into three different definitions of "green".

# Install location for `make install`. Defaults to the XDG-ish user-local
# convention; override for system-wide installs or packaging:
#   make install INSTALL_PREFIX=/usr/local
INSTALL_PREFIX ?= $(HOME)/.local
INSTALL_BIN    := $(INSTALL_PREFIX)/bin
# The freedesktop seats the mark is actually resolved through. `Icon=lernie` in
# the entry resolves by NAME through the hicolor theme, so the SVG's basename
# and the entry's `Icon=` must agree — as must `StartupWMClass` and the app id
# the window hands the toolkit (src/mark.rs). `mark::tests` pins all three.
INSTALL_APPS   := $(INSTALL_PREFIX)/share/applications
INSTALL_THEME  := $(INSTALL_PREFIX)/share/icons/hicolor
INSTALL_ICONS  := $(INSTALL_THEME)/scalable/apps

# Build output root. Exported so every cargo invocation below honours an
# override.
CARGO_TARGET_DIR ?= target
export CARGO_TARGET_DIR

# The suite signs ML-DSA certificates, which needs OpenSSL 3.5. The builder
# image keeps one off PATH beside its distribution's 3.0; take it where it
# exists, and leave every other box's PATH alone.
ifneq ($(wildcard /opt/openssl-3.5/bin/openssl),)
export PATH := /opt/openssl-3.5/bin:$(PATH)
endif

all: check

build:
	cargo build

release:
	cargo build --release

test:
	cargo test

TARPAULIN_PIN := 0.35.2

# The 100% coverage floor. The pin is checked before the run rather than
# after: a 0.35.4+ tarpaulin silently drops inline `#[cfg(test)] mod tests`
# files from the coverable denominator, so an unpinned run reports a weaker
# floor as a pass. The engine is set in tarpaulin.toml, which overrides a
# command-line --engine. See tarpaulin.toml.
coverage:
	@have=$$(cargo tarpaulin --version 2>/dev/null | awk '{print $$NF}'); \
	if [ "$$have" != "$(TARPAULIN_PIN)" ]; then \
	  echo "tarpaulin $(TARPAULIN_PIN) required (have: $${have:-none}); see tarpaulin.toml" >&2; \
	  echo "  cargo install cargo-tarpaulin --version $(TARPAULIN_PIN) --locked" >&2; \
	  exit 1; \
	fi
	cargo tarpaulin --fail-under 100 --skip-clean --out Stdout

# The complete static gate: the line cap + clippy (which reads Cargo.toml
# [lints]) + the ast-grep rules audit + the supply-chain audit. Every tool is
# pinned so the gate is reproducible — ast-grep 0.44.1 (sgconfig.yml),
# cargo-deny 0.20.2 (deny.toml), toolchain 1.95.0 (rust-toolchain.toml).
#
# Ordered by cost, cheapest first: `line-cap` is milliseconds,
# `deploy-selftest` is under a second and `leak-scan` is seconds, so a
# structural violation, a broken reconciler and a disclosure all fail before
# the minute-scale tools start.
lint:
	$(MAKE) line-cap
	$(MAKE) deploy-selftest
	$(MAKE) protocol-gate
	$(MAKE) alarm-selftest
	$(MAKE) leak-scan
	cargo clippy --all-targets -- -D warnings
	$(MAKE) rules-audit
	$(MAKE) deny

# The 300-line hard cap on every tracked source file, inline tests included.
# Docs and config are exempt. THIS TARGET IS THE ONE DEFINITION of the cap and
# of what counts as a source file; the pre-commit hook calls it and restates
# nothing.
#
# It scans the WHOLE TREE, not the staged diff. A hook that walked only the
# staged files would make the cap a sampling rather than an invariant: a file
# that crossed the cap and was never touched again would never be looked at
# again. `git ls-files` reads the INDEX, so a staged addition is covered before
# it is ever committed and a staged deletion is already gone.
#
# The cap is a variable, so the same target answers the design-time question:
# `make line-cap LINE_CAP=199` lists the >=200 pre-split band. That stays a
# hand-run view and never a gate — 300 is a WALL, not a target. A file resting
# ON the wall inverts the rule, firing on whoever touches it next, at the
# moment they are finishing something else, when the cheapest way out is
# exactly the line-shaving the rule forbids. Over the cap? Split along a real
# seam and record it in docs/DESIGN.md; never shave lines to duck the limit.
#
# The empty-set guard is this target's own negative check, the same
# two-direction discipline `rules-audit` holds: a broken pattern or a wrong
# working directory would otherwise enumerate nothing and pass silently, which
# is the exact failure this target exists to end.
LINE_CAP := 300
LINE_CAP_EXEMPT := \.(md|txt|toml|yaml|yml|json|lock)$$|(^|/)(Makefile|LICENSE|\.gitignore|\.githooks/)

line-cap:
	@files=$$(git ls-files | grep -Ev '$(LINE_CAP_EXEMPT)' || true); \
	n=$$(printf '%s\n' "$$files" | grep -c . || true); \
	over=$$(printf '%s\n' "$$files" | while IFS= read -r f; do \
	    { [ -n "$$f" ] && [ -f "$$f" ]; } || continue; \
	    c=$$(wc -l < "$$f"); \
	    [ "$$c" -gt $(LINE_CAP) ] && printf '  %s: %s lines\n' "$$f" "$$c"; \
	    true; \
	  done); \
	if [ "$$n" -eq 0 ]; then \
	  echo "line-cap: enumerated 0 source files — the scan is broken, not the tree" >&2; \
	  exit 1; \
	fi; \
	if [ -n "$$over" ]; then \
	  echo "error: source files over the $(LINE_CAP)-line cap:" >&2; \
	  printf '%s\n' "$$over" >&2; \
	  echo "       split along a real seam (docs/DESIGN.md) — do not shave lines." >&2; \
	  exit 1; \
	fi; \
	echo "line-cap: $$n source files, all within $(LINE_CAP) lines"

# The disclosure gate (bl-e878, ported from yog): no credential, routable
# address, MAC, home path, email, pasted dialogue, agent-session artifact,
# credential-shaped path or unreadable blob in the tree.
# `scripts/leak-rules.sh` is the ONE definition of what counts,
# `scripts/leak-scan.sh` runs it, and this target is the door — neither
# restates the other.
#
# BOTH DIRECTIONS in one target, the same discipline `rules-audit` holds: the
# self-test runs FIRST, and it is the stronger of the two checks. Every rule
# owns a fixture in which every non-comment line must be flagged BY THAT RULE
# and must carry the `notreal` marker, plus `clean.txt`/`clean-paths.txt` of
# near-misses that must NOT be flagged. A leak gate does not die by being
# wrong; it dies by silently matching nothing after a pattern is edited, and
# then passing everything forever — and a gate that cries wolf gets bypassed,
# which is the same death by the other road.
#
# It reads INDEX BLOBS, not the worktree: `git checkout-index` materializes the
# index into a scratch tree and the scan reads that, so the bytes scanned are
# the bytes committed. A leak that is `git add`ed and then overwritten with a
# clean copy on disk is still caught.
#
# The COMMIT MESSAGE is not in any tree, so no pre-commit step can see it;
# `.githooks/commit-msg` runs this same scanner over it. `make install-hooks`
# seats both.
leak-scan:
	@scripts/leak-scan.sh --self-test
	@scripts/leak-scan.sh

# The release-ordering gate's logic, proved both ways (bl-52b5; yog bl-bca2 is
# the other direction). yog mints the wire protocol version and this crate
# VENDORS a copy of the constant, so the skew is two-directional: yog must not
# publish a bump ahead of its consumers, and this repository must not publish
# one ahead of the server. thrall took the second road first — 0.0.15 shipped
# PROTOCOL 16 while the newest published yog spoke 15.
#
# `.github/workflows/release-plz.yml`'s `merge-release-pr` job spends the
# decision and CANNOT run locally, so the decision does not live there:
# `scripts/protocol-gate.sh` holds it, reads no network, and this target runs
# its self-test. Milliseconds, so it sits at the head of `lint`.
protocol-gate:
	@scripts/protocol-gate.sh --self-test

# `scripts/alarm.sh` is what tells the operator a scheduled run went red — one
# issue per streak — and it runs only on a runner, on a failure, so nothing
# else would ever judge it. Both directions under a stand-in `gh`.
alarm-selftest:
	@scripts/alarm.sh --self-test

# Static audit of every ast-grep rule (rules/, pinned ast-grep 0.44.1 — see
# sgconfig.yml). BOTH DIRECTIONS: `src` must be clean, AND every rule must
# still flag its deliberate violation in rules/fixtures, so a rule whose
# pattern silently stopped matching anything cannot pass as green forever.
#
# PER RULE, NOT PER DIRECTORY (bl-1827). This used to ask only whether
# `rules/fixtures` was flagged by SOMETHING, which nine live rules answer for a
# tenth dead one forever. It now runs each rule ALONE — `--filter` on the `id`
# read out of the rule's own file — and fails the rule that flags nothing. Two
# things follow, and the second is why the change was worth making:
#
#   - a rule that stops matching is named, individually, on the run it breaks;
#   - a rule with NOTHING TO MATCH IN `src` is measurable at all. The four
#     confinement rules are exactly that: lernie has no `unsafe` and no lock at
#     all, and its one child process sits in the file its own rule names, so
#     `ast-grep scan src` is silent about all four whether they work or not,
#     and this loop is the only thing that says they do.
#
# The id is read from the file rather than kept in a list here, so a new rule
# cannot be added to a stale list — and a new rule with no fixture fails on the
# run that adds it. The empty-set guard is the same discipline `line-cap`
# holds: enumerating no rules at all is a broken audit, not a clean tree.
rules-audit:
	ast-grep scan src
	@n=0; for r in rules/*.yml; do \
	  id=$$(sed -n 's/^id:[[:space:]]*//p' "$$r" | head -1); \
	  if [ -z "$$id" ]; then \
	    echo "rules-audit: $$r declares no id" >&2; exit 1; \
	  fi; \
	  n=$$((n + 1)); \
	  if ast-grep scan --filter "^$$id$$" rules/fixtures >/dev/null 2>&1; then \
	    echo "rules-audit: [$$id] flagged NOTHING in rules/fixtures — the rule has" >&2; \
	    echo "             regressed, or it was added without a fixture. Fix the rule" >&2; \
	    echo "             or write the violation; never delete the check." >&2; \
	    exit 1; \
	  fi; \
	done; \
	if [ "$$n" -eq 0 ]; then \
	  echo "rules-audit: enumerated 0 rules — the audit is broken, not the tree" >&2; \
	  exit 1; \
	fi; \
	echo "rules-audit: src clean; all $$n rules flagged their fixture"

# Supply-chain audit (cargo-deny 0.20.2 — see deny.toml): licenses, the
# TLS-stack bans, and registry-only sources — the facts about the TREE. The
# advisories are deliberately NOT here (bl-9c29): an advisory is a fact about
# the day, not the tree, and a gate that judged trees by it failed every tree
# in every Rust repo the hour one published (RUSTSEC-2026-0285, -0349), with
# the same lockfile bump as the only answer. That answer is `mend-advisories`,
# run daily by `.github/workflows/advisories.yml`.
deny:
	cargo deny check bans licenses sources

# The advisory check alone: the day's question, asked of this lockfile.
advisories:
	cargo deny check advisories

# Move the lockfile past every advisory it carries, then ask again. The crate
# names come off cargo-deny's own JSON diagnostics (one line per diagnostic,
# the advised crate at the root of each graph) rather than off its prose, so a
# reworded sentence cannot silently mend nothing; `cargo update -p` moves one
# crate within its semver range and nothing else. The re-check is the proof:
# an advisory with no fixed version leaves it failing, which is the one case
# that is a hand's, and the workflow says so by failing.
mend-advisories:
	cargo deny --format json check advisories 2>&1 \
	  | jq -r 'select(.type=="diagnostic" and .fields.severity=="error") | .fields.graphs[]?.Krate.name' \
	  | sort -u | xargs -r -n1 cargo update -p
	cargo deny check advisories

# Re-vendor the wire conformance corpus from a yog checkout. There is no
# published artifact and no endpoint (yog's corpus/README.md), so the corpus
# arrives by copy; the script never classifies a reply shape, because the
# directory a frame sits in is THIS repository's assertion about it. A shape
# yog has grown lands in corpus/unreadable/ and shows up in the diff.
#
#   make corpus YOG=../yog
YOG ?= ../yog

corpus:
	@scripts/refresh-corpus.sh "$(YOG)"

# **Look at the seat without a compositor.**
#
# One PNG per (world, size) of `src/snapshot`'s matrix, into
# `target/snapshots/`, which is untracked — an image is a derivation, and this
# repository's disclosure gate refuses every tracked binary outright.
#
# It is the snapshot TEST, run for its side effect and named here rather than
# copied: the matrix has one definition and it is the one the gate judges, so
# the picture an agent opens cannot drift from the frame the assertions read.
# `cargo test` writes them too — this target only saves you naming the test and
# turning its output back on.
snapshots:
	cargo test --lib snapshot::tests::the_matrix -- --nocapture

fmt:
	cargo fmt

fmt-check:
	cargo fmt --check

# The complete gate, and the exact target any CI runs. Cheap steps first.
check: fmt-check lint coverage

ci: check

# Arm this clone's git hooks: one symlink per file in .githooks/, seated in the
# repo's own hooks directory. Symlinks, not copies, so an updated hook is live
# without a re-run.
#
# NOT `core.hooksPath`, which a machine may set globally to a chain hook; a
# per-repo override would silence that machine-wide hook for this repo, while
# seating the links where git already looks keeps both.
#
# Refused from a linked worktree: `bl claim` deletes those, and links pointing
# into one would rot the moment the ball closed.
install-hooks:
	@top=$$(git rev-parse --path-format=absolute --show-toplevel) && \
	common=$$(git rev-parse --path-format=absolute --git-common-dir) && \
	if [ "$$common" != "$$top/.git" ]; then \
	  echo "install-hooks: run this in the main checkout, not a linked worktree" >&2; \
	  exit 1; \
	fi; \
	mkdir -p "$$common/hooks"; \
	for h in .githooks/*; do \
	  ln -sfn "$$top/$$h" "$$common/hooks/$${h#.githooks/}"; \
	done; \
	echo "hooks: seated $$(ls .githooks | tr '\n' ' ')in $$common/hooks"

# Re-emit the checked-in vector source from the generator that defines it
# (src/mark.rs). It is a DERIVATION and never a hand-edit: `mark::tests` asserts
# the tracked file still equals what the generator produces, so an edit made
# here without one made there fails the suite. This is the only sanctioned way
# to move it.
icon:
	@cargo run --quiet --example icon -- assets

# The freedesktop seats, as ONE target both `install` and a hand-run refresh go
# through. `install` runs it because on Wayland the compositor resolves the
# window's mark through the INSTALLED seats (app id -> the desktop entry ->
# Icon=lernie -> the theme), ignoring the icon the binary embeds entirely: a
# rebuilt binary alone can never refresh the mark.
#
# THE INSTALLED ENTRY NAMES AN ABSOLUTE BINARY; THE TRACKED ASSET NEVER DOES.
# `Exec=` is resolved by the desktop environment out of the SESSION's
# environment, not out of a login shell's — so the tracked `Exec=lernie` starts
# nothing at all on a box where the binary's directory is put on `PATH` by a
# shell profile the session never reads, which is the ordinary shape of a
# user-local or cargo bin directory. It fails silently: no window, no message,
# nothing in a log. Only an absolute path is safe, and it cannot live in the
# tracked file — that file is one repository's source for every box,
# `mark::tests` reads it for the three-way spelling agreement, and a real
# absolute path in it would be a disclosure besides. So the substitution
# happens HERE, at seat time, into the INSTALLED COPY ONLY, recomputed on every
# run rather than patched: a box already fixed by hand converges on this same
# answer instead of being edited a second time, and re-running is idempotent.
#
# The ladder is two rungs and a refusal:
#
#   1. `$(INSTALL_BIN)/lernie` — this Makefile's own installation, and it goes
#      FIRST precisely because the defect being fixed is that directory not
#      being on a PATH, INCLUDING the PATH `make` itself was handed.
#   2. `command -v lernie` — a binary some other hand installed elsewhere,
#      which is what the operator actually runs.
#   3. Neither, or a resolution that is not absolute: REFUSE, naming what was
#      looked for. An entry whose `Exec` resolves nowhere is the whole defect,
#      so writing one is not a fallback — it is the bug with a success message.
#
# rename(2) atomicity, for the same reason the binary below gets it: the temp
# name is in the SAME directory, so a launcher reading the entry sees whole-old
# or whole-new and never the window a partial write opens.
#
# The cache rebuild is not decoration. GTK judges a cache at the theme root
# valid while its mtime is >= the toplevel directory's, and installing into an
# existing SUBdirectory never bumps the toplevel — so a third-party
# gtk-update-icon-cache run serves its old index forever. Rebuilding makes the
# fresh file authoritative; the `touch` is the fallback where the tool is
# absent, and it also bumps the mtime a live shell rescans on.
icon-seats:
	@bin="$(INSTALL_BIN)/lernie"; \
	[ -x "$$bin" ] || bin=$$(command -v lernie 2>/dev/null || true); \
	case "$$bin" in /*) ;; *) \
	  echo "icon-seats: no lernie binary to name in the desktop entry." >&2; \
	  echo "  looked at $(INSTALL_BIN)/lernie, then PATH." >&2; \
	  echo "  run 'make install', or point INSTALL_PREFIX at where it lives." >&2; \
	  exit 1;; \
	esac; \
	mkdir -p "$(INSTALL_ICONS)" "$(INSTALL_APPS)"; \
	install -m 0644 assets/lernie.svg "$(INSTALL_ICONS)/lernie.svg"; \
	tmp="$(INSTALL_APPS)/.lernie.desktop.tmp"; \
	sed "s|^Exec=.*|Exec=$$bin|" assets/lernie.desktop > "$$tmp" && \
	  chmod 0644 "$$tmp" && mv -f "$$tmp" "$(INSTALL_APPS)/lernie.desktop"; \
	echo "icon seats: $(INSTALL_ICONS)/lernie.svg, $(INSTALL_APPS)/lernie.desktop (Exec=$$bin)"
	@if command -v gtk-update-icon-cache >/dev/null 2>&1; then \
	  gtk-update-icon-cache -q -f -t "$(INSTALL_THEME)" 2>/dev/null || true; \
	fi
	@touch "$(INSTALL_THEME)"

# rename(2) atomicity on the installed binary: write a temp name in the SAME
# directory, then `mv -f` it into place. Anything holding the old path — a
# desktop launcher, a shell that already resolved it — then sees whole-old or
# whole-new, never the ENOENT window install(1) opens between its unlink and
# its write.
#
# The ORDER is load-bearing and that is why `icon-seats` is a recipe step here
# rather than a prerequisite: the entry it writes names the binary, so the
# binary has to be in place before it looks. As a prerequisite it ran first, and
# on a box installing for the very first time it would find nothing and refuse
# — the fresh install being exactly the case that has to work.
install: release
	@mkdir -p "$(INSTALL_BIN)"
	@install -m 0755 $(CARGO_TARGET_DIR)/release/lernie "$(INSTALL_BIN)/.lernie.tmp" && \
	  mv -f "$(INSTALL_BIN)/.lernie.tmp" "$(INSTALL_BIN)/lernie"
	@echo "installed $(INSTALL_BIN)/lernie"
	@$(MAKE) --no-print-directory icon-seats

uninstall:
	@rm -f "$(INSTALL_BIN)/lernie" \
	       "$(INSTALL_ICONS)/lernie.svg" \
	       "$(INSTALL_APPS)/lernie.desktop"
	@echo "removed the binary and its icon seats"

# Continuous deployment for a SEAT BOX (bl-155a): seat a user timer that
# installs the newest released lernie from crates.io, unattended, from then on.
#
#   make deploy-seat HOST=<ssh-host>
#
# HOST is an argument and never a default. No address, account or machine name
# belongs in this tree — the leak gate's rule — and the severability one says
# the same thing from the other side: a second seat is a second argument, not
# an edit, and a box that should stop tracking releases stops with a
# `systemctl --user disable` and no change here at all.
#
# It seats a timer; it does not carry a build. The server's deployment moves an
# image because an image is its unit of install; a seat's unit of install is a
# published version and the registry already serves it, so what crosses the ssh
# channel is three small text files. Nothing is restarted, because a seat is a
# window somebody launched: `cargo install` replaces the binary by rename, an
# open window finishes its session on the build it started under, and the next
# launch is the adoption. `scripts/deploy/lernie-update`'s header carries the
# protocol-skew consequence — a seat may run ahead of its server for up to an
# hour, and the fail-closed hello refusing it is the designed behavior.
# With no HOST it seats THIS box, and that is the common case rather than the
# fallback: a seat is a window, the box most likely to run a window is the
# workstation somebody is sitting at, and that box is the one least likely to be
# running an sshd — it cannot ssh to itself (bl-bae7). One target, two carriers,
# no second verb; `scripts/deploy/seat.sh` spells the payload once and only its
# `put`/`run` differ.
deploy-seat:
	@scripts/deploy/seat.sh $(HOST)

# The reconciler's regression half, and a step of `lint` above rather than a
# target beside it. It drives the real `lernie-update` under fake `curl` and
# `cargo` shims in a scratch HOME — no network, no registry, no toolchain, no
# release, and no machine touched — so the thing the gate judges is the file
# that actually ships to the box. Both directions in one table: half its cases
# assert an install happened with exactly which arguments, half assert `cargo`
# was never invoked at all. A reconciler that installs on every tick and one
# that has quietly stopped installing are both broken, and only one is loud.
deploy-selftest:
	@scripts/deploy/update-selftest.sh

# There is deliberately NO `publish` target. `Cargo.toml` carries
# `publish = false`: the seat's first release is the coordinated cutover moment
# for the whole four-component split, and it is an operator decision that has
# not been made. `cargo publish` is irreversible — a yanked version stays
# downloadable — and the name carries two eras besides, so a first publish
# under it is the act that fixes the fence in the public record. A convenience
# target for an irreversible act is how the act happens by accident.

clean:
	cargo clean
