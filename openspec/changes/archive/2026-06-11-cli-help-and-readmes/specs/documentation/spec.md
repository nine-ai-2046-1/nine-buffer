## ADDED Requirements

### Requirement: English README
The system SHALL provide a `README.md` file in English with emoji.

#### Scenario: README exists
- **WHEN** user views the repository root
- **THEN** `README.md` exists with project documentation

#### Scenario: README contains usage examples
- **WHEN** user reads README.md
- **THEN** file includes all 3 usage examples with CLI commands

#### Scenario: README contains config section
- **WHEN** user reads README.md
- **THEN** file documents the config file location and format

#### Scenario: README contains project structure
- **WHEN** user reads README.md
- **THEN** file includes project directory structure

### Requirement: Cantonese README
The system SHALL provide a `README-HK.md` file in Cantonese with emoji.

#### Scenario: README-HK exists
- **WHEN** user views the repository root
- **THEN** `README-HK.md` exists with project documentation in Cantonese

#### Scenario: README-HK content matches README
- **WHEN** user reads both READMEs
- **THEN** README-HK covers same sections as README.md
