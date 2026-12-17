# Fettle — build, test, verify and package helper.
#
# Run `make help` for the target list. Useful variables:
#   TARGET=<rust-triple>   build for another platform (default: host triple)
#   LINKER=<path>          linker override for cross builds (auto-detected)
#   APP_ARGS / ARGS        extra args for `make run` / `make cli` / `make fps-probe`
#   PROBE_FRAMES=<n>       frames for `make fps-probe` (default 600)
#   FPS_JSON=<path>        framestats JSON output for `make fps-probe` (default target/fps.json)
#   FUZZ_MINUTES=<m>       minutes per target for `make fuzz-campaign` (default 60)
#   FUZZ_OUT=<dir>         campaign output dir (default target/fuzz-campaign-<UTC>)
#   TEST_ARGS              extra args for `make test` (e.g. TEST_ARGS="-p fettle-ops")
#   CASE=<name>            ui_harness case for `make ui-harness` (default: workflow)

SHELL := /bin/sh
.DEFAULT_GOAL := help

# ---------------------------------------------------------------------------
# Toolchain and target selection
# ---------------------------------------------------------------------------
CARGO  ?= cargo
RUSTUP ?= rustup
PYTHON ?= python3

HOST := $(shell rustc -vV 2>/dev/null | sed -n 's/^host: //p')
ifeq ($(strip $(HOST)),)
$(error rustc not found in PATH — install a Rust toolchain (edition 2024, stable) first)
endif

HOST_DARWIN := $(findstring apple-darwin,$(HOST))

# TARGET unset -> native build (cargo writes to target/release).
# TARGET=<triple> -> cross build (cargo gets --target and writes to
# target/<triple>/release, even when the triple equals the host).
ifneq ($(strip $(TARGET)),)
  CROSS       := 1
  TRIPLE      := $(TARGET)
  TARGET_FLAG := --target $(TRIPLE)
  BIN_DIR     := target/$(TRIPLE)/release
else
  CROSS       :=
  TRIPLE      := $(HOST)
  TARGET_FLAG :=
  BIN_DIR     := target/release
endif

EXE      := $(if $(findstring windows,$(TRIPLE)),.exe,)
HOST_EXE := $(if $(findstring windows,$(HOST)),.exe,)

APP_BIN       := $(BIN_DIR)/fettle-app$(EXE)
CLI_BIN       := $(BIN_DIR)/fettle$(EXE)
BENCH_BIN     := $(BIN_DIR)/fettle-bench$(EXE)
CORPUSGEN_BIN := $(BIN_DIR)/fettle-corpusgen$(EXE)

VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml 2>/dev/null | head -1)

# Cross-compilation linker wiring. Pass LINKER=<path> to choose the linker;
# otherwise the usual system cross compilers are auto-detected when installed
# (mingw-w64 for *-windows-gnu, aarch64-linux-gnu-gcc for aarch64 Linux).
TARGET_UPPER := $(shell printf '%s' '$(TRIPLE)' | tr 'a-z-' 'A-Z_')
ifeq ($(CROSS),1)
  ifeq ($(strip $(LINKER)),)
    ifneq ($(findstring windows-gnu,$(TRIPLE)),)
      LINKER := $(firstword $(foreach c,x86_64-w64-mingw32-gcc aarch64-w64-mingw32-gcc i686-w64-mingw32-gcc,$(if $(shell command -v $(c) 2>/dev/null),$(c))))
    else ifneq ($(findstring linux-gnu,$(TRIPLE)),)
      ifneq ($(findstring aarch64,$(TRIPLE)),)
        LINKER := $(if $(shell command -v aarch64-linux-gnu-gcc 2>/dev/null),aarch64-linux-gnu-gcc,)
      endif
    endif
  endif
  ifneq ($(strip $(LINKER)),)
    export CARGO_TARGET_$(TARGET_UPPER)_LINKER := $(LINKER)
  endif
endif

# ---------------------------------------------------------------------------
# Help
# ---------------------------------------------------------------------------
.PHONY: help
help:
	@echo "Fettle — build, test, verify and package helper"
	@echo ""
	@echo "Usage: make <target> [TARGET=<rust-triple>] [VAR=value]"
	@echo ""
	@echo "Build / run:"
	@echo "  build                 release-build fettle-app, fettle, fettle-bench, fettle-corpusgen"
	@echo "  build-app             release-build only the GUI app (fettle-app)"
	@echo "  build-cli             release-build only the CLI (fettle)"
	@echo "  build-debug           debug-build the whole workspace (host)"
	@echo "  run                   launch the app            (APP_ARGS, e.g. APP_ARGS=\"--open file.fettle\")"
	@echo "  cli                   run the CLI              (ARGS, default --help)"
	@echo "  smoke                 real-window launch smoke test -> PNG screenshot"
	@echo "  fps-probe             real-window frame-rate probe -> target/fps.json (APP_ARGS, PROBE_FRAMES)"
	@echo "  perf                  offscreen 2M-triangle viewport benchmark"
	@echo "  perf-check            perf benchmark + gate check (phase3_perf_check.py)"
	@echo ""
	@echo "Cross / other platforms:"
	@echo "  build TARGET=<triple> build for another platform (output in target/<triple>/release)"
	@echo "  build-linux-x64       alias for TARGET=x86_64-unknown-linux-gnu"
	@echo "  build-linux-arm64     alias for TARGET=aarch64-unknown-linux-gnu  (needs aarch64-linux-gnu-gcc)"
	@echo "  build-windows-x64     alias for TARGET=x86_64-pc-windows-gnu     (needs mingw-w64)"
	@echo "  build-macos-x64       alias for TARGET=x86_64-apple-darwin        (on macOS)"
	@echo "  build-macos-arm64     alias for TARGET=aarch64-apple-darwin       (on macOS)"
	@echo "  build-macos-universal macOS: lipo x86_64 + arm64 -> target/universal/release"
	@echo "  target-add            rustup target add <TARGET>"
	@echo "  platforms             show host/target/binaries dir and which rust targets are installed"
	@echo ""
	@echo "Tests and checks (host):"
	@echo "  test                  cargo test --workspace (unit + widget tests)"
	@echo "  fmt / fmt-check       cargo fmt --all / --check"
	@echo "  lint                  cargo clippy --workspace --all-targets -- -D warnings"
	@echo "  layers                cargo xtask layers (core stays UI-agnostic)"
	@echo "  license               SPDX headers + Cargo.toml license + LICENSE check"
	@echo "  check                 fmt-check + lint + layers + license + test"
	@echo "  ci                    check + bench-check + scan + mutation-smoke + static-audit"
	@echo "  doc                   cargo doc --workspace --no-deps"
	@echo ""
	@echo "Corpus and benchmarks:"
	@echo "  corpus                generate the synthetic corpus (340 cases + 30 pairs)"
	@echo "  corpus-real           fetch ~200 real Thingi10K models (network)"
	@echo "  corpus-3mf            fetch 10 real 3MF samples (network)"
	@echo "  bench                 fettle-bench all (repair + pairs + perf + e2e) -> target/bench/bench.json"
	@echo "  bench-check           bench + regression gate vs docs/benchmarks/phase0-run2.json"
	@echo "  roundtrip             IO round-trip over corpus + 3MF samples"
	@echo "  report                repair report for one file: make report FILE=mesh.stl [JSON=out.json]"
	@echo "  scan                  CLI report scan over the generated corpus (corpus_scan test)"
	@echo "  mutation-smoke        deterministic parser mutation test (fast)"
	@echo "  fuzz                  fuzz smoke (libFuzzer via cargo-fuzz, or mutation fallback)"
	@echo "  fuzz-campaign         parallel 6-target libFuzzer campaign (FUZZ_MINUTES=60, FUZZ_OUT)"
	@echo ""
	@echo "UI verification:"
	@echo "  ui-cases              list fettle-ui-harness cases"
	@echo "  ui-harness            run a case against real widgets: make ui-harness CASE=workflow"
	@echo "  ui-workflow           shortcut for CASE=workflow (69 checks, full Phase 2 workflow in the UI)"
	@echo "  static-audit          static no-bypass audit of crates/app (UI mutations only via commands)"
	@echo "  verify-selftest       selftests of the python verification tooling (rewrites tools/verify/results)"
	@echo ""
	@echo "Packaging:"
	@echo "  dist                  stage binaries + README + LICENSE in dist/ and tar.gz them (+ .sha256)"
	@echo "  package-appimage      build dist/Fettle-<ver>-x86_64.AppImage (+ .sha256)"
	@echo "  package-flatpak       build + install org.fettle.Fettle Flatpak (flatpak-builder, user)"
	@echo "  release-check         fmt-check + lint + layers + license + test (pre-tag automatable checks)"
	@echo "  install               copy fettle + fettle-app to $(PREFIX)/bin (PREFIX default ~/.local)"
	@echo "  clean / distclean     cargo clean (+ harness target) / also remove dist/"
	@echo ""
	@echo "Examples:"
	@echo "  make build && make run"
	@echo "  make cli ARGS=\"repair corpus/generated/cases/deleted_faces_001.stl -o /tmp/fixed.stl\""
	@echo "  make ui-harness CASE=panels"
	@echo "  make TARGET=x86_64-pc-windows-gnu build-windows-x64 dist"
	@echo "  make smoke && make perf-check"
	@echo "  make fps-probe APP_ARGS=\"--open model.fettle\""

# ---------------------------------------------------------------------------
# Target guard (runs before any cross build)
# ---------------------------------------------------------------------------
.PHONY: target-check
target-check:
	@if [ "$(CROSS)" = "1" ]; then \
	  if ! $(RUSTUP) target list --installed 2>/dev/null | grep -qx "$(TRIPLE)"; then \
	    echo "error: Rust target $(TRIPLE) is not installed. Run: make target-add TARGET=$(TRIPLE)"; exit 1; \
	  fi; \
	  case "$(TRIPLE)" in \
	    *-windows-gnu) \
	      if [ -z "$(LINKER)" ]; then \
	        echo "error: cross-building for $(TRIPLE) needs a mingw-w64 linker (e.g. x86_64-w64-mingw32-gcc)."; \
	        echo "       Install mingw-w64, or pass LINKER=<path>."; exit 1; \
	      fi ;; \
	    *-windows-msvc) \
	      if [ "$(HOST)" != "$(TRIPLE)" ]; then \
	        echo "error: the MSVC target must be built on Windows (or use the -windows-gnu target)."; exit 1; \
	      fi ;; \
	    *-apple-darwin) \
	      if [ "$(HOST)" != "$(TRIPLE)" ] && [ -z "$(HOST_DARWIN)" ] && [ -z "$(LINKER)" ]; then \
	        echo "error: macOS targets must be built on macOS (or with an osxcross SDK passed as LINKER=<path>)."; exit 1; \
	      fi ;; \
	    *-linux-gnu) \
	      if [ "$(HOST)" != "$(TRIPLE)" ] && [ -z "$(LINKER)" ]; then \
	        echo "warning: no cross linker found for $(TRIPLE); pass LINKER=<gcc> if the link step fails"; \
	      fi ;; \
	  esac; \
	fi

# ---------------------------------------------------------------------------
# Build and run
# ---------------------------------------------------------------------------
.PHONY: build build-app build-cli build-debug run cli
build: target-check
	$(CARGO) build --release $(TARGET_FLAG) -p fettle-app -p fettle-cli -p fettle-bench -p fettle-corpusgen
	@echo "built for $(TRIPLE):"
	@echo "  $(APP_BIN)"
	@echo "  $(CLI_BIN)"
	@echo "  $(BENCH_BIN)"
	@echo "  $(CORPUSGEN_BIN)"

build-app: target-check
	$(CARGO) build --release $(TARGET_FLAG) -p fettle-app
	@echo "built: $(APP_BIN)"

build-cli: target-check
	$(CARGO) build --release $(TARGET_FLAG) -p fettle-cli
	@echo "built: $(CLI_BIN)"

build-debug:
	$(CARGO) build --workspace

APP_ARGS ?=
ARGS ?= --help

run: build-app
	@if [ "$(TRIPLE)" != "$(HOST)" ]; then \
	  echo "error: cannot run a $(TRIPLE) binary on $(HOST). Build and run on that platform."; exit 1; \
	fi
	$(APP_BIN) $(APP_ARGS)

cli: build-cli
	@if [ "$(TRIPLE)" != "$(HOST)" ]; then \
	  echo "error: cannot run a $(TRIPLE) binary on $(HOST). Build and run on that platform."; exit 1; \
	fi
	$(CLI_BIN) $(ARGS)

# ---------------------------------------------------------------------------
# App smoke / performance
# ---------------------------------------------------------------------------
SMOKE_FRAMES ?= 60
SMOKE_PNG    ?= target/smoke.png

.PHONY: smoke
smoke: build-app
	@if [ "$(TRIPLE)" != "$(HOST)" ]; then echo "error: cannot run a $(TRIPLE) binary on $(HOST)."; exit 1; fi
	$(APP_BIN) --smoke-frames $(SMOKE_FRAMES) --screenshot $(SMOKE_PNG)
	@echo "screenshot written: $(SMOKE_PNG)"

PERF_TRIS   ?= 2000000
PERF_FRAMES ?= 600
PERF_JSON   ?= target/perf.json
PROBE_FRAMES ?= 600
FPS_JSON     ?= target/fps.json
ADAPTER     ?=

.PHONY: perf perf-check
perf: build-app
	@if [ "$(TRIPLE)" != "$(HOST)" ]; then echo "error: cannot run a $(TRIPLE) binary on $(HOST)."; exit 1; fi
	@mkdir -p $(dir $(PERF_JSON))
	$(APP_BIN) --perf --tris $(PERF_TRIS) --frames $(PERF_FRAMES) $(if $(ADAPTER),--adapter "$(ADAPTER)") --json $(PERF_JSON)

perf-check: perf
	$(PYTHON) tools/verify/phase3_perf_check.py --report $(PERF_JSON) --out $(dir $(PERF_JSON))perf-check.json

.PHONY: fps-probe
fps-probe: build-app
	$(APP_BIN) --fps-probe $(PROBE_FRAMES) --stats $(FPS_JSON) $(APP_ARGS)

# ---------------------------------------------------------------------------
# Format, lint, tests, docs
# ---------------------------------------------------------------------------
TEST_ARGS ?=

.PHONY: test fmt fmt-check lint layers license doc check ci
test:
	$(CARGO) test --workspace $(TEST_ARGS)

fmt:
	$(CARGO) fmt --all

fmt-check:
	$(CARGO) fmt --all --check

lint:
	$(CARGO) clippy --workspace --all-targets -- -D warnings

layers:
	$(CARGO) xtask layers

license:
	$(PYTHON) scripts/check-license-headers.py

doc:
	$(CARGO) doc --workspace --no-deps

check: fmt-check lint layers license test
ci: check bench-check scan mutation-smoke static-audit

# ---------------------------------------------------------------------------
# Corpus, benchmarks, fuzzing
# ---------------------------------------------------------------------------
.PHONY: corpus corpus-real corpus-3mf bench bench-check roundtrip report scan mutation-smoke fuzz
corpus: corpus/generated/manifest.json
	@echo "corpus ready: corpus/generated/manifest.json"

corpus/generated/manifest.json:
	scripts/gen-defects.sh

corpus-real:
	scripts/fetch-corpus.sh

corpus-3mf:
	scripts/fetch-3mf-samples.sh

BENCH_REPS     ?= 3
BENCH_JSON     ?= target/bench/bench.json
BENCH_BASELINE ?= docs/benchmarks/phase0-run2.json

bench: build corpus/generated/manifest.json
	@mkdir -p $(dir $(BENCH_JSON))
	$(BENCH_BIN) all --corpus corpus --jobs 1 --reps $(BENCH_REPS) --e2e --json $(BENCH_JSON)

bench-check: bench
	$(PYTHON) scripts/check-bench-regression.py $(BENCH_JSON) $(BENCH_BASELINE)

ROUNDTRIP_JSON    ?= target/bench/roundtrip.json
ROUNDTRIP_SAMPLES ?= corpus/3mf-samples

roundtrip: build corpus/generated/manifest.json
	@mkdir -p $(dir $(ROUNDTRIP_JSON))
	@s=""; [ -d "$(ROUNDTRIP_SAMPLES)" ] && s="--samples $(ROUNDTRIP_SAMPLES)"; \
	$(BENCH_BIN) roundtrip --corpus corpus $$s --json $(ROUNDTRIP_JSON)

FILE ?=
JSON ?=
report: build
	@if [ -z "$(FILE)" ]; then echo "usage: make report FILE=<mesh.stl> [JSON=<out.json>]"; exit 2; fi
	$(BENCH_BIN) report $(FILE) $(if $(JSON),--json $(JSON))

scan: corpus/generated/manifest.json
	$(CARGO) test -p fettle-cli --test corpus_scan -- --nocapture

mutation-smoke:
	$(CARGO) test -p fettle-io --test mutation_smoke

FUZZ_RUNS     ?= 20000
FUZZ_MAX_TIME ?= 60

fuzz:
	FUZZ_RUNS=$(FUZZ_RUNS) FUZZ_MAX_TIME=$(FUZZ_MAX_TIME) scripts/fuzz-smoke.sh

FUZZ_MINUTES ?= 60
.PHONY: fuzz-campaign
fuzz-campaign:
	scripts/fuzz-campaign.sh --minutes $(FUZZ_MINUTES) $(if $(FUZZ_OUT),--out "$(FUZZ_OUT)",)

# ---------------------------------------------------------------------------
# UI verification (tools/verify/ui_harness — independent egui_kittest harness)
# ---------------------------------------------------------------------------
UI_DIR  := tools/verify/ui_harness
UI_BIN  := $(UI_DIR)/target/release/fettle-ui-harness$(HOST_EXE)
CASE    ?= workflow
UI_ARGS ?=

.PHONY: ui-harness-build ui-harness ui-workflow ui-cases
ui-harness-build:
	$(CARGO) build --release --manifest-path $(UI_DIR)/Cargo.toml

ui-harness: ui-harness-build $(if $(CROSS),,build)
	@if [ "$(TRIPLE)" != "$(HOST)" ]; then echo "error: ui-harness drives host binaries; do not pass TARGET."; exit 1; fi
	$(UI_BIN) $(CASE) --fettle-bin $(CLI_BIN) --app-bin $(APP_BIN) $(UI_ARGS)

ui-workflow:
	@$(MAKE) --no-print-directory ui-harness CASE=workflow

ui-cases: ui-harness-build
	$(UI_BIN) list

# ---------------------------------------------------------------------------
# Verification tooling
# ---------------------------------------------------------------------------
.PHONY: static-audit verify-selftest
static-audit:
	@mkdir -p target/verify
	$(PYTHON) tools/verify/phase3_static_audit.py --out target/verify/static-audit.json

# These selftests rewrite logs/fixtures under tools/verify/ (tracked files may
# show as modified afterwards).
verify-selftest:
	bash tools/verify/phase1_selftest.sh
	bash tools/verify/phase2_selftest.sh
	bash tools/verify/phase3_selftest.sh

# ---------------------------------------------------------------------------
# Package / install / clean
# ---------------------------------------------------------------------------
DIST_DIR ?= dist

.PHONY: dist install clean distclean
dist: build
	@rm -rf "$(DIST_DIR)/fettle-$(VERSION)-$(TRIPLE)"
	@mkdir -p "$(DIST_DIR)/fettle-$(VERSION)-$(TRIPLE)"
	@for b in fettle-app fettle fettle-bench fettle-corpusgen; do \
	  cp "$(BIN_DIR)/$$b$(EXE)" "$(DIST_DIR)/fettle-$(VERSION)-$(TRIPLE)/" || exit 1; \
	done
	@cp README.md LICENSE "$(DIST_DIR)/fettle-$(VERSION)-$(TRIPLE)/"
	@tar -C "$(DIST_DIR)" -czf "$(DIST_DIR)/fettle-$(VERSION)-$(TRIPLE).tar.gz" "fettle-$(VERSION)-$(TRIPLE)"
	@( cd "$(DIST_DIR)" && sha256sum "fettle-$(VERSION)-$(TRIPLE).tar.gz" > "fettle-$(VERSION)-$(TRIPLE).tar.gz.sha256" )
	@echo "wrote $(DIST_DIR)/fettle-$(VERSION)-$(TRIPLE).tar.gz (+ .sha256)"

.PHONY: package-appimage package-flatpak release-check
package-appimage:
	scripts/build-appimage.sh

package-flatpak:
	@rustup target list --installed 2>/dev/null | grep -qx x86_64-unknown-linux-musl || { echo "error: run: rustup target add x86_64-unknown-linux-musl"; exit 1; }
	$(CARGO) build --release --target x86_64-unknown-linux-musl -p fettle-app -p fettle-cli
	flatpak-builder --user --install --force-clean --default-branch=stable target/flatpak-build packaging/flatpak/org.fettle.Fettle.yml

release-check: fmt-check lint layers license test

PREFIX ?= $(HOME)/.local
install: build
	@if [ "$(TRIPLE)" != "$(HOST)" ]; then echo "error: install only works for host builds."; exit 1; fi
	@mkdir -p "$(PREFIX)/bin"
	@cp "$(APP_BIN)" "$(CLI_BIN)" "$(PREFIX)/bin/"
	@echo "installed: $(PREFIX)/bin/fettle$(EXE) $(PREFIX)/bin/fettle-app$(EXE)"

clean:
	$(CARGO) clean
	@rm -rf "$(UI_DIR)/target"

distclean: clean
	@rm -rf "$(DIST_DIR)"

# ---------------------------------------------------------------------------
# Platform shortcuts (thin wrappers around `make build TARGET=<triple>`)
# ---------------------------------------------------------------------------
.PHONY: build-linux-x64 build-linux-arm64 build-windows-x64 build-macos-x64 build-macos-arm64 build-macos-universal
build-linux-x64:
	@$(MAKE) --no-print-directory build TARGET=x86_64-unknown-linux-gnu

build-linux-arm64:
	@$(MAKE) --no-print-directory build TARGET=aarch64-unknown-linux-gnu

build-windows-x64:
	@$(MAKE) --no-print-directory build TARGET=x86_64-pc-windows-gnu

build-macos-x64:
	@$(MAKE) --no-print-directory build TARGET=x86_64-apple-darwin

build-macos-arm64:
	@$(MAKE) --no-print-directory build TARGET=aarch64-apple-darwin

build-macos-universal:
	@if [ -z "$(HOST_DARWIN)" ]; then echo "error: build-macos-universal must run on macOS."; exit 1; fi
	@$(MAKE) --no-print-directory build TARGET=x86_64-apple-darwin
	@$(MAKE) --no-print-directory build TARGET=aarch64-apple-darwin
	@mkdir -p target/universal/release
	@for b in fettle-app fettle fettle-bench fettle-corpusgen; do \
	  lipo -create "target/x86_64-apple-darwin/release/$$b" "target/aarch64-apple-darwin/release/$$b" \
	    -output "target/universal/release/$$b" || exit 1; \
	done
	@echo "universal binaries: target/universal/release/"

# ---------------------------------------------------------------------------
# Target management / info
# ---------------------------------------------------------------------------
.PHONY: target-add platforms
target-add:
	@if [ -z "$(strip $(TARGET))" ]; then echo "usage: make target-add TARGET=<rust-triple>"; exit 2; fi
	$(RUSTUP) target add $(TARGET)

platforms:
	@echo "host triple:   $(HOST)"
	@echo "build triple:  $(TRIPLE) $(if $(CROSS),(cross-compile), (native))"
	@echo "linker:        $(if $(strip $(LINKER)),$(LINKER),$(if $(CROSS),none — set LINKER=<path> if needed,cargo default))"
	@echo "binaries dir:  $(BIN_DIR)"
	@echo ""
	@echo "installed Rust targets:"
	@$(RUSTUP) target list --installed 2>/dev/null | sed 's/^/  /' || true
	@echo ""
	@echo "common targets (x = rust std installed):"
	@for t in x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-pc-windows-gnu x86_64-pc-windows-msvc x86_64-apple-darwin aarch64-apple-darwin; do \
	  if $(RUSTUP) target list --installed 2>/dev/null | grep -qx "$$t"; then mark="x"; else mark=" "; fi; \
	  echo "  [$$mark] $$t"; \
	done
	@echo ""
	@echo "notes:"
	@echo "  add a target:       make target-add TARGET=x86_64-pc-windows-gnu"
	@echo "  Linux -> Windows:   needs mingw-w64 (x86_64-w64-mingw32-gcc); or LINKER=<path>"
	@echo "  Linux -> Linux arm: needs aarch64-linux-gnu-gcc (package: gcc-aarch64-linux-gnu)"
	@echo "  macOS targets:      build on macOS (make build-macos-arm64 / build-macos-universal)"
	@echo "  Windows msvc:       build on Windows; x86_64-pc-windows-gnu also runs on Windows"
