.PHONY: build test check clean help

help:
	@echo "Aperture-MCP Makefile Commands:"
	@echo "  build     - Build the Rust release binary"
	@echo "  check     - Run cargo check syntax verification"
	@echo "  test      - Execute E2E JSON-RPC interception and policy blocking test"
	@echo "  clean     - Clean the Rust build artifacts"

build:
	cargo build --release

check:
	cargo check

test:
	@chmod +x tests/verify_mcp.sh
	./tests/verify_mcp.sh

clean:
	cargo clean
