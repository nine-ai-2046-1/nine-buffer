## Context

Fresh Rust project for a CLI tool that posts to Buffer.com's GraphQL API. No existing codebase. The tool needs to handle config management, CLI argument parsing, and API communication.

## Goals / Non-Goals

**Goals:**
- Simple, single-binary CLI for posting images via Buffer API
- Automatic config file creation with sensible defaults
- Clean JSON output for scripting
- Extensible architecture for future subcommands (text-only, video, scheduling)

**Non-Goals:**
- Interactive mode or TUI
- Multi-account support (single config only)
- Batch posting or scheduling management
- Image upload/hosting (URLs only, user must provide public URLs)

## Decisions

### CLI Framework: clap with derive macros

**Choice**: clap v4 with derive API

**Why**: Industry standard for Rust CLIs. Derive macros reduce boilerplate. Built-in help generation, argument validation, and shell completion support.

**Alternatives considered**:
- `structopt`: Deprecated, merged into clap
- `argh`: Less featureful, smaller community
- Manual parsing: Too much work for no benefit

### HTTP Client: reqwest

**Choice**: reqwest v0.12 with `json` feature

**Why**: Most popular async HTTP client in Rust. Handles JSON serialization/deserialization naturally with serde. Maintained by the hyper/tokio ecosystem.

**Alternatives considered**:
- `ureq`: Synchronous only, would need blocking runtime
- `surf`: Less mature, smaller ecosystem

### Config Format: TOML

**Choice**: TOML with flat structure

**Why**: Human-readable, standard for Rust config files (Cargo.toml). Simple key-value for our use case. No nested sections needed.

**Alternatives considered**:
- JSON: Less readable for hand-editing
- YAML: Security concerns with complex parsing
- YAML: Security concerns with complex parsing

### Config Location: XDG-style path

**Choice**: `~/.config/nine-buffer/config.toml`

**Why**: Follows XDG Base Directory specification. Standard on Linux, acceptable on macOS. Uses `dirs` crate for cross-platform home directory detection.

**Alternatives considered**:
- `~/.nine-buffer/config`: Non-standard
- `~/.nine-buffer.toml`: Pollutes home directory

### Error Output: JSON to stdout

**Choice**: All output (success and error) as JSON to stdout

**Why**: Consistent format for scripting. No mixed stdout/stderr. Tools like `jq` can process both success and error cases uniformly.

**Alternatives considered**:
- Human-readable errors to stderr: Breaks scriptability
- Colored output: Adds dependency, not universal

### GraphQL Variables: Proper variable binding

**Choice**: Use GraphQL variables instead of string interpolation

**Why**: Avoids injection issues. Cleaner code. Standard GraphQL practice.

**Alternatives considered**:
- String replacement: Vulnerable to injection
- Template literals: Error-prone

## Risks / Trade-offs

**[Rate limits]** → Buffer has API rate limits. Mitigation: CLI is single-post, unlikely to hit limits. Document rate limit behavior.

**[Image URL accessibility]** → Buffer requires publicly accessible URLs. Mitigation: Can't validate client-side. API returns clear error message.

**[Shell escaping]** → Multi-line text with special characters needs proper quoting. Mitigation: Document usage examples. Support `\n` escape sequences.

**[API changes]** → Buffer API might change. Mitigation: GraphQL is more stable than REST. Pin API version if available.

## Migration Plan

N/A - new project, no migration needed.

## Open Questions

- Should we support `.env` file for API key in addition to TOML?
- Should we add `--verbose` flag for debugging API calls?
- Should we support `BUFFER_API_KEY` environment variable as config override?
