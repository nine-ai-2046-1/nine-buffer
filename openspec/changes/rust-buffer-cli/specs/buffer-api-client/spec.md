## ADDED Requirements

### Requirement: GraphQL endpoint
The system SHALL send requests to `https://api.buffer.com` using POST method.

#### Scenario: API endpoint is called
- **WHEN** system makes an API request
- **THEN** request is sent to `https://api.buffer.com` with Content-Type: application/json

### Requirement: Authentication
The system SHALL authenticate using Bearer token in Authorization header.

#### Scenario: API key is sent
- **WHEN** system makes an API request
- **THEN** request includes `Authorization: Bearer <api_key>` header

### Requirement: Create post mutation
The system SHALL execute the `createPost` GraphQL mutation.

#### Scenario: Mutation is constructed
- **WHEN** user provides text, channel, and image URL
- **THEN** system sends mutation with `schedulingType: "automatic"` and `mode: "shareNow"`

#### Scenario: Assets array is constructed
- **WHEN** user provides an image URL
- **THEN** system includes `assets: [{ image: { url: "<url>" } }]` in mutation input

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

### Requirement: JSON output format
The system SHALL output the transformed response as pretty-printed JSON to stdout.

#### Scenario: Output is valid JSON
- **WHEN** API call completes (success or failure)
- **THEN** system prints pretty-printed JSON to stdout

### Requirement: ShareNow mode
The system SHALL always use `mode: "shareNow"` for immediate posting.

#### Scenario: Posts are immediate
- **WHEN** user creates a post
- **THEN** post is published immediately (not queued)

### Requirement: Automatic scheduling type
The system SHALL always use `schedulingType: "automatic"`.

#### Scenario: Scheduling type is set
- **WHEN** user creates a post
- **THEN** mutation includes `schedulingType: "automatic"`
