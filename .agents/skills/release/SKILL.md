---
name: release
description: Use when preparing or changing the rml or rmlib release process and artifacts.
---

# Release workflow

1. Read `.github/workflows/release.yml` and `.github/workflows/ci.yml`. The release workflow builds Linux and Windows artifacts; CI runs broader checks. Reproduce both before a release.
2. Confirm `Cargo.toml` version and tag agree. The required tag format is `v<RML_VERSION>-<RMLIB_VERSION>-<MUSUTILS_VERSION>`. Verify matching dependency tags exist: `rmlib` uses `v<RMLIB_VERSION>-<MUSUTILS_VERSION>` and `musutils` uses `v<MUSUTILS_VERSION>`; the release workflow checks out those exact refs.
3. Run the release builds locally from the `rml` root:
   - `make dist-linux`; confirm `rml-cli`, `rml-tui`, `rml-gui` and `rml-all` in `dist/`, and that each has the commands it should (`tui`, `gui`).
   - `make dist-windows` for the same as `.exe`; install the `x86_64-pc-windows-gnu` Rust target and MinGW first.
   With a target directory set elsewhere add `TARGET=<directory>`.
   These are release workflow steps, separate from CI checks.
4. Reproduce CI checks with `make check-ci`, `make check-windows`, and `mkdocs build --strict`. The Windows check also requires the Windows Rust target and MinGW. Install docs dependencies from `req.txt` if needed.
5. The release attaches four binaries for each platform: `rml-cli` (the default features), `rml-tui`, `rml-gui` and `rml-all`, for Windows with `.exe`. The list is in `release.yml` and in the `variants` of the `Makefile`. For workflow changes, verify tag parsing, dependency refs, both build commands, and artifact paths. Check release templates where applicable.
6. Do not push tags or publish unless explicitly requested. In the release summary, list commands run and separate CI checks from release artifact builds.
