build:
	cargo build --release

test:
	cargo test --lib --bins --tests

format-dry:
	@cargo fmt --check

format:
	@cargo fmt

lint-dry:
	@cargo clippy

lint:
	@cargo clippy --fix --allow-dirty

doc:
	@cargo doc --no-deps

clean:
	@rm -rf ./target/
