# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-09

### Added

- rmcp MCP server over stdio (modern era 2026-07-28 only), fronted
  by the era guard with `resources/list` forwarded and
  `resources/read` shape-validated.
- MCP Apps dashboard (SEP-1865): `io.modelcontextprotocol/ui`
  advertised with the Apps HTML MIME type; one `ui://` dashboard
  resource rendered at read time from the live data document;
  `dashboard_data` tool linked via `_meta.ui.resourceUri` and
  returning byte-identical text with or without the extension.
