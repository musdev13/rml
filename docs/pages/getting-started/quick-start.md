# Quick start

## In a window

With `rml-gui` or `rml-all` from the [releases](installation.md#releases), open the file with a double click, or run:

```sh
rml gui
```

Add an account on **Accounts**, then make an instance with **New instance** on **Library**, or take a modpack from **Modrinth**. **Play** installs what is missing and starts the game. See [gui](../commands/gui.md), and [tui](../commands/tui.md) for the same in a terminal.

## With commands

An **instance** is a separate game directory with its own version, mod loader and settings. Two commands are enough:

```sh
rml instance create fun --version 1.21.1 --fabric -u Alex
rml run fun
```

`rml run` installs the game, the loader and Java when they are missing, then starts the game. Later launches need no network.

From a Modrinth modpack:

```sh
rml instance install pack.mrpack --name fun
rml run fun
```

With a Microsoft account, sign in once and name the saved profile:

```sh
rml login ms login --save
rml instance edit fun --profile <NAME>
```

See [instance](../commands/instance.md) and [run](../commands/run.md).
