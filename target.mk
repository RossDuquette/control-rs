build:
	cargo build --release

test:
	cargo test -- --nocapture

format-dry:
	@cargo fmt --check

format:
	@cargo fmt

lint-dry:
	@cargo clippy

lint:
	@cargo clippy --fix --allow-dirty

clean:
	@rm -rf ./target/
