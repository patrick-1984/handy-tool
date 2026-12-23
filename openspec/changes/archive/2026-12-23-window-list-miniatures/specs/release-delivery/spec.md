## ADDED Requirements

### Requirement: A release can renew the Windows program alone

A release whose notes hold the line `<!-- build: windows -->` SHALL build, sign and offer the Windows installer only, and SHALL keep the download links of the other systems working.

#### Scenario: Release for Windows alone: one installer is built

<!-- rule: N-008 -->

- **WHEN** a release is published whose notes hold the line `<!-- build: windows -->`
- **THEN** Only the Windows installer is built, and it is signed, checked and approved like in every release. Without exactly that line every system is built.
- **NEVER** A release leaves out a system because its notes mention Windows in another way.

#### Scenario: Release for Windows alone: the other systems keep their packages

<!-- rule: N-009 -->

- **WHEN** a release for Windows alone is made
- **THEN** The macOS and Linux packages of the release before are attached to it unchanged, under their names without a version. Their checksums are compared when they are fetched and again on the server.
- **NEVER** The release becomes Latest while a download link of the README for macOS or Linux leads nowhere.
