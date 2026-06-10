## ADDED Requirements

### Requirement: Post command usage examples
The system SHALL display usage examples in the `post` subcommand help output.

#### Scenario: Help shows text-only example
- **WHEN** user runs `nine-buffer post --help`
- **THEN** help output includes example: `nine-buffer post --text "Hello World"`

#### Scenario: Help shows single image example
- **WHEN** user runs `nine-buffer post --help`
- **THEN** help output includes example: `nine-buffer post --text "Hello" --image "https://example.com/img.jpg"`

#### Scenario: Help shows multiple images example
- **WHEN** user runs `nine-buffer post --help`
- **THEN** help output includes example: `nine-buffer post --text "Hello" --image "url1" --image "url2"`

#### Scenario: Help shows channel override example
- **WHEN** user runs `nine-buffer post --help`
- **THEN** help output includes example with `--channel` flag
