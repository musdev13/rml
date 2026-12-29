# The menu inside the game

rml can add a menu to the game: a short tap of Right Shift opens it. It has recipes, the inventory, items, files and configs. It is new, so it is
**off unless you turn it on**. rml carries it; no JDK and no download are needed.

```sh
rml menu enable              # all games
rml menu hotkey f8           # another key
rml menu opengl true         # see below
rml menu show [--json]
rml menu disable
rml menu unset hotkey        # a default again: enabled, hotkey or opengl
```

For one instance, and for one launch:

```sh
rml instance edit fun --menu true --menu-hotkey insert --menu-opengl true
rml instance edit fun --unset menu,menu-hotkey,menu-opengl
rml run --instance-name fun --menu
rml run 1.20.4 --no-menu
```

A launch flag wins over the instance (`"menu"` in its `rml.json`), which wins over `rml menu` (`menu.json` in the
configuration directory). In `rml tui` and `rml gui` the same is on the Settings screen and in the settings of an
instance.

Keys: `rshift` (default), `rctrl`, `ralt`, `insert`, `home`, `end`, `pageup`, `pagedown`, `f6` to `f10`. An unknown
name written into a file by hand is reported and Right Shift used. The key cannot be changed inside the menu.

## OpenGL

The menu is drawn with OpenGL. Versions that start with Vulkan cannot show it. `opengl` **changes the game's own
setting**: when such a game is started with the menu, `preferredGraphicsBackend:"opengl"` is written into its
`options.txt`; the other lines are kept. Turning the option off does not put the old value back: change it in the
video settings of the game.

## When the menu is left out

The game starts without it, with a warning, when Java is older than 8 (or its version cannot be told), the path of the
libraries directory contains `=`, or the JAR cannot be written to `libs/rml-ingame.jar`.
