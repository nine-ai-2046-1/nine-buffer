## Why

The CLI has no usage examples in help output and no README documentation. Users need guidance on common use cases (text-only, single image, multiple images) directly from `--help`, and comprehensive documentation in the repo.

## What Changes

- Add `after_help` with usage examples to `Post` subcommand in clap
- Create `README.md` in English with emoji
- Create `README-HK.md` in Cantonese with emoji
- Both READMEs cover: background, capabilities, usage examples, project structure, config file

## Capabilities

### New Capabilities

- `cli-help-examples`: Usage examples in CLI help output
- `documentation`: README.md and README-HK.md

### Modified Capabilities

- `cli-parsing`: Help text includes usage examples

## Impact

- `src/cli.rs`: Add `after_help` attribute to `Post` subcommand
- `README.md`: New file
- `README-HK.md`: New file
