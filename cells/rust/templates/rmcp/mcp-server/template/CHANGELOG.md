# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-09

### Added

- rmcp MCP server over stdio, modern protocol era only (2026-07-28).
- `ping` tool (liveness/echo) and `word_count` tool (exact char,
  byte, line, and word counts for text up to 64 KiB).
- Protocol smoke test driving the server with the real rmcp client
  over an in-process duplex transport.
- `server.json` registry record and `.well-known/agent-card.json`
  capability manifest.
