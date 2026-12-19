# The resolved tokens are sokkel-design's, copied from .parity/sokkel-design (scripts/design.ts),
# and sokkel-ui is read from .parity/sokkel-ui (scripts/sokkel.ts): clones fetched from GitHub on
# every run, read and never written.

.PHONY: help tokens tokens-check parity parity-web fmt fmt-check check wasm-check test snapshots clean storybook runs tasks status logs planner storage dashboard scene-editor apps release all

help:
	@echo "make tokens        copy sokkel-design's resolved tokens, as GitHub has them, into the core crate"
	@echo "make tokens-check  fail when the copy is not sokkel-design's"
	@echo "make parity        what changed in sokkel-ui's tasks example since it was ported, and the board"
	@echo "make parity-web    rebuild the web tasks example and shoot its screens"
	@echo "make fmt           format the workspace"
	@echo "make check         clippy with warnings denied"
	@echo "make wasm-check    cargo check of the library crates for the web (wasm32-unknown-unknown)"
	@echo "make test          every test, snapshots included"
	@echo "make snapshots     record the snapshots again (look at them before committing)"
	@echo "make storybook     run the storybook"
	@echo "make runs          run the example app"
	@echo "make tasks         run sokkel-ui's tasks example, ported one to one"
	@echo "make status        run sokkel-ui's status example, being ported one to one"
	@echo "make dashboard     run sokkel-ui's dashboard example, being ported one to one"
	@echo "make scene-editor  run sokkel-ui's scene editor example, ported one to one"
	@echo "make logs, make planner, make storage   run egui's own example apps"
	@echo "make apps          build every example app in release and bundle each as a macOS .app in dist/apps/"
	@echo "make release       cut release VERSION=X.Y.Z on the contract's minor: version, changelog, gates, signed commit and tag (pushes nothing)"
	@echo "make all           fmt-check, check, wasm-check and test"
	@echo "make clean         remove the build, the bundled apps and snapshot leftovers (keeps .parity)"

# The sokkel-ui and sokkel-design clones in .parity stay: they are fetched again on every run anyway.
clean:
	cargo clean
	rm -rf dist
	find crates examples -name '*.new.png' -o -name '*.diff.png' -o -name '*.old.png' | xargs rm -f

tokens:
	bun scripts/design.ts

tokens-check:
	bun scripts/design.ts --check

parity:
	bun scripts/parity.ts check tasks
	bun scripts/parity.ts board tasks

parity-web:
	bun scripts/parity.ts web tasks

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

check:
	cargo clippy --workspace --all-targets -- -D warnings

# The library crates an app may build for the web. sokkel-egui-maps is not among them: its
# OpenFreeMap lookup is a blocking request on a thread, which the web has neither of.
WASM_CRATES := sokkel-egui sokkel-egui-charts sokkel-egui-graph sokkel-egui-dock sokkel-egui-media \
	sokkel-egui-dhis2 sokkel-egui-fhir sokkel-egui-scene sokkel-egui-presentation

wasm-check:
	cargo check --target wasm32-unknown-unknown $(addprefix -p ,$(WASM_CRATES))

test:
	cargo test --workspace

snapshots:
	UPDATE_SNAPSHOTS=1 cargo test --workspace

storybook:
	cargo run -p storybook

runs:
	cargo run -p runs

tasks:
	cargo run -p tasks

status:
	cargo run -p status

logs:
	cargo run -p logs

planner:
	cargo run -p planner

storage:
	cargo run -p storage

dashboard:
	cargo run -p dashboard

scene-editor:
	cargo run -p scene-editor

apps:
	scripts/bundle.sh

release:
	scripts/release.sh "$(VERSION)"

all: fmt-check check wasm-check test
