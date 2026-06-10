## ADDED Requirements

### Requirement: CLI binary name
The system SHALL produce a binary named `nine-buffer`.

#### Scenario: Binary is installed
- **WHEN** user runs `nine-buffer --help`
- **THEN** system displays help text with available subcommands

### Requirement: Post subcommand
The system SHALL provide a `post` subcommand for creating social media posts.

#### Scenario: Post subcommand exists
- **WHEN** user runs `nine-buffer post --help`
- **THEN** system displays help text with post-specific flags

### Requirement: Text flag
The system SHALL accept a `--text` flag with a string value for post content.

#### Scenario: Text flag is provided
- **WHEN** user runs `nine-buffer post --text "Hello World" --image "https://example.com/img.jpg"`
- **THEN** system processes the text value

#### Scenario: Text flag is missing
- **WHEN** user runs `nine-buffer post --image "https://example.com/img.jpg"`
- **THEN** system displays error indicating --text is required

### Requirement: Image flag
The system SHALL accept an `--image` flag with a URL string value.

#### Scenario: Image flag is provided
- **WHEN** user runs `nine-buffer post --text "Hello" --image "https://example.com/img.jpg"`
- **THEN** system processes the image URL

#### Scenario: Image flag is missing
- **WHEN** user runs `nine-buffer post --text "Hello"`
- **THEN** system displays error indicating --image is required

### Requirement: Channel flag
The system SHALL accept an optional `--channel` flag with a channel ID string value.

#### Scenario: Channel flag is provided
- **WHEN** user runs `nine-buffer post --text "Hello" --image "https://example.com/img.jpg" --channel "abc123"`
- **THEN** system uses the provided channel ID

#### Scenario: Channel flag is not provided
- **WHEN** user runs `nine-buffer post --text "Hello" --image "https://example.com/img.jpg"`
- **THEN** system falls back to config default channel ID

### Requirement: Multi-line text support
The system SHALL support multi-line text in the --text flag.

#### Scenario: Literal newline in shell
- **WHEN** user provides text with actual newline characters
- **THEN** system preserves the newlines in the post content

#### Scenario: Escape sequence newline
- **WHEN** user provides text with literal `\n` characters
- **THEN** system converts `\n` to actual newline characters

### Requirement: JSON output
The system SHALL output results as JSON to stdout.

#### Scenario: Successful post
- **WHEN** API returns a successful response
- **THEN** system outputs JSON with `"success": true` and the API response data

#### Scenario: Failed post
- **WHEN** API returns an error response
- **THEN** system outputs JSON with `"success": false` and the error details
