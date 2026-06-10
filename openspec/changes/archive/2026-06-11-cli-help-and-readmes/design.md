## Context

CLI has minimal help output. No README files exist. Users need usage examples and documentation.

## Goals / Non-Goals

**Goals:**
- Show 3 usage examples in `nine-buffer post --help`
- Create comprehensive README.md (English)
- Create comprehensive README-HK.md (Cantonese)

**Non-Goals:**
- Internationalization framework
- Auto-generated docs
- Man pages

## Decisions

### Clap after_help attribute

**Choice**: Use `#[command(after_help = "...")]` on `PostArgs`

**Why**: Clap's native way to add usage examples after the auto-generated help. No extra dependencies.

**Alternatives considered**:
- Custom help template: More complex, harder to maintain
- Separate `--examples` flag: Extra cognitive load for users

### README structure

Both READMEs share same structure:
1. Title + badges
2. What is this / background
3. Features / what it can do
4. Installation
5. Configuration
6. Usage examples (all 3 use cases)
7. Project structure
8. License

### README-HK translation

**Choice**: Natural Cantonese, not formal written Chinese

**Why**: Target audience is Hong Kong developers. Cantonese feels more natural for local devs.

## Risks / Trade-offs

**[README drift]** → READMEs may become outdated as features change. Mitigation: Keep examples minimal and tied to CLI flags.

**[Translation accuracy]** → Cantonese translation may have nuances. Mitigation: Use clear, simple language.

## Migration Plan

N/A - documentation only.

## Open Questions

- Should we include API key setup instructions in README?
