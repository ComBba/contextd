.PHONY: build install test clean release

build:
	cargo build --release

install: build
	cargo install --path .
	@echo "✅ contextd installed!"
	@echo "   Add to your .zshrc:"
	@echo "   source $(PWD)/shell/contextd.zsh"

test:
	cargo test

clean:
	cargo clean

release:
	cargo build --release
	@echo "Binary location: target/release/contextd"

dev:
	cargo run -- $(ARGS)
