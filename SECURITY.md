# Security Policy

## Reporting a vulnerability

Please report security vulnerabilities **privately** through GitHub Security Advisories for this repository (the **Security** tab → **Report a vulnerability**). Do not open a public issue, discussion or pull request for an unfixed vulnerability.

Include what you can of:

- the Fettle version (`fettle-app --version` or `fettle --version`) and operating system;
- the input file or a minimal reproducer, if it is safe to share (attach privately);
- a description of the impact and the steps to reproduce.

We aim to acknowledge reports within a few days and to agree a disclosure timeline with the reporter. Once a fix is released, we will credit reporters who wish to be named.

## Supported versions

Fettle is pre-1.0 development software. Security fixes are applied to the current main branch and included in the next release; older development snapshots are not maintained.

## Scope

In scope:

- memory-safety, denial-of-service or code-execution issues in the STL/OBJ/PLY/3MF/`.fettle` parsers, the repair pipeline, the boolean/modeling operations, the CLI, or the desktop app;
- path-traversal or unintended file writes when importing/exporting models or projects;
- vulnerabilities in the packaging/release scripts shipped in this repository.

Out of scope:

- crashes or hangs that require a malformed file larger than the documented parser limits, without a security impact beyond the affected process;
- issues in third-party GUI/graphics drivers, compositors, or toolchains;
- social engineering or physical access;
- reports about missing hardening features with no demonstrated impact (please open a normal feature request instead).

## Data collection and privacy

Fettle has **no telemetry, analytics, crash-reporting uploads, or network calls** in the application or CLI. The app does not collect or transmit models, file names, usage data or personal information. Preferences and recent-file lists are stored locally in `~/.config/fettle/` and can be deleted at any time. Beta feedback is voluntary via GitHub issue forms; only what you choose to paste or attach is shared.

## Safe handling of untrusted models

Fettle parses untrusted files in-process. Parser limits bound allocation and triangle counts, and fuzzing is part of CI, but you should still treat unknown models as untrusted input: run the CLI or app with your normal user privileges (not as root/administrator), keep backups of original files, and prefer opening files from sources you trust.
