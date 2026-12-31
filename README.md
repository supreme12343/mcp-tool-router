# 13-mcp-tool-router

Original, std-only Rust demo inspired by MCP-style tool categories. **Not MCP-compliant** — the JSON-ish trace envelope is invented for this exercise; no protocol implementation is copied. Offline, no crates, no API keys.

A tool registry (calculator, unit convert, text stats, date diff) is scored against a natural-language request (keyword + shape heuristics); the best tool executes and a trace shows scores, call, and result.

## Run

```sh
cargo run                                  # built-in demo requests
cargo run -- "convert 10 km to miles"
cargo run -- "calculate (12 + 3) * 4"
cargo run -- "days between 2026-12-31 and 2027-01-15"
cargo test
```

Example output:

```
request: convert 10 km to miles
trace:   scores unit_convert=11 calculator=0 text_stats=0 date_diff=0
result:  {"tool":"unit_convert","ok":true,"output":"10 -> 6.2137 mi"}
```

## License

AGPL-3.0-only. See [../LICENSE](../LICENSE).
