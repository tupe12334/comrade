# Changelog

All notable changes to this project are listed here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.3.0](https://github.com/tupe12334/comrade/compare/v0.2.0...v0.3.0) (2026-12-24)


### Features

* **hook:** check a polyhook event from another hook binary ([#33](https://github.com/tupe12334/comrade/issues/33)) ([cafb53a](https://github.com/tupe12334/comrade/commit/cafb53affb29f62d02d27c5a1df5571f51ad298e))

## [0.2.0](https://github.com/tupe12334/comrade/compare/v0.1.0...v0.2.0) (2026-12-01)


### Features

* add cargo-deny dependency check to CI ([#13](https://github.com/tupe12334/comrade/issues/13)) ([1ba06b4](https://github.com/tupe12334/comrade/commit/1ba06b47f2d89adad61c57cdb1ce7ab4ea50357e))
* add release-please changelog and PR title check ([#14](https://github.com/tupe12334/comrade/issues/14)) ([eb3d2a2](https://github.com/tupe12334/comrade/commit/eb3d2a25d3567ad3b252e035533c9217ba21f313))
* allow edits outside any git repository (outside_repo) ([#19](https://github.com/tupe12334/comrade/issues/19)) ([194f4b8](https://github.com/tupe12334/comrade/commit/194f4b8ec422a32f7d8fda71dee0598e78c49849))
* let every model write .sh and .py files by default ([#27](https://github.com/tupe12334/comrade/issues/27)) ([eca4f95](https://github.com/tupe12334/comrade/commit/eca4f9563a4e8bfd533d90ae3a8cec282351c178))


### Bug Fixes

* **hook:** detect cp/mv -t and sed --expression= writes ([#22](https://github.com/tupe12334/comrade/issues/22)) ([ca247d1](https://github.com/tupe12334/comrade/commit/ca247d1d3cc400110c8ed892a0b806ae4d997156))
* **hook:** drop backslash-newline in the fallback shell scan ([#26](https://github.com/tupe12334/comrade/issues/26)) ([e910156](https://github.com/tupe12334/comrade/commit/e910156777baf68d9e88f82923c51950ff8e4f01))

## [Unreleased]

## [0.1.0] - 2026-11-07

### Changed

- Renamed from modelgate.
- Hook input and output now go through the `polyhook` crate. comrade supports every agent that polyhook supports.
- `comrade hook` works without an agent name. `comrade hook claude` still works.
- `comrade install claude` writes `comrade hook`. Existing `comrade hook claude` entries still work.
- `comrade install <agent>` prints the hook event and docs link for each polyhook agent. `--write` still edits Claude Code settings only.
- The `COMRADE_MODEL` override applies to every agent.
- Edit tools from other agents (`write_file`, `edit_file`) and Bash writes are checked the same way as Claude Code calls.

### Removed

- The Claude Code input and output modules. polyhook replaces them.
- The `AgentIntegration` trait.

### Added

- Supported agents section in the README, listing the agents that polyhook supports.
- Config layers: built-in defaults, `config.toml`, `config.local.toml`, and `.comrade.toml`.
- Rules with glob file patterns and model patterns (substring or glob, case-insensitive).
- Commands: `init`, `check`, `explain`, `install claude`, and `hook claude`.
- Claude Code `PreToolUse` hook for `Edit`, `Write`, `MultiEdit`, `NotebookEdit`, and simple Bash file writes.
- Model detection from the session transcript and from subagent transcripts.
- `on_error` and `unknown_model` policies.

### Fixed

- Subagent model falls back to `agent-<agent_id>.meta.json` when the subagent transcript is not flushed yet.
