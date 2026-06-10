## MODIFIED Requirements

### Requirement: Image flag
The system SHALL accept an optional `--image` flag that can be specified multiple times with URL string values.

#### Scenario: Single image flag is provided
- **WHEN** user runs `nine-buffer post --text "Hello" --image "https://example.com/img.jpg"`
- **THEN** system processes the single image URL

#### Scenario: Multiple image flags are provided
- **WHEN** user runs `nine-buffer post --text "Hello" --image "https://example.com/img1.jpg" --image "https://example.com/img2.jpg"`
- **THEN** system processes all image URLs

#### Scenario: Image flag is not provided
- **WHEN** user runs `nine-buffer post --text "Hello"`
- **THEN** system creates a text-only post without images
