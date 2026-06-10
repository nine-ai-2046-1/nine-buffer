## 1. Project Setup

- [x] 1.1 Initialize Rust project with `cargo init`
- [x] 1.2 Add dependencies to Cargo.toml: clap, reqwest, serde, serde_json, toml, dirs, anyhow
- [x] 1.3 Set binary name to `nine-buffer` in Cargo.toml

## 2. CLI Structure

- [x] 2.1 Create `src/cli.rs` with clap derive structs
- [x] 2.2 Define `Cli` struct with `Commands` enum containing `Post` variant
- [x] 2.3 Define `PostArgs` struct with `--text`, `--image`, `--channel` flags
- [x] 2.4 Add `--text` and `--image` as required, `--channel` as optional

## 3. Config Management

- [x] 3.1 Create `src/config.rs` with `Config` struct and serde derives
- [x] 3.2 Implement config path resolution: `~/.config/nine-buffer/config.toml`
- [x] 3.3 Implement `load_or_create()` function that auto-creates missing config
- [x] 3.4 Implement default config with empty `api_key` and `channel_id`
- [x] 3.5 Add channel resolution logic: CLI flag > config > error

## 4. Buffer API Client

- [x] 4.1 Create `src/api.rs` with GraphQL mutation template
- [x] 4.2 Implement `create_post()` async function with reqwest
- [x] 4.3 Add Bearer token authentication header
- [x] 4.4 Set `schedulingType: "automatic"` and `mode: "shareNow"` in mutation
- [x] 4.5 Construct assets array with image URL
- [x] 4.6 Implement response transformation: detect success/error, add `success` field

## 5. Main Integration

- [x] 5.1 Create `src/main.rs` entry point with async runtime
- [x] 5.2 Wire up CLI parsing, config loading, and API call
- [x] 5.3 Implement text processing: convert literal `\n` to actual newlines
- [x] 5.4 Handle all error cases as JSON output with `success: false`
- [x] 5.5 Output pretty-printed JSON to stdout

## 6. Testing & Polish

- [x] 6.1 Test binary builds successfully with `cargo build`
- [x] 6.2 Test help output with `nine-buffer --help` and `nine-buffer post --help`
- [x] 6.3 Test config auto-creation on first run
- [x] 6.4 Test with valid Buffer API key and channel
- [x] 6.5 Test error cases: missing api_key, missing channel, invalid image URL
