build: format
	cargo build --release

test: format
	cargo test -- --nocapture

format:
	@cargo fmt

lint:
	@cargo clippy

clean:
	@rm -rf ./target/
