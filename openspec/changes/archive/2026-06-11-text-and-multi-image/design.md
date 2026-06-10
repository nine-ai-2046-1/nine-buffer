## Context

Current CLI requires both `--text` and `--image` (single) for every post. Users need text-only posts and multiple image posts.

Current state:
- `--image` is `String` (required)
- `create_post()` takes single `image_url: &str`
- Assets array always has one image

## Goals / Non-Goals

**Goals:**
- Allow text-only posts (no `--image` flag)
- Allow multiple images via repeated `--image` flags
- Maintain backward compatibility (single `--image` still works)

**Non-Goals:**
- Video support (future change)
- Document/link assets (future change)

## Decisions

### Make `--image` optional and repeatable

**Choice**: Change from `String` to `Vec<String>`, mark as optional

**Why**: Clap naturally handles repeated flags as a Vec. Empty vec = no images (text-only). This is the standard pattern for optional repeated flags.

**Usage:**
```bash
# Text-only
nine-buffer post --text "Hello"

# Single image
nine-buffer post --text "Hello" --image "url1"

# Multiple images
nine-buffer post --text "Hello" --image "url1" --image "url2"
```

### API function signature

**Choice**: Change `image_url: &str` to `image_urls: &[String]`

**Why**: Slice accepts both single item and multiple items. Empty slice = no assets in mutation.

### Conditional assets in mutation

**Choice**: Only include `assets` field if image_urls is non-empty

**Why**: Buffer API likely doesn't accept empty assets array. Text-only posts should omit the field entirely.

## Risks / Trade-offs

**[Backward compatibility]** → Existing scripts using `--image` continue to work unchanged. No breaking changes.

**[API validation]** → Buffer API might reject posts with no assets and no text. Mitigation: `--text` remains required, so at minimum text is always present.

## Migration Plan

N/A - additive change, no migration needed.

## Open Questions

- Should we validate that at least one of `--text` or `--image` is provided? (Currently `--text` is required, so this is already covered)
