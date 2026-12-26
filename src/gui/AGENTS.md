# The graphical interface

`rml gui`: iced 0.14, feature `gui`, builds without `tui`. The mockups are in `rml-gui-templates`: `<page>.html`, `css/rml.css`.

## Structure

| File | What it is |
| --- | --- |
| `app.rs` | The state of the window and all that happens in it; does what pages ask for |
| `shell.rs` | The window around a page: bar, navigation, header, tray, dialogs, toasts |
| `launch.rs` | Whether `rml` without arguments was opened from a file manager, and the window then |
| `route.rs` | `Section` (navigation) and `Route` (what is shown) |
| `pages/` | One file per page. `mod.rs`: `Page`, `Header`, `Env` and the list `pages!` |
| `effect.rs` | `Do`: everything a page can ask the application for |
| `tasks.rs`, `games.rs` | The queue of changes; games that were started |
| `widgets/` | Components: functions of `Ui`. They know no page |
| `theme/` | `Ui` (colours `ui.c`, sizes `ui.size`, fonts, text helpers), theme files, derivation |
| `prefs.rs`, `images.rs`, `icons.rs`, `strings.rs` | `gui.json`; pictures; icons; names of all texts |
| `../shared/` | What the terminal interface uses too: library, child `rml`, versions, pictures, cleaning |

## Add a page

1. Copy the order of `pages/library.rs`: state, `Message`, loading, `impl Page`, drawing.
2. Enter it in `pages/mod.rs`: `mod name;` and a line in `pages!`, with its routes. A new kind of route goes into `route.rs`, with its section.
3. Texts go into the language files, with names in `strings.rs` (below).
4. Add its states to `tests/shots.rs` (ready, loading, empty, error), run `make gui-shots` and look at the pictures next to the mockup, dark and light, 1280x800 and 960x640. Behaviour goes into `tests/flow.rs`.

## Texts and languages

Texts are in `../../assets/langs/`: `part` → `name` → text, the same keys in every file. `strings.rs` names them, `lang.rs` reads them.

- Add a text to every file. Without places, add the name to `texts!` of its part. With places (`{name}`) write a function there that calls `lang::fill`.
- A text that depends on a number is an object of forms (`one`, `other` in English; `one`, `few`, `many` in Ukrainian and Russian) read with `lang::count`, which fills `{count}`.
- One key is a whole sentence: never glue one from translated pieces.
- `shared` is English for the terminal too: show its labels and values through `strings::shared`.
- Columns of labels must fit a label half as long again as the English one.

A language: its file, with its own name in `language.name`, a line in `DEFAULTS` of `src/langs.rs`, and its cases in `lang::form` and the tests there, if they are not those of English. `rml init` copies the files into `langs/` of the configuration directory, and the window offers what it finds there; texts a file lacks come from the program.

## Rules

- `view`, `header` and `dialog` only draw. `update` only changes the state of the page and returns an `Effect`. Neither reads files or waits: use `Do::Run(Task::future(…))` with `spawn_blocking`.
- `open` is called each time the user comes to the page. Keep the old data until the new is there. Number the requests, as `Library::asked`, so a late answer does not win.
- Pages do not use each other. Go elsewhere with `Do::Go(route)`; the route carries all the other page needs.
- Whatever changes files is a `Job` in the queue (`Do::Start`). `Job::files` for short work, `Job::online` for downloads: it reports through `Progress`, runs inside `progress.bytes.track(…)` and may be dropped at any `await`. Call `progress.whole(true)` around what must not be. The text of `Ok` becomes a toast, an empty one does not.
- After a job, `Page::changed` is called on the page shown; add to `Changed` what it can change.
- Ask with `Do::Confirm`; set `word` for what cannot be undone.
- Messages carry the thing they are about (`Arc<Row>`), never an index: the list may be new by then.
- Text from files, logs and the network goes through `shared::text::sanitize` (names) or `clean` (errors) before it is shown. Output of programs goes through `Masker`.
- No colour, size of text or space of your own if `Ui` has one. No texts outside of the language files, no emoji.
- Text that can be long is a `clamp`, a list of tiles is `tiles`, a menu is a `popup` with a `menu`.
- Tests use `Bench`, which has a directory of its own; nothing of the user is read, and no window is opened.

The loops over every pixel of the player model are in `crates/raster`, which is optimised in debug builds too. Pictures that take longer than a few milliseconds are drawn in the background, never in `view`.
