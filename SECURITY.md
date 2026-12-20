# Security policy

Spooky is an offline record auditor. Please report a vulnerability through the
repository's private vulnerability-reporting channel rather than a public
issue.

Spooky intentionally has no network client, credential store, plugin loader,
automatic updater, telemetry, or command execution from input data. TSV fields
are treated as inert strings.

Release archives and `SHA256SUMS` are built by the repository's pinned GitHub
Actions workflow. Verify the checksum before running a downloaded binary.

