## Why

Need a CLI tool to create social media posts (images, text, video) via the Buffer.com GraphQL API. The tool should handle config management, channel resolution, and provide a clean JSON output interface for scripting and automation.

## What Changes

- New Rust binary `nine-buffer` with subcommand-based CLI
- `post` subcommand for creating image posts with text, image URL, and channel ID
- Automatic config file creation at `~/.config/nine-buffer/config.toml`
- Config-based default channel ID with CLI flag override
- GraphQL mutation to Buffer API with `shareNow` mode (immediate posting)
- Response transformation: inject `success: true/false` field into API response JSON
- Multi-line text support via literal newlines and `\n` escape sequences

## Capabilities

### New Capabilities

- `cli-parsing`: Clap-based CLI with `post` subcommand, `--text`, `--image`, `--channel` flags
- `config-management`: Auto-create TOML config file, load/validate settings
- `buffer-api-client`: GraphQL client for Buffer API with response transformation

### Modified Capabilities

<!-- None - this is a new project -->

## Impact

- New Rust project with dependencies: clap, reqwest, serde, serde_json, toml, dirs, anyhow
- Binary installed to PATH as `nine-buffer`
- Config directory created at `~/.config/nine-buffer/`
- Requires Buffer API key (user must obtain from https://publish.buffer.com/settings/api)
