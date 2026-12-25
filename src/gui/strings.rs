//! Every word of the interface, in one place.

use crate::shared::size;

pub const APP: &str = "RML";
pub const INTERNAL_ERROR: &str = "Internal error";

#[cfg(target_os = "linux")]
pub const NO_DISPLAY: &str =
    "there is no desktop to open a window on; rml tui needs only a terminal";

pub fn no_window(error: &str) -> String {
    format!("the window could not be opened: {error}")
}

// Navigation
pub const NAV_HOME: &str = "Home";
pub const NAV_LIBRARY: &str = "Library";
pub const NAV_MODRINTH: &str = "Modrinth";
pub const NAV_VERSIONS: &str = "Versions";
pub const NAV_SERVERS: &str = "Servers";
pub const NAV_ACCOUNTS: &str = "Accounts";
pub const NAV_SKINS: &str = "Skins";
pub const NAV_LOGS: &str = "Logs";
pub const NAV_COMMANDS: &str = "Commands";
pub const NAV_CLEAN: &str = "Clean up";
pub const NAV_APPEARANCE: &str = "Appearance";
pub const NAV_SETTINGS: &str = "Settings";

// Common
pub const BACK: &str = "Back";
pub const CANCEL: &str = "Cancel";
pub const CLOSE: &str = "Close";
pub const DISMISS: &str = "Dismiss";
pub const TRY_AGAIN: &str = "Try again";
pub const STOP: &str = "Stop";
pub const PLAY: &str = "Play";

pub fn type_to_confirm(word: &str) -> String {
    format!("Type {word} to confirm")
}

// Preferences
pub fn prefs_broken(path: &str, error: &str) -> String {
    format!("{path} cannot be read, so nothing is saved in it: {error}")
}

pub fn prefs_not_saved(error: &str) -> String {
    format!("The preferences were not saved. {error}")
}

pub fn theme_broken(path: &str) -> String {
    format!("Not a theme: {path}")
}

// Running things
pub const TASKS: &str = "Running now";
pub const TASKS_EMPTY: &str = "Nothing is running";
pub const TASKS_EMPTY_TEXT: &str = "Installs and games you start show up here.";
pub const TASKS_CLEAR: &str = "Clear finished";
pub const TASK_WAITING: &str = "Waiting";
pub const TASK_DONE: &str = "Done";
pub const TASK_STOPPED: &str = "Stopped";
pub const TASK_FAILED: &str = "Failed";
pub const STAGE_ACCOUNT: &str = "Checking the account";
pub const STAGE_RESOLVE: &str = "Reading the version";
pub const STAGE_CLIENT: &str = "Game file";
pub const STAGE_LIBRARIES: &str = "Libraries";
pub const STAGE_NATIVES: &str = "Native files";
pub const STAGE_ASSETS: &str = "Sounds and textures";
pub const STAGE_JAVA: &str = "Java";
pub const STAGE_LOADER_FIND: &str = "Looking for the loader release";

pub fn running(count: usize) -> String {
    format!("{count} running")
}

/// `Libraries · 12 of 80 files · 4.1 MiB of 60 MiB · 2.0 MiB/s`
pub fn progress(
    stage: &str,
    files: Option<(usize, usize)>,
    (done, total): (u64, u64),
    speed: Option<u64>,
) -> String {
    let mut parts = vec![stage.to_string()];
    if let Some((done, total)) = files {
        parts.push(format!("{done} of {total} files"));
    }
    if total > 0 {
        parts.push(format!("{} of {}", size(done), size(total)));
    }
    parts.extend(speed.map(|speed| format!("{}/s", size(speed))));
    parts.retain(|part| !part.is_empty());
    parts.join(" · ")
}

pub fn task_failed(title: &str, error: &str) -> String {
    format!("{title}: {error}")
}

pub fn stop_what(title: &str) -> String {
    format!("Stop {title}?")
}

pub const STOP_GAME: &str = "The game is asked to close. What the world has not saved yet is lost.";
pub const QUIT: &str = "Close RML?";
pub const QUIT_BUTTON: &str = "Stop and close";
pub const QUITTING: &str = "Closing…";
pub const QUITTING_TEXT: &str = "Waiting for what still runs to end.";

pub fn quit_text(names: &[String]) -> String {
    format!(
        "Still running: {}. Closing the window stops games and downloads; changes of files are finished first.",
        names.join(", ")
    )
}

// Games
pub const GAME_RUNNING: &str = "Running";
pub const GAME_PREPARING: &str = "Preparing";
pub const GAME_STOPPING: &str = "Closing";
pub const GAME_ENDED: &str = "Ended";
pub const GAME_FAILED: &str = "Ended with an error";
pub const GAME_LEAVE: &str = "You can leave this page; the game goes on. Closing RML asks first.";
pub const GAME_FAILED_TITLE: &str = "The game ended with an error.";
pub const GAME_REFUSED_TITLE: &str = "The game was not started.";
pub const GAME_AGAIN: &str = "Play again";
pub const GAME_FIND: &str = "Find in the log";
pub const GAME_NO_LOG: &str = "Nothing printed yet";
pub const GAME_NONE: &str = "This game was not started from here";
pub const GAME_NONE_TEXT: &str = "Start it in the library to see its log.";
pub const TO_LIBRARY: &str = "Open the library";

pub fn minecraft(version: &str) -> String {
    format!("Minecraft {version}")
}

pub fn preparing(title: &str) -> String {
    format!("Prepare {title}")
}

pub fn installing_loader(loader: &str, version: &str) -> String {
    format!("{} {version}", loader_name(Some(loader)))
}

pub fn installing_java(major: u32) -> String {
    format!("Java {major}")
}

/// `01:02:03`
pub fn clock(seconds: u64) -> String {
    let (hours, minutes) = (seconds / 3600, seconds / 60 % 60);
    format!("{hours:02}:{minutes:02}:{:02}", seconds % 60)
}

// Library
pub const ADD_FOLDER: &str = "Add folder";
pub const IMPORT: &str = "Import";
pub const NEW_INSTANCE: &str = "New instance";
pub const LIBRARY_FIND: &str = "Filter by name or version";
pub const ALL: &str = "All";
pub const GRID: &str = "Grid";
pub const LIST: &str = "List";
pub const RELOAD: &str = "Reload";
pub const SORT_RECENT: &str = "Played lately";
pub const SORT_NAME: &str = "Name";
pub const SORT_TIME: &str = "Time played";
pub const SORT_VERSION: &str = "Version";
pub const INSTANCES: &str = "Instances";
pub const NO_INSTANCE_MATCHES: &str = "No instance matches.";
pub const NOTHING_MATCHES: &str = "Nothing matches.";
pub const CLEAR_FILTER: &str = "Clear the filter";
pub const FOLDERS: &str = "Game folders";
pub const FOUND: &str = "found by itself";
pub const FOLDER_MISSING: &str = "not there";
pub const PLAY_WITH: &str = "Play…";
pub const FORGET_FOLDER: &str = "Remove from the list";
pub const FORGET_TEXT: &str = "The folder and its files stay where they are.";
pub const REMOVE: &str = "Remove";
pub const INSTALLED: &str = "Installed versions";
pub const INSTALLED_TEXT: &str = "These play in ~/.minecraft, without an instance.";
pub const MANAGE_VERSIONS: &str = "Manage versions";
pub const UNREADABLE: &str = "Settings unreadable";
pub const OPEN_FOLDER: &str = "Open folder";
pub const MORE: &str = "More";
pub const DETAILS: &str = "Details";
pub const PLAY_OFFLINE: &str = "Play offline";
pub const PLAY_OPTIONS: &str = "Launch with options…";
pub const SHOW_LOG: &str = "Show the log";
pub const CONTENTS: &str = "Mods, worlds and more";
pub const EDIT_SETTINGS: &str = "Edit settings";
pub const SNAPSHOTS: &str = "Snapshots…";
pub const DELETE: &str = "Delete…";
pub const DELETE_INSTANCE: &str = "Delete instance";
pub const DELETE_TEXT: &str = "Its worlds, mods, screenshots, snapshots and backups are deleted for good, and its menu entry is removed.";
pub const PLAY_HELD: &str = "It is about to be changed or deleted. See the running tasks.";
pub const DELETE_RUNNING: &str = "It is running. End the game before you delete it.";
pub const IS_PACK: &str = " · modpack";
pub const COLUMN_NAME: &str = "Name";
pub const COLUMN_VERSION: &str = "Version";
pub const COLUMN_LOADER: &str = "Loader";
pub const COLUMN_PLAYED: &str = "Last played";
pub const COLUMN_TIME: &str = "Time";
pub const NEVER: &str = "Never played";
pub const NOTHING: &str = "—";
pub const LIBRARY_EMPTY: &str = "No instances yet";
pub const LIBRARY_EMPTY_TEXT: &str = "Make one, bring one from another launcher, or start from a modpack. You can also add a game folder you already have, such as ~/.minecraft.";
pub const FIND_PACKS: &str = "Find modpacks";
pub const LIBRARY_FAILED: &str = "The library could not be read";
pub const OPEN_SETTINGS: &str = "Open Settings";
pub const FOLDER_TITLE: &str = "Add a game folder";
pub const FOLDER: &str = "Folder";
pub const FOLDER_EXAMPLE: &str = "~/games/old-minecraft";
pub const FOLDER_HELP: &str =
    "A folder the game runs in, with its saves and mods. It is only listed; nothing is copied.";
pub const FOLDER_NONE: &str = "Enter the path of a folder.";
pub const FOLDER_RELATIVE: &str = "Enter a full path, starting with / or ~.";
pub const FOLDER_KNOWN: &str = "This folder is already listed.";
pub const OPEN_INSTANCE: &str = "Open instance";

pub fn delete_what(name: &str) -> String {
    format!("Delete {name}?")
}

pub fn deleting(name: &str) -> String {
    format!("Delete {name}")
}

pub fn deleted(name: &str) -> String {
    format!("{name} deleted")
}

pub fn forget_what(name: &str) -> String {
    format!("Remove {name} from the list?")
}

pub fn forgetting(name: &str) -> String {
    format!("Remove {name} from the list")
}

pub fn adding(name: &str) -> String {
    format!("Add {name}")
}

/// The name of a loader by its id; none is the game as it comes.
pub fn loader_name(id: Option<&str>) -> &'static str {
    match id {
        Some("fabric") => "Fabric",
        Some("quilt") => "Quilt",
        Some("neoforge") => "NeoForge",
        _ => "Vanilla",
    }
}

/// `79 h`, `15 min`.
pub fn hours(seconds: u64) -> String {
    match seconds {
        0 => NOTHING.into(),
        1..3600 => format!("{} min", (seconds / 60).max(1)),
        _ => format!("{} h", (seconds + 1800) / 3600),
    }
}

/// How long before `now` something was, both in seconds since 1970.
pub fn ago(now: u64, then: u64) -> String {
    const DAY: u64 = 24 * 3600;
    match now.saturating_sub(then) {
        0..3600 => "Just now".into(),
        s @ 3600..DAY => format!("{} h ago", s / 3600),
        s if s < 2 * DAY => "Yesterday".into(),
        s if s < 7 * DAY => format!("{} days ago", s / DAY),
        s if s < 14 * DAY => "Last week".into(),
        s if s < 60 * DAY => format!("{} weeks ago", s / (7 * DAY)),
        s if s < 730 * DAY => format!("{} months ago", s / (30 * DAY)),
        s => format!("{} years ago", s / (365 * DAY)),
    }
}

// Pages to come
pub const SOON: &str = "This page is not ready yet";
pub const SOON_TEXT: &str =
    "The terminal interface has it already: rml tui. In a shell, rml --help lists all commands.";
pub const LAUNCH: &str = "Launch";

// The page of an instance

pub mod instance {
    pub const TAB_OVERVIEW: &str = "Overview";
    pub const TAB_MODS: &str = "Mods";
    pub const TAB_PACKS: &str = "Resource packs";
    pub const TAB_SHADERS: &str = "Shaders";
    pub const TAB_WORLDS: &str = "Worlds";
    pub const TAB_SERVERS: &str = "Servers";
    pub const TAB_SCREENSHOTS: &str = "Screenshots";
    pub const TAB_SNAPSHOTS: &str = "Snapshots";
    pub const TAB_LOGS: &str = "Logs";
    pub const TAB_SETTINGS: &str = "Settings";

    pub const FAILED: &str = "This instance could not be read";
    pub const PART_FAILED: &str = "This could not be read";
    pub const RUNNING: &str = "Close the game first: it has these files open.";
    pub const MORE_PLAY: &str = "More ways to play";
    pub const PLAY_GO: &str = "Play";
    pub const COPY: &str = "Copy…";
    pub const RENAME: &str = "Rename…";
    pub const TAKE: &str = "Take a snapshot…";
    pub const ROLL_BACK: &str = "Roll back…";
    pub const EXPORT: &str = "Export as .mrpack…";
    pub const SHORTCUT_ADD: &str = "Add to application menu";
    pub const SHORTCUT_DESKTOP: &str = "Add to the desktop";
    pub const SHORTCUT_REMOVE: &str = "Remove from application menu";
    pub const DELETE: &str = "Delete…";

    pub const CRASHED: &str = "The last run stopped with an error.";
    pub const SEE_LOGS: &str = "See the log";
    pub const TIME_PLAYED: &str = "Time played";
    pub const LAUNCHES: &str = "Launches";
    pub const LAST_SESSION: &str = "Last session";
    pub const LAST_PLAYED: &str = "Last played";
    pub const JUMP_BACK: &str = "Jump back in";
    pub const PLAY_WORLD: &str = "Play world";
    pub const JOIN: &str = "Join";
    pub const LATEST_SHOT: &str = "Latest screenshot";
    pub const ALL_SHOTS: &str = "All screenshots";
    pub const NOT_PLAYED: &str = "Not played yet";
    pub const NOT_PLAYED_TEXT: &str = "Press Play. What is missing is installed first.";
    pub const THIS: &str = "This instance";
    pub const MEMORY: &str = "Memory";
    pub const JAVA: &str = "Java";
    pub const JAVA_USUAL: &str = "Matching the version";
    pub const ACCOUNT: &str = "Account";
    pub const OFFLINE_ACCOUNT: &str = "offline";
    pub const MODPACK: &str = "Modpack";
    pub const SNAPSHOT: &str = "Snapshot";
    pub const NONE_YET: &str = "none yet";
    pub const FOLDER: &str = "Folder";
    pub const EDIT: &str = "Edit";
    pub const SHOW_ALL: &str = "Show all";

    pub const FILTER: &str = "Filter";
    pub const ADD_FILE: &str = "Add file";
    pub const FIND: &str = "Find on Modrinth";
    pub const CHECK: &str = "Check for updates";
    pub const CHECKING: &str = "Checking…";
    pub const NAME: &str = "Name";
    pub const VERSION: &str = "Version";
    pub const SIZE: &str = "Size";
    pub const ENABLED: &str = "Enabled";
    pub const ON: &str = "On";
    pub const OFF: &str = "Off";
    pub const DETAILS: &str = "Details";
    pub const REMOVE: &str = "Remove";
    pub const ENABLE: &str = "Enable";
    pub const DISABLE: &str = "Disable";
    pub const UPGRADE: &str = "Upgrade";
    pub const NOTHING_MATCHES: &str = "Nothing matches the filter.";
    pub const NO_MODS: &str = "No mods yet";
    pub const NO_PACKS: &str = "No resource packs";
    pub const NO_SHADERS: &str = "No shader packs";
    pub const EMPTY_CONTENT: &str = "Find them on Modrinth, or add a file from disk.";
    pub const VANILLA: &str = "Vanilla does not load mods";
    pub const VANILLA_TEXT: &str =
        "Choose Fabric, Quilt or NeoForge in the settings, then add mods.";
    pub const CHOOSE_LOADER: &str = "Choose a loader";
    pub const LOCK_FILE: &str = "Mod lock file";
    pub const LOCK_TEXT: &str = "Record file names, states and hashes, to see later what changed.";
    pub const LOCKED_TEXT: &str = "rml-mods.lock.json records the file names, states and hashes.";
    pub const VERIFY: &str = "Verify";
    pub const LOCK: &str = "Create lock file";
    pub const LOCK_AGAIN: &str = "Record again";
    pub const LOCK_WRITTEN: &str = "Lock file written";
    pub const LOCK_CLEAN: &str = "Everything is as the lock file says";
    pub const REMOVE_MOD_TEXT: &str =
        "The jar is taken out of the instance. A backup copy is kept.";
    pub const REMOVE_FILE_TEXT: &str = "The file is taken out of the instance.";
    pub const ADD_FILE_TITLE: &str = "Add a file";
    pub const PATH: &str = "Path of the file";
    pub const ADD_FILE_HELP: &str = "It is copied in. A file of the same name is not replaced.";
    pub const PATH_NONE: &str = "Enter the path of a file.";
    pub const PATH_RELATIVE: &str = "Give the whole path, such as ~/Downloads/file.jar.";
    pub const LOOK_UP: &str = "Look up on Modrinth";
    pub const STATE: &str = "State";
    pub const DISABLED: &str = "Disabled";
    pub const CHANNEL_RELEASE: &str = "Releases only";
    pub const CHANNEL_BETA: &str = "Releases and betas";
    pub const CHANNEL_ALPHA: &str = "Everything, alphas too";
    pub const ALLOW: &str = "Upgrade despite listed incompatibilities";
    pub const UP_TO_DATE: &str = "Everything is up to date";
    pub const UPGRADE_NOTE: &str =
        "A snapshot is taken before any file changes. Roll back undoes the upgrade.";
    pub const BLOCKED: &str = "Blocked by the problems above.";
    pub const CLOSE: &str = "Close";

    pub const NO_WORLDS: &str = "No worlds yet";
    pub const NO_WORLDS_TEXT: &str = "Worlds you create in the game show here, with their backups.";
    pub const NOT_BACKED: &str = "Not backed up before launches.";
    pub const CHANGE: &str = "Change";
    pub const BACK_UP_ALL: &str = "Back up all";
    pub const BACK_UP: &str = "Back up";
    pub const KEEP: &str = "Keep only the newest";
    pub const KEEP_HELP: &str = "Empty keeps every backup. Older backups made by rml are deleted.";
    pub const KEEP_WRONG: &str = "Write a number above zero, or nothing.";
    pub const FORCE_BACKUP: &str = "Back up even if the world is open in the game";
    pub const FORCE_RESTORE: &str = "Restore even if the world is open in the game";
    pub const NO_BACKUPS: &str = "no backups";
    pub const DELETED_WORLD: &str = "deleted";
    pub const BACKUPS: &str = "Backups";
    pub const HIDE_BACKUPS: &str = "Hide backups";
    pub const RESTORE: &str = "Restore…";
    pub const RESTORE_GO: &str = "Restore";
    pub const REPLACE: &str = "Replace it";
    pub const AS_COPY: &str = "Another world";
    pub const RESTORE_NOTE: &str =
        "A world that is replaced is backed up first, so this can be undone.";
    pub const WORLD_NAME: &str = "Name of the world";
    pub const NAME_TAKEN: &str = "Choose a name that is not taken.";

    pub const NO_SERVERS: &str = "No servers in the list";
    pub const NO_SERVERS_TEXT: &str =
        "The multiplayer list of the game shows here. Add an address, or add one inside the game.";
    pub const SERVERS_TEXT: &str = "The multiplayer list the game shows.";
    pub const ADD_SERVER: &str = "Add server";
    pub const ADD_SERVER_TITLE: &str = "Add a server";
    pub const ADDRESS: &str = "Address";
    pub const ADDRESS_HELP: &str = "host, host:port or [IPv6]:port";
    pub const NAME_NONE: &str = "Enter a name.";
    pub const ADDRESS_WRONG: &str = "Enter an address such as play.example.net or 192.0.2.5:25565.";
    pub const REMOVE_SERVER_TEXT: &str =
        "The game no longer shows it. You can add the address again.";

    pub const NO_SHOTS: &str = "No screenshots";
    pub const NO_SHOTS_TEXT: &str = "Press F2 in the game; the picture appears here.";
    pub const OPEN_NEWEST: &str = "Open newest";
    pub const OPEN_VIEWER: &str = "Open in the system viewer";
    pub const DELETE_SHOT: &str = "Delete screenshot";
    pub const DELETE_SHOT_TITLE: &str = "Delete this screenshot?";
    pub const DELETE_WORD: &str = "Delete";
    pub const SHOW_MORE: &str = "Show more";

    pub const NO_SNAPSHOTS: &str = "No snapshots";
    pub const NO_SNAPSHOTS_TEXT: &str = "A snapshot is taken by itself before an upgrade. You can take one before changing mods by hand.";
    pub const SNAPSHOTS_TEXT: &str = "Mods, settings and packs, not worlds. The last 10 automatic ones are kept; manual ones stay.";
    pub const TAKE_TITLE: &str = "Take a snapshot";
    pub const TAKE_GO: &str = "Take snapshot";
    pub const MESSAGE: &str = "Message";
    pub const MESSAGE_EXAMPLE: &str = "before adding mods";
    pub const MESSAGE_HELP: &str =
        "Saves mods, their settings, resource packs, shader packs and game options.";
    pub const MANUAL: &str = "manual";
    pub const AUTO: &str = "auto";
    pub const NO_MESSAGE: &str = "no message";
    pub const ROLL_GO: &str = "Roll back";
    pub const ROLL_NOTE: &str =
        "The current state is saved as an automatic snapshot first. Worlds are not touched.";
    pub const DELETE_SNAPSHOT: &str = "Delete snapshot";
    pub const UNFINISHED: &str = "A rollback was not finished.";
    pub const UNFINISHED_TEXT: &str = "Finish it before anything else changes.";
    pub const RECOVER: &str = "Recover";
    pub const NOTHING_SNAPSHOT: &str = "This instance has no snapshot yet.";

    pub const NO_LOG: &str = "No log yet";
    pub const NO_LOG_TEXT: &str = "The log of the last run shows here after you play.";
    pub const LOG_FILE: &str = "logs/latest.log";
    pub const ALL_LOGS: &str = "All logs and reports";

    pub const COPY_TITLE: &str = "Copy this instance";
    pub const COPY_NAME: &str = "Name of the copy";
    pub const COPY_HELP: &str =
        "Worlds, mods, snapshots and world backups are copied. Time played starts from nothing.";
    pub const COPY_GO: &str = "Copy";
    pub const RENAME_TITLE: &str = "Rename this instance";
    pub const NEW_NAME: &str = "New name";
    pub const RENAME_HELP: &str = "Its menu entry is renewed.";
    pub const RENAME_GO: &str = "Rename";
    pub const EXPORT_TITLE: &str = "Export as .mrpack";
    pub const EXPORT_FILE: &str = "File";
    pub const PACK_VERSION: &str = "Pack version";
    pub const INCLUDE: &str = "More files or folders";
    pub const INCLUDE_HELP: &str = "Relative to the instance folder, separated by commas.";
    pub const EXPORT_NOTE: &str = "Look through config before you share: mod settings go into the pack as they are. Worlds, logs, screenshots, snapshots, backups, account files and rml.json stay out.";
    pub const EXPORT_GO: &str = "Export";
    pub const FILE_EXISTS: &str = "A file of this name exists: choose another one.";
    pub const FILE_RELATIVE: &str = "Give the whole path of the file.";
    pub const DELETE_TEXT: &str =
        "Its worlds, mods, screenshots, snapshots and backups are deleted for good.";
    pub const SHOW_TITLE: &str = "Settings";
    pub const TEXT: &str = "Text";
    pub const JSON: &str = "JSON";
    pub const COPY_CLIPBOARD: &str = "Copy to the clipboard";
    pub const COPY_COMMAND: &str = "Copy the command";

    pub const GENERAL: &str = "General";
    pub const GAME: &str = "Game";
    pub const ADVANCED: &str = "Advanced: Java, arguments, wrapper, folders";
    pub const SHOW_TEXT: &str = "Show as text or JSON";
    pub const DEFAULT: &str = "Default";
    pub const SAVE: &str = "Save changes";
    pub const DISCARD: &str = "Discard";
    pub const ONLY_CHANGED: &str = "Only what you changed is saved.";
    pub const SAVED: &str = "Settings saved";
    pub const UNREADABLE_SETTINGS: &str = "Stored settings could not be read";
    pub const BAD_MEMORY: &str = "Memory: write a number with M or G, such as 4G.";
    pub const BAD_WINDOW: &str = "Window size: write width x height, such as 1280x720.";
    pub const BAD_VERSION: &str = "Choose a Minecraft version.";
    pub const BAD_BACKUP: &str = "Backups to keep: write a number above zero, or nothing.";
    pub const NO_ACCOUNT: &str = "No account (offline nickname)";
    pub const NO_LOADER: &str = "Vanilla";

    pub fn remove_what(name: &str) -> String {
        format!("Remove {name}?")
    }
    pub fn remove_many(count: usize) -> String {
        format!("Remove {count} files?")
    }
    pub fn selected(count: usize) -> String {
        format!("{count} selected")
    }
    pub fn show_more(left: usize) -> String {
        format!("{SHOW_MORE} ({left} left)")
    }
    pub fn upgrade_count(count: usize) -> String {
        match count {
            1 => "Upgrade 1 file".into(),
            _ => format!("Upgrade {count} files"),
        }
    }
    pub fn lock_report(missing: usize, changed: usize, extra: usize) -> String {
        format!("Compared with the lock file: {missing} missing, {changed} changed, {extra} new")
    }
    pub fn pictures(count: usize) -> String {
        match count {
            1 => "1 picture.".into(),
            _ => format!("{count} pictures, newest first."),
        }
    }
    pub fn kept(keep: u32) -> String {
        format!("Backed up before every launch, the newest {keep} are kept.")
    }
    pub fn backup_count(count: usize) -> String {
        match count {
            0 => NO_BACKUPS.into(),
            1 => "1 backup".into(),
            _ => format!("{count} backups"),
        }
    }
    pub fn roll_title(id: u64) -> String {
        format!("Roll back to snapshot {id}")
    }
    pub fn delete_snapshot(id: u64) -> String {
        format!("Delete snapshot {id}?")
    }
    pub fn delete_snapshot_text(message: &str) -> String {
        format!("“{message}” can then no longer be restored.")
    }
    pub fn files(count: usize) -> String {
        format!("{count} files")
    }
    pub fn exported(file: &str, linked: usize, stored: usize, skipped: usize) -> String {
        let mut text = format!("Exported {file}: {linked} files from Modrinth, {stored} stored");
        if skipped > 0 {
            text.push_str(&format!(", {skipped} links or special files left out"));
        }
        text
    }
    pub fn default_is(value: &str) -> String {
        format!("Default: {value}")
    }
}
