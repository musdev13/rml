# Agent instructions

- `rml` is the CLI layer over `../rmlib`; command definitions and handlers live under `src/cli/`, the full-screen interface (feature `tui`) under `src/tui/`, the window (feature `gui`; neither is in `default`) under `src/gui/` with its own `AGENTS.md`. What both interfaces need and draws nothing is in `src/shared/`.
- Feature flags mostly forward to `rmlib`; inspect `Cargo.toml` before changing command availability or behavior.
- For a task, start with the relevant command module and nearby tests. Use `rg` for symbol searches; skip `target/`, `dist/`, and generated docs.
- Keep command names, arguments, defaults, and output stable unless the task requires a change. Consider both local path dependencies (`../rmlib`, `../musutils`).
- **`rml tui` and `rml gui` can do everything the CLI can.** A new or changed command, argument or feature is not finished until it works in all three: follow `.agents/skills/tui-feature/SKILL.md` for the terminal and `.agents/skills/gui-feature/SKILL.md` for the window. If one of them needs nothing beyond the generated form, say so in your report.
- Neither `tui` nor `gui` is in the default build, so a plain `cargo check` or `cargo test` does not see them: use `--all-features`. A release has four binaries for each platform: `rml-cli`, `rml-tui`, `rml-gui` and `rml-all`.
- After an edit run only `make quick T=<part>` for what changed; it builds all features unless `F` says otherwise. Do not rerun checks that passed if the code has not changed since; on failure, fix and rerun only what failed. Run `make check` once, at the end of the whole update or before a release; the full feature matrix is CI's job.
- Release workflow details are in `.github/workflows/release.yml`; use `.agents/skills/release/SKILL.md` for release tasks.
