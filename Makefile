.PHONY: build build-prod unit-test test load-test e2e fmt lint clean setup

build:
	./scripts/build.sh

build-prod:
	PROFILE=release OPTIMIZE=true ./scripts/build.sh

unit-test:
	cargo test --workspace

test: unit-test

load-test:
	./scripts/load_test.sh

e2e:
	./scripts/run-e2e-tests.sh

fmt:
	cargo fmt --all

lint:
	cargo clippy --workspace --all-targets --all-features -- -D warnings -D nonstandard-style

setup:
	./scripts/setup.sh

clean:
	cargo clean

check: fmt lint unit-test
