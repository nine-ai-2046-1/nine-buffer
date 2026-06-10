## ADDED Requirements

### Requirement: Config file location
The system SHALL use `~/.config/nine-buffer/config.toml` as the config file path.

#### Scenario: Config directory does not exist
- **WHEN** `~/.config/nine-buffer/` directory does not exist
- **THEN** system creates the directory recursively

#### Scenario: Config file does not exist
- **WHEN** `~/.config/nine-buffer/config.toml` does not exist
- **THEN** system creates the file with default values

### Requirement: Config file format
The system SHALL use TOML format with flat key-value structure.

#### Scenario: Config file structure
- **WHEN** config file is created
- **THEN** file contains `api_key = ""` and `channel_id = ""`

### Requirement: API key validation
The system SHALL validate that api_key is non-empty before making API calls.

#### Scenario: API key is empty
- **WHEN** config file has `api_key = ""`
- **THEN** system outputs JSON with `"success": false` and error message about missing api_key

#### Scenario: API key is present
- **WHEN** config file has `api_key = "some_key"`
- **THEN** system uses the key for API authentication

### Requirement: Default channel resolution
The system SHALL resolve channel ID using CLI flag precedence over config.

#### Scenario: CLI channel flag provided
- **WHEN** `--channel` flag is provided with a value
- **THEN** system uses the CLI value regardless of config

#### Scenario: CLI channel flag missing, config has value
- **WHEN** `--channel` flag is not provided AND config has `channel_id = "abc123"`
- **THEN** system uses the config value

#### Scenario: CLI channel flag missing, config empty
- **WHEN** `--channel` flag is not provided AND config has `channel_id = ""`
- **THEN** system outputs JSON with `"success": false` and error message about missing channel

### Requirement: Config auto-creation
The system SHALL automatically create config file on first run if missing.

#### Scenario: First run
- **WHEN** user runs `nine-buffer post` for the first time
- **THEN** system creates `~/.config/nine-buffer/config.toml` with empty defaults
- **THEN** system outputs JSON with `"success": false` and error about missing api_key

#### Scenario: Config exists
- **WHEN** config file already exists
- **THEN** system reads existing config without modification
