---
name: gui-feature
description: Use when adding, changing or removing a command, argument or feature of rml, to bring it into the window, `rml gui`.
---

# Bringing a feature into the window

The Commands page builds its forms from the clap definitions, so a new command appears there by itself. That is the minimum, not the goal: check each step. How the code is laid out, how a page is added and the rules for it are in `src/gui/AGENTS.md`: read it first.

1. **Form** (`src/gui/pages/commands.rs`). Every argument has a clear `help`. Check that a command which deletes or overwrites asks first, that one which asks questions opens in a terminal (`src/gui/terminal.rs`), and that secrets are neither shown nor passed as arguments.
2. **Page.** Something used often, or belonging to what a page lists, gets a button or an entry in the menu there. A new kind of thing gets its own tab or page. Compare with the mockups in `../rml-gui-templates`, if they are there.
3. **Where it leads.** A button that opens another page carries in its `Route` all that is known already: the instance or server, the kind of content.
4. **Result.** Work that takes time shows its progress where it was started, and afterwards the page shows the new state: no "Install" for what is installed.
5. **Files and folders.** Paths are chosen with the picker (`src/gui/pick.rs`), not only typed. What lies on the disk has "Open folder" and "Copy path" (`src/gui/widgets/path.rs`).
6. **Settings.** A new setting of rml belongs on the Settings page, one of the window in `prefs.rs` and on Appearance.
7. **Texts** are in `assets/langs/`, in every language there, never in the code.
8. **Shared code.** What `rml tui` needs too and draws nothing goes into `src/shared/`. Launcher logic goes into `rmlib`.
9. **Tests** in `src/gui/tests/`: behaviour, and a picture of each new state (`make gui-shots`, look at them).
10. **Docs:** `docs/pages/commands/gui.md`.

Check with `make quick T=<part>`.
