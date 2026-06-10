## Why

The CLI currently requires both `--text` and `--image` for every post. Users need the ability to create text-only posts (no image) and posts with multiple images. This extends the CLI to support common posting patterns.

## What Changes

- Make `--image` optional instead of required (text-only posts)
- Allow `--image` to be specified multiple times (multiple images)
- Update API client to handle optional and multiple assets
- Update CLI help text to reflect new behavior

## Capabilities

### New Capabilities

- None

### Modified Capabilities

- `cli-parsing`: `--image` becomes optional and repeatable
- `buffer-api-client`: Assets array becomes optional, supports multiple images

## Impact

- `src/cli.rs`: Change `--image` from `String` to `Vec<String>`, make optional
- `src/api.rs`: Update `create_post()` to accept optional image URLs vector
- `src/main.rs`: Update command handling for new args
