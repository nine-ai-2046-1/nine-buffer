## MODIFIED Requirements

### Requirement: Create post mutation
The system SHALL execute the `createPost` GraphQL mutation.

#### Scenario: Mutation is constructed with single image
- **WHEN** user provides text, channel, and one image URL
- **THEN** system sends mutation with `assets: [{ image: { url: "<url>" } }]`

#### Scenario: Mutation is constructed with multiple images
- **WHEN** user provides text, channel, and multiple image URLs
- **THEN** system sends mutation with `assets: [{ image: { url: "<url1>" } }, { image: { url: "<url2>" } }]`

#### Scenario: Mutation is constructed without images
- **WHEN** user provides text and channel but no image URLs
- **THEN** system sends mutation without `assets` field (text-only post)

### Requirement: Response transformation
The system SHALL transform API responses by adding a `success` field.

#### Scenario: Successful response
- **WHEN** API response contains `data.createPost.post`
- **THEN** system adds `"success": true` at top level of response JSON

#### Scenario: Error response
- **WHEN** API response contains `data.createPost.message`
- **THEN** system adds `"success": false` at top level of response JSON

#### Scenario: Network error
- **WHEN** HTTP request fails (network error, timeout, etc.)
- **THEN** system outputs JSON with `"success": false` and error message
