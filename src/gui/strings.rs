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
pub const LAUNCH: &str = "Launch";

// Forms of new things and launches
pub const COPY_COMMAND: &str = "Copy the command";
pub const COPIED: &str = "The command is copied";
pub const IN_TERMINAL: &str = "The same in a terminal";
pub const NAME: &str = "Name";
pub const NAME_EMPTY: &str = "Enter a name.";
pub const WINDOW_WRONG: &str = "Enter it as WIDTHxHEIGHT, such as 1280x720.";

pub fn name_refused(reason: &str) -> String {
    format!("A name like this is not allowed: {reason}.")
}

pub fn name_taken(name: &str) -> String {
    format!("The instance {name} exists. Choose another name.")
}

pub fn env_wrong(line: &str) -> String {
    format!("Not KEY=VALUE: {line}")
}

pub fn gigabytes(value: u32) -> String {
    format!("{value} GB")
}

// Home
pub const ARRANGE: &str = "Arrange blocks";
pub const HOME_FAILED: &str = "The instances could not be read";
pub const HOME_EMPTY_TEXT: &str = "An instance is one setup of the game: a version, its mods and worlds. Make one and it shows here, ready to play.";
pub const ALL_HIDDEN: &str = "All blocks of Home are hidden.";
pub const SHOW_SOME: &str = "Show some";
pub const RECENTLY: &str = "Recently played";
pub const UPDATES: &str = "Updates";
pub const CHECK_ALL: &str = "Check all";
pub const CHECKING: &str = "Checking instances for updates…";
pub const NO_UPDATES: &str = "No updates found at the last check.";
pub const REVIEW: &str = "Review";
pub const YOUR_SERVERS: &str = "Your servers";
pub const ALL_SERVERS: &str = "All servers";
pub const NO_SERVERS: &str = "You have no servers.";
pub const CREATE_ONE: &str = "Create one";
pub const DISCOVER: &str = "Discover";
pub const BROWSE: &str = "Browse Modrinth";
pub const SCREENSHOTS: &str = "Latest screenshots";
pub const NO_SCREENSHOTS: &str = "Screenshots taken with F2 show here.";
pub const LOADING: &str = "Loading…";
pub const NOT_LOADED: &str = "Could not be loaded.";
pub const OFFLINE_HERE: &str = "No connection from here";
pub const ALREADY_RUNNING: &str = "Already running";
pub const SHOW_GAME: &str = "Show the game";
pub const MORE_WAYS: &str = "More ways to play";
pub const MODPACK: &str = "modpack";
pub const STATE_STOPPED: &str = "Stopped";
pub const STATE_STARTING: &str = "Starting";
pub const STATE_RUNNING: &str = "Running";
pub const STATE_STOPPING: &str = "Stopping";
pub const STATE_CRASHED: &str = "Crashed";
pub const STATE_ORPHANED: &str = "Orphaned";

pub fn continue_played(when: &str) -> String {
    format!("Continue · played {}", when.to_lowercase())
}

pub fn played_for(hours: &str) -> String {
    format!("{hours} played")
}

pub fn open_world(name: &str) -> String {
    format!("Open world {name}")
}

pub fn join(name: &str) -> String {
    format!("Join {name}")
}

pub fn all_of(name: &str) -> String {
    format!("All of {name}")
}

pub fn online(count: usize) -> String {
    format!("{count} online")
}

pub fn updates_of(count: usize, file: &str, from: &str, to: &str) -> String {
    let word = if count == 1 { "mod" } else { "mods" };
    format!("{count} {word}: {file} {from} → {to}")
}

// New instance
pub const IMPORT_INSTEAD: &str = "Import instead";
pub const VERSIONS_FAILED: &str = "The version list did not load";
pub const STEP_VERSION: &str = "Version";
pub const STEP_NAME: &str = "Name and icon";
pub const STEP_OPTIONS: &str = "Options";
pub const NEXT: &str = "Next";
pub const CREATE_INSTANCE: &str = "Create instance";
pub const VERSION_FIND: &str = "Find a version";
pub const SNAPSHOT_VERSIONS: &str = "Snapshots";
pub const OLD_VERSIONS: &str = "Old versions";
pub const INSTALLED_WORD: &str = "installed";
pub const NO_VERSION_MATCHES: &str = "No version matches.";
pub const ONLY_INSTALLED: &str = "No connection: only installed versions are listed.";
pub const MOD_LOADER: &str = "Mod loader";
pub const NO_LOADER: &str = "None";
pub const LOADER_HELP: &str = "Quilt also runs most Fabric mods.";
pub const LOADER_VERSION: &str = "Loader version";
pub const LATEST_BUILD: &str = "Latest at the first launch";
pub const NAME_HELP: &str = "Also the name of its folder. Fun and fun are the same name.";
pub const ICON: &str = "Icon";
pub const ON: &str = "On";
pub const MEMORY: &str = "Memory";
pub const MEMORY_DEFAULT: &str = "Default 4 GB.";
pub const ACCOUNT: &str = "Account";
pub const WHO_PLAYS: &str = "Who plays.";
pub const NO_ACCOUNT: &str = "No account (offline)";
pub const MICROSOFT: &str = "Microsoft";
pub const ELY: &str = "Ely.by";
pub const ELY_ABOUT: &str = "Skins and sign-in through Ely.by.";
pub const NICKNAME: &str = "Offline nickname";
pub const NICKNAME_DEFAULT: &str = "Default MusPlayer.";
pub const BACKUPS: &str = "Back up worlds before every launch";
pub const BACKUPS_ABOUT: &str = "Keeps the newest automatic ones.";
pub const BACKUPS_WRONG: &str = "Enter how many to keep, 1 or more.";
pub const ADVANCED_NEW: &str = "Advanced: Java, window, arguments, folders";
pub const JAVA_FIELD: &str = "Java: runtime name, path or command";
pub const JAVA_HINT: &str = "Matching the version";
pub const WINDOW_SIZE: &str = "Window size";
pub const JVM_ARGS: &str = "JVM arguments";
pub const GAME_ARGS: &str = "Game arguments";
pub const WRAPPER: &str = "Wrapper command";
pub const ENVIRONMENT: &str = "Environment variables, one KEY=VALUE per line";
pub const BETAFIX: &str = "Fix for versions before 1.6 (Betacraft / Ely.by)";
pub const START_FOLDER: &str = "Start folder";
pub const START_HINT: &str = "The instance folder";
pub const VERSIONS_FOLDER: &str = "Versions folder";
pub const ASSETS_FOLDER: &str = "Assets folder";
pub const LIBS_FOLDER: &str = "Libraries folder";
pub const ACCOUNTS_FOLDER: &str = "Accounts folder";
pub const NOTE_INSTALLED: &str = "The version is installed. Ready to play right after.";
pub const NOTE_DOWNLOADS: &str = "The game files download on the first launch.";

pub fn not_available(version: &str, loaders: &[&str]) -> String {
    format!("Not available for {version}: {}.", loaders.join(", "))
}

pub fn creating(name: &str) -> String {
    format!("Create {name}")
}

pub fn created(name: &str) -> String {
    format!("{name} created")
}

// Import
pub const IMPORT_FROM: &str = "From a Modrinth modpack or from Prism Launcher and MultiMC";
pub const IMPORT_PATH: &str = "File or instance folder";
pub const IMPORT_EXAMPLE: &str = "~/.local/share/PrismLauncher/instances/…";
pub const IMPORT_HELP: &str =
    "A .mrpack, an instance folder or an exported zip. It can also be dropped on the window.";
pub const IMPORT_READ: &str = "Read folder or file";
pub const IMPORT_NO_PATH: &str = "Enter the path of an instance folder, zip or .mrpack.";
pub const READING: &str = "Reading…";
pub const IMPORT_REFUSED: &str = "This cannot be imported. Nothing was copied.";
pub const KIND_PACK: &str = "Modrinth modpack";
pub const KIND_PRISM: &str = "Prism Launcher / MultiMC instance";
pub const TAKEN: &str = "Taken over";
pub const NOT_TAKEN: &str = "Not taken over";
pub const NOTHING_LEFT_OUT: &str = "Nothing is left out.";
pub const OPTIONAL: &str = "Optional files";
pub const MODS_WORD: &str = "Mods";
pub const FILES_WORD: &str = "Files";
pub const DOWNLOADED: &str = "Downloaded";
pub const SKIP_COMMAND: &str = "Command";
pub const SKIP_ARGUMENT: &str = "Argument";
pub const SKIP_JAVA: &str = "Java path";
pub const SKIP_VARIABLES: &str = "Variables";
pub const SKIP_LINK: &str = "Link";
pub const SKIP_ABSOLUTE: &str = "Absolute path";
pub const SKIP_SERVER: &str = "Server file";
pub const SKIP_SETTINGS: &str = "Settings";
pub const MODS_ARE_PROGRAMS: &str = "Mods are programs.";
pub const MODS_TRUST: &str = "They can do anything you can. Import only from sources you trust. The source is only read, never changed.";
pub const TRUST: &str = "I trust this source";
pub const IMPORT_RUNS: &str = "The import runs. See the running tasks.";
pub const STAGE_PACK: &str = "Files of the modpack";

pub fn importing(name: &str) -> String {
    format!("Import {name}")
}

pub fn imported(name: &str) -> String {
    format!("{name} is imported")
}

pub fn jar_files(count: usize) -> String {
    format!("{count} in mods")
}

pub fn file_count(count: usize) -> String {
    format!("{count} in all")
}

pub fn checked_files(count: usize) -> String {
    format!("{count} files, checked against their hashes")
}

// Launch with options
pub const WHAT: &str = "What to start";
pub const OFFLINE_ABOUT: &str = "No token refresh and no installing.";
pub const ACCOUNT_REFRESHED: &str = "A saved profile is refreshed before the launch.";
pub const FOR_THIS_LAUNCH: &str = "For this launch.";
pub const START_IN: &str = "Start in";
pub const START_IN_ABOUT: &str = "A world needs Minecraft 1.20 or newer.";
pub const START_MENU: &str = "Menu";
pub const START_WORLD: &str = "World";
pub const START_SERVER: &str = "Server";
pub const WORLD_HINT: &str = "The folder of the world in saves";
pub const WORLD_NONE: &str = "Enter the folder of a world.";
pub const SERVER_WRONG: &str = "Enter the address as host or host:port.";
pub const WIDTH: &str = "width";
pub const HEIGHT: &str = "height";
pub const WIDTH_AND_HEIGHT: &str = "Width and height.";
pub const SIDES_WRONG: &str = "Enter both width and height as numbers.";
pub const ADVANCED: &str = "Advanced";
pub const AS_SET: &str = "As set";
pub const OFF: &str = "Off";
pub const JAVA_AND_ARGS: &str = "Java and arguments";
pub const LOADER_AND_FIXES: &str = "Loader and fixes";
pub const ACCOUNT_BY_HAND: &str = "Account by hand";
pub const FOLDERS_AND_FILES: &str = "Folders and files";
pub const BUILD_NONE: &str = "Enter the version of the loader.";
pub const NICKNAME_WORD: &str = "Nickname";
pub const FROM_ACCOUNT: &str = "From the account";
pub const TOKEN: &str = "Access token";
pub const XUID: &str = "Xbox user ID";
pub const GAME_FOLDER: &str = "Game folder";
pub const GAME_FOLDER_HINT: &str = "Set by what you start";
pub const START_FOLDER_HINT: &str = "The game folder";
pub const CLIENT_JAR: &str = "Client jar, not with NeoForge";
pub const JAR_NEOFORGE: &str = "NeoForge cannot start another client jar.";
pub const VERSION_JSON: &str = "Version JSON";
pub const LOG_FILE: &str = "Log file";
pub const LOAD_FROM: &str = "Load settings from: a folder with rml.json, or a settings file";
pub const NOT_FOR_INSTANCES: &str = "An instance has its own settings and folder.";
pub const FOLDER_VERSION: &str = "The version the folder runs.";
pub const VERSION_NONE: &str = "Enter the version to start.";
pub const WITHOUT_INSTANCE: &str = "Plays in ~/.minecraft, without an instance";
pub const SAVE_SETTINGS: &str = "Save as settings file";
pub const SETTINGS_FILE: &str = "Settings file";
pub const SAVE_HELP: &str = "Keeps these choices in a file without starting the game.";
pub const SAVE: &str = "Save";
pub const SAVE_TITLE: &str = "Save settings";
pub const JUST_COMMAND: &str = "Show the launch command";
pub const JUST_TITLE: &str = "Launch command";
pub const LINE_WRONG: &str = "Complete the choices to see the command.";
pub const NOTHING_TO_PLAY: &str = "Nothing to play yet";
pub const NOTHING_TO_PLAY_TEXT: &str = "Make an instance, or install a version.";

pub fn installed_version(id: &str) -> String {
    format!("{id} (installed version)")
}

pub fn game_folder(path: &str) -> String {
    format!("{path} (game folder)")
}

pub fn saved_as(name: &str) -> String {
    format!("Saved: {name}.")
}
pub const REPLACE: &str = "Replace";
pub const REPLACE_TEXT: &str = "The file is there. What it says now is lost.";

pub fn replace_file(path: &str) -> String {
    format!("Replace {path}?")
}

// Icons
pub const ICON_DEFAULT: &str = "Default";

pub fn icons_hint(dir: &str) -> String {
    format!("Put PNG files into {dir} to choose them here.")
}

// The page of an instance

pub mod instance {
    pub fn newer(version: &str) -> String {
        format!("{version} available")
    }

    pub const PACK_UPDATE: &str = "Update modpack";
    pub const PACK_REPAIR: &str = "Repair modpack";
    pub const PACK_WHOLE: &str = "All files of the modpack are there.";
    pub const PACK_NOTE: &str = "The worlds are backed up and a snapshot is taken first. \
        Mods and settings of your own stay unless they are marked as replaced.";

    pub fn pack_later(version: &str, minecraft: &str) -> String {
        format!(
            "{version} is there for Minecraft {minecraft}. It is not taken: worlds played in it cannot go back."
        )
    }

    pub fn pack_downloading(done: usize, total: usize) -> String {
        format!("Downloading files: {done} of {total}")
    }

    pub fn pack_backup(percent: u64) -> String {
        format!("Backing up the worlds: {percent}%")
    }

    pub fn pack_done(updated: usize, added: usize, removed: usize) -> String {
        format!("Modpack: {updated} updated, {added} added, {removed} removed")
    }

    pub fn pack_more(count: usize) -> String {
        format!("and {count} more files")
    }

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
    pub fn exported(file: &str, linked: usize, stored: usize, skipped: &[String]) -> String {
        let mut text = format!("Exported {file}: {linked} files from Modrinth, {stored} stored");
        if !skipped.is_empty() {
            text.push_str(&format!(
                ", {} links or special files left out: {}",
                skipped.len(),
                skipped
                    .iter()
                    .take(5)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            if skipped.len() > 5 {
                text.push('…');
            }
        }
        text
    }
    pub fn default_is(value: &str) -> String {
        format!("Default: {value}")
    }
}

// Modrinth, a project and the versions

pub mod catalog {
    pub const UPDATE_TO: &str = "Update to";
    pub const OTHER_VERSIONS: &str = "Other versions";
    pub const REPLACES: &str = "Takes the place of";
    pub const SEARCH: &str = "Search Modrinth";
    pub const INTO: &str = "Install into";
    pub const NO_TARGET: &str = "Nothing to install into";
    pub const FIND_TARGET: &str = "Find an instance, folder or server";
    pub const INSTANCE: &str = "Instance";
    pub const SERVER: &str = "Server";
    pub const FOLDER: &str = "Folder";
    pub const TYPES: [&str; 8] = [
        "All",
        "Mods",
        "Modpacks",
        "Resource packs",
        "Shaders",
        "Data packs",
        "Plugins",
        "Worlds",
    ];
    pub const SORTS: [&str; 5] = ["Relevance", "Downloads", "Follows", "Newest", "Updated"];
    pub const SIDES: [&str; 3] = ["Any", "Required", "Optional"];
    pub const GAME_VERSION: &str = "Game version";
    pub const ADD_VERSION: &str = "Add…";
    pub const LOADER: &str = "Loader";
    pub const CATEGORY: &str = "Category";
    pub const CLIENT_SIDE: &str = "On the client";
    pub const SERVER_SIDE: &str = "On the server";
    pub const PER_PAGE: &str = "Per page";
    pub const DROP_FILTERS: &str = "Drop all filters";
    pub const FIT: &str = "Fit to the target";
    pub const QUILT_NOTE: &str = "A Quilt target takes Quilt and Fabric builds.";
    pub const INSTALLED: &str = "Installed";
    pub const INSTALL: &str = "Install";
    pub const BY_NAME: &str = "Install by name or hash";
    pub const BY_NAME_LABEL: &str = "A slug, a project ID, a version ID or a file hash";
    pub const BY_NAME_HELP: &str = "Several slugs with spaces between them are installed at once, with \
        what they need. An instance gets a snapshot first.";
    pub const SEVERAL_WHERE: &str =
        "Choose an instance or a server to install several projects into.";
    pub const SEVERAL_SHOW: &str = "Only one project can be shown.";

    pub fn installing_several(count: usize, into: &str) -> String {
        format!("Installing {count} projects into {into}")
    }

    pub fn installed_several(count: usize, into: &str) -> String {
        format!("{count} projects are installed into {into}")
    }
    pub const SHOW: &str = "Show";
    pub const COPY_JSON: &str = "Copy as JSON";
    pub const COPY_COMMAND: &str = "Copy as a command";
    pub const COPIED: &str = "Copied";
    pub const IMPORT_PACK: &str = "Import a .mrpack file";
    pub const PREVIOUS: &str = "Previous";
    pub const NEXT: &str = "Next";
    pub const NOTHING: &str = "Nothing matches";
    pub const NOTHING_TEXT: &str =
        "No project fits this search and these filters. Drop the filters or try another word.";
    pub const NO_ANSWER: &str = "Modrinth did not answer";

    pub const ABOUT: &str = "About";
    pub const VERSIONS: &str = "Versions";
    pub const DEPENDENCIES: &str = "Dependencies";
    pub const TEAM: &str = "Team";
    pub const DOWNLOADS: &str = "Downloads";
    pub const FOLLOWERS: &str = "Followers";
    pub const LICENSE: &str = "License";
    pub const UPDATED: &str = "Updated";
    pub const LINKS: &str = "Links";
    pub const PAGE: &str = "Modrinth page";
    pub const SOURCE: &str = "Source";
    pub const ISSUES: &str = "Issues";
    pub const WIKI: &str = "Wiki";
    pub const DISCORD: &str = "Discord";
    pub const COPY_LINK: &str = "Copy link";
    pub const ALL_CHANNELS: &str = "All channels";
    pub const ALL_VERSIONS: &str = "All game versions";
    pub const ALL_LOADERS: &str = "All loaders";
    pub const ONLY_FITS: &str = "Only what fits";
    pub const FITS: &str = "Fits";
    pub const NO_FIT: &str = "Does not fit";
    pub const COPY_ID: &str = "Copy version ID";
    pub const NO_VERSIONS: &str = "No versions";
    pub const NO_VERSIONS_TEXT: &str = "No version matches these filters.";
    pub const NO_DEPENDENCIES: &str = "It needs nothing else and names no conflicts.";
    pub const ALL_OPTIONAL: &str = "All missing optional";
    pub const INSTALL_TOGETHER: &str = "Install with the chosen ones";
    pub const NOT_ON_MODRINTH: &str = "Not on Modrinth";
    pub const LOADING: &str = "Loading…";
    pub const PLANNING: &str = "Checking what would change…";
    pub const NEW_INSTANCE_PACK: &str =
        "The modpack becomes a new instance. Nothing else is changed.";
    pub const SNAPSHOT_NOTE: &str = "A snapshot of the instance is taken first.";
    pub const NOTHING_TO_DO: &str = "Nothing to change: it is installed already.";
    pub const EXISTS: &str = "exists";
    pub const REPLACE: &str = "Replace existing files";
    pub const ALLOW_PROBLEMS: &str = "Install despite the problems";
    pub const WORLD: &str = "World";
    pub const NO_WORLD: &str = "A data pack goes into a world, and there is none here.";
    pub const DOWNLOAD_TO: &str = "Download into";
    pub const WORLD_NOTE: &str = "The archive of the world is downloaded, not unpacked.";
    pub const RUNNING: &str = "The game is running: close it first.";
    pub const NO_FILE: &str = "No version of this project fits the target.";
    pub const PICTURE: &str = "Picture";

    pub fn page_of(page: u32, pages: u64) -> String {
        format!("Page {page} of {pages}")
    }
    pub fn found(count: u64) -> String {
        match count {
            1 => "1 project".into(),
            _ => format!("{count} projects"),
        }
    }
    pub fn downloads(count: u64) -> String {
        match count {
            0..1000 => format!("{count} downloads"),
            1000..1_000_000 => format!("{:.1}k downloads", count as f64 / 1e3),
            _ => format!("{:.1}M downloads", count as f64 / 1e6),
        }
    }
    pub fn installing(name: &str) -> String {
        format!("Installing {name}")
    }
    pub fn installed_into(name: &str, into: &str) -> String {
        format!("Installed {name} into {into}")
    }
    pub fn made_instance(name: &str) -> String {
        format!("Made the instance {name}")
    }
}

// Versions

pub mod versions {
    pub const TABS: [&str; 3] = ["Minecraft", "Mod loaders", "Java"];
    pub const KINDS: [&str; 6] = [
        "Releases",
        "Snapshots",
        "Old beta",
        "Old alpha",
        "Installed",
        "All",
    ];
    pub const FIND: &str = "Find a version";
    pub const RELOAD: &str = "Reload";
    pub const COPY_JSON: &str = "Copy as JSON";
    pub const COPIED: &str = "Copied";
    pub const FREE_SPACE: &str = "Free disk space";
    pub const FROM_JSON: &str = "Install from JSON";
    pub const TYPE: &str = "Type";
    pub const RELEASED: &str = "Released";
    pub const CHANGED: &str = "Changed";
    pub const ADDRESS: &str = "Address";
    pub const JAVA: &str = "Java";
    pub const LOADERS: &str = "Loaders";
    pub const USED_BY: &str = "Used by";
    pub const INSTALLED: &str = "Installed";
    pub const INSTALL: &str = "Install";
    pub const NEW_INSTANCE: &str = "New instance";
    pub const VERIFY: &str = "Verify";
    pub const REPAIR: &str = "Verify and repair";
    pub const REMOVE: &str = "Remove";
    pub const CHOOSE: &str = "Choose a version.";
    pub const NOTHING: &str = "No version matches.";
    pub const NO_LIST: &str = "Only installed versions are shown.";
    pub const SHOW_MORE: &str = "Show more";
    pub const CLIENT: &str = "Client";
    pub const LIBRARIES: &str = "Libraries";
    pub const ASSETS: &str = "Assets";
    pub const SOFT: &str = "Download only missing files";
    pub const JSON_PATH: &str = "Version JSON file";
    pub const JSON_HELP: &str = "The id inside the file names the version.";
    pub const NOT_ABSOLUTE: &str = "Give the whole path of the file.";
    pub const STABLE: &str = "Stable only";
    pub const CORE: &str = "Server core";
    pub const CORE_NOTE: &str = "A server takes its core on the page of the server.";
    pub const NO_BUILDS: &str = "Nothing for this Minecraft version.";
    pub const LOADING: &str = "Loading…";
    pub const RUNTIMES: &str = "Runtimes";
    pub const NEEDS: &str = "Which versions need which";
    pub const MANAGED: &str = "rml";
    pub const SYSTEM: &str = "This computer";
    pub const INSTALL_JAVA: &str = "Install Java";
    pub const BY_NUMBER: &str = "Java number";
    pub const BY_VERSION: &str = "For a Minecraft version";
    pub const PROVIDER: &str = "Provider";
    pub const COMPONENT: &str = "Component (optional)";
    pub const PROVIDERS: [&str; 3] = ["Mojang", "Adoptium (Eclipse Temurin)", "OpenJDK"];
    pub const NO_JAVA: &str = "No Java found";
    pub const NO_JAVA_TEXT: &str =
        "rml installs the right one with a Minecraft version, or you can add one now.";
    pub const FINE: &str = "All files are fine";
    pub const RUNNING: &str = "A game of it is running: close it first.";
    pub const JAVA_RUNNING: &str = "A game is running: close it first.";
    pub const REMOVE_TEXT: &str = "The version and the loaders installed for it are removed. Libraries and assets stay until you free disk space.";
    pub const REMOVE_JAVA_TEXT: &str = "rml installs it again when a version needs it.";

    pub fn java(major: u32) -> String {
        format!("Java {major}")
    }
    pub fn remove_what(name: &str) -> String {
        format!("Remove {name}?")
    }
    pub fn used_by(names: &str) -> String {
        format!("These instances use it and will not start until it is installed again: {names}.")
    }
    pub fn installing(name: &str) -> String {
        format!("Installing {name}")
    }
    pub fn installed(name: &str) -> String {
        format!("Installed {name}")
    }
    pub fn checking(name: &str) -> String {
        format!("Checking {name}")
    }
    pub fn removing(name: &str) -> String {
        format!("Removing {name}")
    }
    pub fn removed(name: &str) -> String {
        format!("Removed {name}")
    }
    pub fn damaged(missing: usize, corrupt: usize, repaired: bool) -> String {
        let after = if repaired { " after the repair" } else { "" };
        format!("{missing} files missing, {corrupt} damaged{after}")
    }
}

// Accounts
pub mod accounts {
    pub const SUBTITLE: &str = "Who you play as";
    pub const ADD: &str = "Add account";
    pub const MICROSOFT: &str = "Microsoft";
    pub const ELY: &str = "Ely.by";
    pub const ELY_BROWSER: &str = "Ely.by in the browser";
    pub const OFFLINE: &str = "Offline name";
    pub const GAME: &str = "Game accounts";
    pub const NO_DEFAULT: &str = "No default account: each instance names its own. Without one, the game starts offline as MusPlayer.";
    pub const DEFAULT: &str = "Default";
    pub const NONE: &str = "No accounts yet";
    pub const NONE_TEXT: &str =
        "Sign in with Microsoft to play on official servers, or use Ely.by or an offline name.";
    pub const SIGN_MS: &str = "Sign in with Microsoft";
    pub const USE_OFFLINE: &str = "Use an offline name";
    pub const FAILED: &str = "The saved accounts could not be read";
    pub const UUID: &str = "UUID";
    pub const LICENSE: &str = "Licence";
    pub const OWNS: &str = "Owns Minecraft";
    pub const NOT_OWNS: &str = "None found";
    pub const NOT_CHECKED: &str = "Not checked";
    pub const SESSION: &str = "Session";
    pub const SESSION_RENEWS: &str = "Saved. Renewed before a launch when it is about to end.";
    pub const SESSION_ENDS: &str = "Saved without a way to renew it: sign in again.";
    pub const SESSION_KEPT: &str = "Saved. Sign in again if the game refuses it.";
    pub const NAME_ONLY: &str = "A name only, without sign-in";
    pub const USED_BY: &str = "Used by";
    pub const NO_INSTANCE: &str = "No instance";
    pub const SET_DEFAULT: &str = "Make default";
    pub const CLEAR_DEFAULT: &str = "No default";
    pub const RENEW: &str = "Renew session";
    pub const USE: &str = "Use for an instance…";
    pub const DELETE: &str = "Delete…";
    pub const DELETE_BUTTON: &str = "Delete";
    pub const OPEN_BROWSER: &str = "Open in browser";
    pub const COPY_CODE: &str = "Copy code";
    pub const COPY_ADDRESS: &str = "Copy address";
    pub const ASKING: &str = "Asking for a code…";
    pub const WAITING: &str = "Waiting for you to confirm in the browser…";
    pub const ENTER_CODE: &str =
        "Open this address in your browser and enter the code. Your password stays there.";
    pub const SIGNING_IN: &str = "Signing in…";
    pub const SIGN_IN: &str = "Sign in";
    pub const LOGIN: &str = "User name or e-mail";
    pub const PASSWORD: &str = "Password";
    pub const TWO_FACTOR: &str = "Two-factor code";
    pub const NEEDS_CODE: &str =
        "This account has two-factor sign-in: enter the code. It is not saved.";
    pub const NEEDS_BOTH: &str = "Enter the name and the password.";
    pub const NO_LICENSE: &str =
        "Signed in, but this account does not own Minecraft: nothing was saved.";
    pub const BAD_ADDRESS: &str = "The address the service gave is not a secure one.";
    pub const NAME: &str = "Player name";
    pub const NAME_HELP: &str = "Official servers refuse offline players.";
    pub const ADD_BUTTON: &str = "Add";
    pub const INSTANCE: &str = "Instance";
    pub const USE_BUTTON: &str = "Use";
    pub const NO_INSTANCES: &str = "There is no instance yet.";
    pub const CHOOSE_INSTANCE: &str = "Choose an instance";
    pub const SITE: &str = "Skin site accounts";
    pub const SITE_ACCOUNT: &str = "Site account";
    pub const NO_SITE: &str = "None";
    pub const NO_SITES: &str = "No account of the site is saved.";
    pub const CURRENT: &str = "Current";
    pub const MAKE_CURRENT: &str = "Make current";
    pub const OPEN_SKINS: &str = "Skins";
    pub const SITE_ABOUT: &str = "A game account signs you in to Minecraft; this signs you in to the ely.by website so that rml can change your skin there. One does not give you the other.";
    pub const SITE_NONE: &str = "Not signed in to the site.";
    pub const SITE_VARIABLE: &str = "The key comes from ELY_COOKIE and is not saved.";
    pub const SITE_LOADING: &str = "Asking ely.by…";
    pub const FROM_BROWSER: &str = "Take from a browser";
    pub const BY_KEY: &str = "Enter a key";
    pub const FORGET: &str = "Forget";
    pub const KEY: &str = "Account key";
    pub const KEY_HELP: &str = "The value of the identity cookie of ely.by.";
    pub const SAVE: &str = "Save";
    pub const BROWSER_TITLE: &str = "Take the login from a browser?";
    pub const BROWSER_TEXT: &str = "rml reads the ely.by cookie of Firefox, Floorp, Chrome or Chromium where you are signed in, checks it with the site and saves it.";
    pub const BROWSER_BUTTON: &str = "Read it";
    pub const FORGET_TITLE: &str = "Forget this account of the Ely.by site?";
    pub fn forget_site(name: &str) -> String {
        format!("The key of {name} is removed. Accounts for the game are not touched.")
    }
    pub const SITE_SAVED: &str = "Signed in to the skin site";
    pub const SITE_FORGOTTEN: &str = "The login of the site is forgotten";
    pub const ADVANCED: &str = "Advanced";
    pub const MACHINE: &str = "Microsoft session on this computer";
    pub const MACHINE_ABOUT: &str =
        "Besides saved profiles, rml keeps one Microsoft session for its login commands.";
    pub const MACHINE_SAVED: &str = "Session saved";
    pub const MACHINE_NONE: &str = "No session";
    pub const MACHINE_REFRESH: &str = "Refresh session";
    pub const MACHINE_DATA: &str = "Get profile and save it";
    pub const MACHINE_LOGOUT: &str = "Log out on this computer…";
    pub const LOGOUT_TITLE: &str = "Log out on this computer?";
    pub const LOGOUT_TEXT: &str = "The Microsoft session file is removed. Saved profiles stay.";
    pub const LOGOUT_BUTTON: &str = "Log out";
    pub const LOGGED_OUT: &str = "Logged out on this computer";
    pub const REFRESHED: &str = "The session was refreshed";
    pub const PATCH: &str = "Install the Ely.by patch";
    pub const PATCH_ABOUT: &str = "authlib-injector lets the game use Ely.by skins and servers.";
    pub const PATCHING: &str = "Installing the Ely.by patch";
    pub const PATCHED: &str = "The Ely.by patch is installed";

    pub fn instances(count: usize) -> String {
        match count {
            0 => "not used".into(),
            1 => "1 instance".into(),
            n => format!("{n} instances"),
        }
    }
    pub fn delete_title(provider: &str, name: &str) -> String {
        match provider {
            "offline" => format!("Forget the offline name {name}?"),
            _ => format!("Delete the {provider} account {name}?"),
        }
    }
    pub fn delete_text(provider: &str, instances: &str) -> String {
        let text = match provider {
            "offline" => "The name is removed from this list.".into(),
            _ => format!(
                "The saved {provider} profile is removed from this computer. The account itself stays."
            ),
        };
        match instances {
            "" => text,
            _ => format!("{text} These instances name it: {instances}."),
        }
    }
    pub fn deleted(name: &str) -> String {
        format!("{name} deleted")
    }
    pub fn deleting(name: &str) -> String {
        format!("Deleting {name}")
    }
    pub fn signed_in(name: &str) -> String {
        format!("Signed in as {name}")
    }
    pub fn renewed(name: &str) -> String {
        format!("The session of {name} is up to date")
    }
    pub fn now_default(name: &str) -> String {
        format!("{name} is the default account")
    }
    pub fn now_used(instance: &str, name: &str) -> String {
        format!("{instance} plays as {name}")
    }
    pub fn worn(id: u64) -> String {
        format!("Wears skin {id}")
    }
}

/// How a saved account of the skin site is called.
pub fn site_name(name: &str) -> String {
    if rmlib::extra::ely::skins::is_unnamed_site(name) {
        format!("Unnamed account {name}").trim_end().into()
    } else {
        crate::shared::text::sanitize(name)
    }
}

// Skins
pub mod skins {
    pub const ACCOUNT: &str = "Site account";
    pub const WORN_NOW: &str = "Worn now";
    pub const DRAG: &str = "Drag to turn, scroll to zoom";
    pub const SUBTITLE: &str = "Your skin on ely.by";
    pub const UPLOAD: &str = "Upload skin";
    pub const CATALOGUE: &str = "Catalogue";
    pub const MINE: &str = "Uploaded by me";
    pub const WARDROBE: &str = "Wardrobe";
    pub const WORN: &str = "Worn now";
    pub const SIGNED_OUT: &str = "Not signed in to the skin site.";
    pub const SIGNED_OUT_TEXT: &str = "You can browse and download. Wearing, uploading and your own lists need the ely.by website login, on the page Accounts.";
    pub const ACCOUNTS: &str = "Accounts";
    pub const TAG: &str = "Tag";
    pub const UPLOADER: &str = "Uploader";
    pub const ANY_KIND: &str = "Any kind";
    pub const ANY_MODEL: &str = "Any model";
    pub const ANY_COLOR: &str = "Any colour";
    pub const CLASSIC: &str = "Classic";
    pub const SLIM: &str = "Slim";
    pub const OLD: &str = "Old (64×32)";
    pub const BEST: &str = "Best";
    pub const NEWEST: &str = "Newest";
    pub const SENSITIVE: &str = "Sensitive";
    pub const CLEAR: &str = "Clear search";
    pub const NONE: &str = "No skins here";
    pub const NONE_TEXT: &str = "Change the tag, kind or colour, or clear the search.";
    pub const FAILED: &str = "ely.by did not answer as expected";
    pub const NEEDS_LOGIN: &str = "This list needs the login of the skin site.";
    pub const PREVIOUS: &str = "Previous";
    pub const NEXT: &str = "Next";
    pub const NO_NAME_SEARCH: &str = "The site has no search by skin name.";
    pub const CHOOSE: &str = "Choose a skin to see it.";
    pub const OUTER: &str = "Outer layer";
    pub const MODEL: &str = "Model";
    pub const KIND: &str = "Kind";
    pub const WORN_BY: &str = "Worn by";
    pub const VIEWS: &str = "Views";
    pub const TAGS: &str = "Tags";
    pub const NAME: &str = "Name";
    pub const DESCRIPTION: &str = "Description";
    pub const BY: &str = "Uploaded by";
    pub const WEAR: &str = "Wear";
    pub const TAKE_OFF: &str = "Take off";
    pub const DOWNLOAD: &str = "Download…";
    pub const EDIT: &str = "Edit…";
    pub const DELETE: &str = "Delete…";
    pub const DELETE_BUTTON: &str = "Delete";
    pub const DELETE_TEXT: &str =
        "The skin is removed from ely.by for good. A skin that is worn cannot be deleted.";
    pub const TAKE_OFF_TITLE: &str = "Take off the skin?";
    pub const TAKE_OFF_TEXT: &str = "Your account wears none afterwards. The skin is not deleted.";
    pub const WEAR_TEXT: &str = "The skin your account wears on ely.by is changed.";
    pub const FILE: &str = "PNG file";
    pub const FILE_HELP: &str = "A skin of 64×64 or 64×32 pixels, at most 192 KiB.";
    pub const CHECK: &str = "Check";
    pub const UPLOAD_BUTTON: &str = "Upload";
    pub const SAVE_AS: &str = "Save as";
    pub const SAVE: &str = "Save";
    pub const CONVERT: &str = "Convert to the old 64×32 layout";
    pub const OVERWRITE_TITLE: &str = "Replace the file?";
    pub const REPLACE: &str = "Replace";
    pub const UPLOADING: &str = "Uploading the skin";
    pub const NOT_YOURS: &str =
        "Uploaded; this image already belongs to another user, so you can wear it but not edit it";
    pub const EDITED: &str = "The skin is saved";
    pub const EDIT_TITLE: &str = "Edit the skin";
    pub const TAGS_HELP: &str = "Up to five, separated by commas.";
    pub const COLORS: [(&str, &str); 7] = [
        ("Blue", "3b6fd4"),
        ("Green", "3f9a4a"),
        ("Orange", "d98a2b"),
        ("Purple", "8a52c4"),
        ("Red", "c24040"),
        ("Teal", "2f9d8f"),
        ("Grey", "808080"),
    ];

    pub fn wear_title(id: u64) -> String {
        format!("Wear skin {id}?")
    }
    pub fn delete_title(id: u64) -> String {
        format!("Delete skin {id} from ely.by?")
    }
    pub fn changed(previous: Option<u64>, now: Option<u64>) -> String {
        let name = |id: Option<u64>| id.map_or("none".into(), |id: u64| id.to_string());
        format!("Skin changed: {} -> {}", name(previous), name(now))
    }
    pub fn changing() -> &'static str {
        "Changing the skin"
    }
    pub fn deleted(id: u64) -> String {
        format!("Skin {id} deleted")
    }
    pub fn uploaded(id: u64) -> String {
        format!("Skin {id} uploaded")
    }
    pub fn saved(path: &str) -> String {
        format!("Saved {path}")
    }
    pub fn exists(path: &str) -> String {
        format!("{path} exists already.")
    }
    pub fn checked(width: u32, height: u32, bytes: usize) -> String {
        let odd = if (width, height) != (64, 64) && (width, height) != (64, 32) {
            ": ely.by may reject this size"
        } else {
            ""
        };
        format!(
            "{width}×{height}, {}{odd}",
            crate::shared::size(bytes as u64)
        )
    }
    pub fn page(page: u32, pages: u32) -> String {
        format!("Page {page} of {pages}")
    }
}

// Logs
pub mod logs {
    pub const SUBTITLE: &str = "What the game wrote, and why it stopped";
    pub const ANALYSIS: &str = "Crash analysis";
    pub const LAUNCHER: &str = "Launcher log";
    pub const GAME: &str = "Game log";
    pub const REPORT: &str = "Crash report";
    pub const SEARCH: &str = "Search this log";
    pub const NO_MATCH: &str = "No match";
    pub const PREVIOUS: &str = "Previous match";
    pub const NEXT: &str = "Next match";
    pub const FOLLOW: &str = "Follow";
    pub const RELOAD: &str = "Reload the logs";
    pub const ANALYSE_FILE: &str = "Analyse a file…";
    pub const COPY: &str = "Copy what is shown";
    pub const OPEN_FOLDER: &str = "Open logs folder";
    pub const NONE: &str = "No logs yet";
    pub const NONE_TEXT: &str = "Make an instance or add a game folder first.";
    pub const NEVER: &str = "No log or crash report: start the game first.";
    pub const FAILED: &str = "The log could not be read";
    pub const UNKNOWN: &str = "The cause is unknown";
    pub const UNKNOWN_TEXT: &str = "Or the game did not crash.";
    pub const HINTS: &str = "Hints that may be unrelated";
    pub const SUSPECTS: &str = "Mods in the stack trace, not necessarily at fault";
    pub const EVIDENCE: &str = "Evidence";
    pub const MODS: &str = "Mods";
    pub const FIX: &str = "Fix";
    pub const READ: &str = "Read";
    pub const FILE: &str = "Log or crash report";
    pub const FILE_HELP: &str = "The path of one file to analyse.";
    pub const ANALYSE: &str = "Analyse";

    pub fn matched(at: usize, total: usize) -> String {
        format!("{at} of {total}")
    }
    pub fn confidence(word: &str) -> String {
        format!("{word} confidence")
    }
}

// Clean up
pub mod clean {
    pub const SUBTITLE: &str = "Remove shared files that nothing needs";
    pub const COPY_JSON: &str = "Copy as JSON";
    pub const AGAIN: &str = "Look again";
    pub const BUSY: &str = "Something is being installed or changed.";
    pub const BUSY_TEXT: &str = "Cleaning waits until it is finished.";
    pub const CAN_BE_FREED: &str = "Can be freed";
    pub const PREVIEW: &str = "This is a preview. Nothing has been removed.";
    pub const WOULD: &str = "Would be removed";
    pub const KEPT: &str = "Kept, and why";
    pub const LEFT: &str = "Left alone";
    pub const NOTHING: &str = "Nothing to remove";
    pub const NOTHING_TEXT: &str = "Every shared file is in use.";
    pub const FAILED: &str = "Nothing could be planned";
    pub const CLEANING: &str = "Removing unused files";
    pub const FAILED_ITEMS: &str = "Could not be removed";
    pub const BUTTON: &str = "Remove";
    pub const KEPT_ROWS: [(&str, &str); 3] = [
        (
            "Forge, OptiFine and other custom versions",
            "They cannot be downloaded again.",
        ),
        (
            "Java runtimes in use",
            "A version, instance or server needs them.",
        ),
        (
            "Instances, servers, worlds, accounts, snapshots and ~/.minecraft",
            "They are never touched.",
        ),
    ];

    pub fn category(id: &str) -> &'static str {
        match id {
            "versions" => "Versions",
            "loader_profiles" => "Loader profiles",
            "libraries" => "Libraries",
            "natives" => "Natives",
            "assets" => "Assets",
            "java" => "Java runtimes",
            _ => "Unfinished downloads",
        }
    }
    pub fn also_versions(size: &str) -> String {
        format!(
            "Also remove versions and loaders that no instance uses ({size} more). You may still start them by hand."
        )
    }
    pub fn items(count: usize) -> String {
        match count {
            1 => "1 item".into(),
            n => format!("{n} items"),
        }
    }
    pub fn more(count: usize) -> String {
        format!("and {count} more")
    }
    pub fn remove(size: &str) -> String {
        format!("Remove {size}…")
    }
    pub fn title(size: &str) -> String {
        format!("Remove {size}?")
    }
    pub fn text(count: usize, list: &str) -> String {
        format!(
            "Unused shared files and folders are deleted: {count} of them ({list}). They are downloaded again if a version needs them later."
        )
    }
    pub fn freed(size: &str, count: usize) -> String {
        format!("{size} freed, {count} items removed")
    }
    pub fn failures(count: usize) -> String {
        format!("{count} items could not be removed")
    }
}

// First run
pub mod welcome {
    pub const TITLE: &str = "Welcome";
    pub const ABOUT: &str = "A launcher for Minecraft Java Edition. Four short steps: skip any of them, everything can be changed later. Nothing is written until you finish.";
    pub const SKIP_ALL: &str = "Skip setup";
    pub const STEPS: [&str; 4] = ["Folders", "Account", "Look", "First instance"];
    pub const FOLDERS: &str = "Where files go";
    pub const FOLDERS_ABOUT: &str = "rml creates its settings file, sample themes and icons, and uses one folder for everything it downloads.";
    pub const ROOT: &str = "Main folder";
    pub const ROOT_HELP: &str = "Each folder can be set on its own later, under Settings.";
    pub const ROOT_WRONG: &str = "Give a full path or one that starts with ~.";
    pub const CHECK: &str = "Check this computer";
    pub const WRITABLE: &str = "The folder can be written.";
    pub const NOT_WRITABLE: &str = "The folder cannot be written.";
    pub const NO_JAVA: &str = "No Java found: rml installs one with the game.";
    pub const ACCOUNT: &str = "Who plays";
    pub const ACCOUNT_ABOUT: &str = "Sign in after the setup, or just pick a name.";
    pub const MICROSOFT: &str = "Sign in with Microsoft when I finish";
    pub const NAME: &str = "Or an offline name";
    pub const NAME_HELP: &str = "Official servers refuse it.";
    pub const LOOK: &str = "Pick a theme";
    pub const LOOK_ABOUT: &str = "It shows at once. More under Appearance.";
    pub const DARK: &str = "Dark";
    pub const LIGHT: &str = "Light";
    pub const SYSTEM: &str = "As the system";
    pub const INSTANCE: &str = "Your first instance";
    pub const INSTANCE_ABOUT: &str = "An instance is a separate game with its own version, mods and worlds. The game is downloaded when you first play it.";
    pub const INSTANCE_NAME: &str = "Name";
    pub const VERSION: &str = "Minecraft version";
    pub const LOADER: &str = "Mod loader";
    pub const VANILLA: &str = "None (vanilla)";
    pub const NO_VERSIONS: &str = "The version list did not load. Check your connection, or skip and create an instance later.";
    pub const LOADING: &str = "Loading the version list…";
    pub const BACK: &str = "Back";
    pub const SKIP: &str = "Skip";
    pub const NEXT: &str = "Next";
    pub const FINISH: &str = "Create and finish";
    pub const SKIP_FINISH: &str = "Skip and finish";
    pub const SETTING_UP: &str = "Setting up";
    pub const COMPLETIONS_ABOUT: &str = "Shell completions: run this, with bash, zsh or fish.";
    pub const COMPLETIONS: &str = "rml completions bash";

    pub fn java(found: &str) -> String {
        format!("Java found: {found}.")
    }
}

// Your own servers
pub mod hosting {
    pub const CARE: &str = "Needs attention";
    pub const FRIENDS: &str = "Let friends join…";
    pub const FRIENDS_HERE: &str = "On this computer";
    pub const FRIENDS_HOME: &str = "In your home network";
    pub const FRIENDS_CLOSED: &str = "Not yet: the server listens only on this computer. After it is \
        opened, restart the server.";
    pub const FRIENDS_OPEN: &str = "Open it to every network";
    pub const FRIENDS_FIREWALL: &str = "The firewall of this computer has to let Java through.";
    pub const FRIENDS_FAR: &str = "Over the internet";
    pub const FRIENDS_VPN: &str = "Some providers give no public address of your own. A VPN that puts \
        you and your friends in one network works then, and needs no open port.";
    pub const FRIENDS_ACCOUNTS: &str = "A server that does not check accounts lets anyone in under any \
        name. Use the whitelist if you turn that off.";
    pub const CHECK_ACCOUNTS: &str = "Check accounts";
    pub const BACK_UP_WORLD: &str = "Back up the world";
    pub const QUICK: &str = "Commands";
    pub const QUICK_LIST: &str = "Who is online";
    pub const QUICK_SAVE: &str = "Save the world";
    pub const QUICK_SAY: &str = "Say to all…";
    pub const QUICK_DAY: &str = "Make it day";
    pub const QUICK_CLEAR: &str = "Clear the weather";
    pub const QUICK_RELOAD: &str = "Reload data packs";
    pub const QUICK_HELP: &str = "All commands";

    pub fn friends_of(name: &str) -> String {
        format!("Let friends join {name}")
    }

    pub fn friends_forward(port: u16) -> String {
        format!(
            "In the settings of your router, forward TCP port {port} to this computer. Then give \
             friends your public address."
        )
    }

    pub fn setting(key: &str) -> String {
        format!("Changing {key}")
    }

    pub fn was_set(key: &str) -> String {
        format!("{key} is changed; a running server uses it after a restart")
    }

    pub const NEW: &str = "New server";
    pub const FILTER: &str = "Filter";
    pub const YOURS: &str = "Your servers";
    pub const JOINED: &str = "Servers you play on";
    pub const JOINED_TEXT: &str = "Saved in the multiplayer list of your instances";
    pub const GOES_ON: &str = "Servers go on when you close the launcher, until you stop them. \
        They do not start by themselves when the computer does.";
    pub const NONE: &str = "No servers of your own yet";
    pub const NONE_TEXT: &str = "A server runs on this computer and friends join it. It can be \
        plain Minecraft, or run mods or plugins.";
    pub const UNREADABLE: &str = "The servers could not be read";
    pub const ONE_UNREADABLE: &str = "This server could not be read";
    pub const HIDDEN_ENTRY: &str = "hidden in the game";

    pub const START: &str = "Start";
    pub const START_AGAIN: &str = "Start again";
    pub const RESTART: &str = "Restart";
    pub const KILL: &str = "End by force…";
    pub const KILL_BUTTON: &str = "End by force";
    pub const DELETE: &str = "Delete…";
    pub const DELETE_BUTTON: &str = "Delete server";
    pub const OPEN: &str = "Open";
    pub const FOLDER: &str = "Open the folder";
    pub const JOIN: &str = "Join";
    pub const PLAY_JOIN: &str = "Play and join";
    pub const EULA_TITLE: &str = "Accept the Minecraft EULA?";
    pub const EULA_TEXT: &str = "Mojang asks for it before a server may run. Read it at \
        https://aka.ms/MinecraftEULA and accept it only if you agree.";
    pub const EULA_BUTTON: &str = "I accept, start";
    pub const STOP_BUTTON: &str = "Stop server";

    pub const STOPPED: &str = "Stopped";
    pub const STARTING: &str = "Starting";
    pub const RUNNING: &str = "Running";
    pub const STOPPING: &str = "Stopping";
    pub const CRASHED: &str = "Crashed";
    pub const ORPHANED: &str = "Orphaned";
    pub const UNKNOWN: &str = "Unknown";
    pub const ORPHAN_TEXT: &str = "The process that controls this server is gone. Its Java still \
        runs and takes no commands. End it by force, then start it again.";
    pub const OPEN_WARNING: &str = "Anyone who reaches this server can join under any name, also \
        that of an operator: it does not check accounts and is open to the network.";
    pub const NEEDS_STOP: &str = "Stop the server first.";
    pub const WAIT: &str = "Wait until the last command is done.";

    pub fn stop_what(name: &str) -> String {
        format!("Stop {name}?")
    }

    pub fn restart_what(name: &str) -> String {
        format!("Restart {name}?")
    }

    pub fn gone(players: &str) -> String {
        format!("{players} will be disconnected. The world is saved first.")
    }

    pub fn kill_what(name: &str) -> String {
        format!("End {name} by force?")
    }

    pub const KILL_TEXT: &str =
        "Its Java is ended without being waited for. What the world has not saved yet is lost.";

    pub fn delete_what(name: &str) -> String {
        format!("Delete {name}?")
    }

    pub const DELETE_TEXT: &str = "Its folder is deleted, with the worlds, their backups, the \
        settings and the logs. This cannot be undone.";

    pub fn deleting(name: &str) -> String {
        format!("Deleting {name}")
    }

    pub fn deleted(name: &str) -> String {
        format!("Deleted {name}")
    }

    pub fn failed(name: &str, text: &str) -> String {
        format!("{name}: {text}")
    }

    pub fn online(count: usize, max: &str) -> String {
        format!("{count} of {max} online")
    }

    pub fn exit(exit: &str) -> String {
        format!("Ended: {exit}")
    }

    pub fn join_from(instance: &str, address: &str) -> String {
        format!("{address} · {instance}")
    }

    // One server
    pub const TAB_CONSOLE: &str = "Console";
    pub const TAB_PLAYERS: &str = "Players";
    pub const TAB_SETTINGS: &str = "Settings";
    pub const TAB_WORLD: &str = "World";
    pub const TAB_MODS: &str = "Mods";
    pub const TAB_PLUGINS: &str = "Plugins";

    pub fn waits(changes: &str) -> String {
        format!("Used after a restart: {changes}")
    }

    pub const WAITS_UNKNOWN: &str = "Changes may need a restart to be used.";

    // Console
    pub const FIND_LINES: &str = "Search the console";
    pub const ALL: &str = "All";
    pub const WARNINGS: &str = "Warnings";
    pub const ERRORS: &str = "Errors";
    pub const THIS_START: &str = "Last start";
    pub const START_BEFORE: &str = "The one before";
    pub const COMMAND: &str = "Command, without /";
    pub const COMMAND_OFF: &str = "Start the server to send commands";
    pub const COMMAND_BEFORE: &str = "This is the output of an earlier start";
    pub const SEND: &str = "Send";
    pub const NO_OUTPUT: &str = "No output yet.";
    pub const ADDRESS: &str = "Address";
    pub const ONLY_HERE: &str = "Only this computer can join.";
    pub const FOR_NETWORK: &str = "For computers in your network.";
    pub const PUBLIC: &str = "Show public address (asks api.ipify.org)";
    pub const PUBLIC_ASKING: &str = "Asking api.ipify.org…";
    pub const PUBLIC_TEXT: &str =
        "For players from the internet, if your router forwards the port.";
    pub const COPY: &str = "Copy";
    pub const THIS_RUN: &str = "This run";
    pub const PLAYERS: &str = "Players";
    pub const NOBODY: &str = "Nobody is online.";
    pub const WHILE_RUNNING: &str = "Shown while the server runs.";
    pub const PROCESS: &str = "Process";
    pub const RESTARTS: &str = "Restarts";
    pub const MEMORY: &str = "Memory";

    pub fn found(count: usize) -> String {
        match count {
            1 => "1 line".into(),
            n => format!("{n} lines"),
        }
    }

    // Players
    pub const ONLINE: &str = "Online";
    pub const WHITELIST: &str = "Whitelist";
    pub const OPERATORS: &str = "Operators";
    pub const BANS: &str = "Bans";
    pub const PLAYER_NAME: &str = "Player name";
    pub const NAME_OR_IP: &str = "Player name or IP address";
    pub const REASON: &str = "Reason, optional: the player sees it";
    pub const ADD: &str = "Add";
    pub const KICK: &str = "Kick";
    pub const BAN: &str = "Ban";
    pub const MAKE_OP: &str = "Make operator";
    pub const DEOP: &str = "Remove operator";
    pub const PARDON: &str = "Unban";
    pub const REMOVE: &str = "Remove";
    pub const EMPTY_LIST: &str = "Empty.";
    pub const LISTS_STOPPED: &str =
        "The server does not run: you can take entries off the lists, adding needs it running.";
    pub const SENT: &str = "Sent; the console shows the answer";
    pub const REMOVED: &str = "Removed from the list";

    pub fn op_what(name: &str) -> String {
        format!("Make {name} an operator?")
    }

    pub const OP_TEXT: &str =
        "Operators can use every command, also stop the server and ban others.";

    pub fn ban_what(name: &str) -> String {
        format!("Ban {name}?")
    }

    pub const BAN_TEXT: &str = "They cannot join any more until you take the ban back.";

    // Settings
    pub const LAUNCH_SETTINGS: &str = "This computer";
    pub const PROPERTIES: &str = "All of server.properties";
    pub const RAM: &str = "Memory";
    pub const RAM_HELP: &str = "Such as 4G or 512M. Empty: 4G.";
    pub const JAVA: &str = "Java";
    pub const JAVA_HELP: &str =
        "A runtime name, a path or a command. Empty: the one the version needs.";
    pub const JVM: &str = "More arguments for Java";
    pub const AUTO_RESTART: &str = "Start again after a crash, at most 3 times in 10 minutes";
    pub const KEEP: &str = "Back up before each start, keep";
    pub const KEEP_HELP: &str = "How many of these backups to keep. Empty is off.";
    pub const ICON: &str = "Icon";
    pub const SEARCH_PROPERTIES: &str = "Search server.properties";
    pub const HIDDEN: &str = "hidden";
    pub const SHOW: &str = "Show";
    pub const HIDE: &str = "Hide";
    pub const NEW_SECRET: &str = "Type to replace";
    pub const DEFAULT: &str = "Put the default back";
    pub const SAVE: &str = "Save";
    pub const DISCARD: &str = "Discard";
    pub const SAVED: &str = "Settings saved";
    pub const BAD_PORT: &str = "A port is a number from 1 to 65535";
    pub const BAD_KEEP: &str = "A number above zero, or empty";
    pub const PROGRAM: &str = "Program";
    pub const CHANGE: &str = "Core, build or version…";
    pub const CHANGE_TITLE: &str = "Core, build and version";
    pub const CHANGE_TEXT: &str =
        "The world is backed up first. Mods and plugins stay where they are.";
    pub const CHANGE_BUTTON: &str = "Back up and change";
    pub const CORE: &str = "Core";
    pub const VERSION: &str = "Minecraft version";
    pub const BUILD: &str = "Build";
    pub const NEWEST: &str = "Newest stable";
    pub const BUILDS_LOADING: &str = "Looking for builds…";
    pub const NO_BUILD: &str = "No build for this version";
    pub const DOWNGRADE: &str = "Allow an older version: it may damage the world";
    pub const DOWNLOADING: &str = "Downloading the server";
    pub const LIBRARIES: &str = "Libraries of the server";
    pub const INSTALLER: &str = "Running the installer";

    pub fn saving(name: &str) -> String {
        format!("Saving the settings of {name}")
    }

    pub fn changing(name: &str) -> String {
        format!("Changing {name}")
    }

    pub fn changed(name: &str, version: &str) -> String {
        format!("{name} is now on Minecraft {version}")
    }

    // World
    pub const BACKUPS: &str = "Backups";
    pub const BACK_UP: &str = "Back up now";
    pub const KEEP_NEWEST: &str = "Keep only the newest (empty: all)";
    pub const RESTORE: &str = "Restore…";
    pub const RESTORE_BUTTON: &str = "Restore";
    pub const NO_BACKUPS: &str = "No backups yet.";
    pub const RESTORE_TEXT: &str = "The present world is backed up, then replaced.";
    pub const PRUNE_TITLE: &str = "Delete older backups?";
    pub const PRUNE_BUTTON: &str = "Back up and delete";
    pub const DATAPACKS: &str = "Data packs";
    pub const PACK_PATH: &str = "Path to a .zip, or a Modrinth slug";
    pub const PACK_PATH_HELP: &str = "A running server needs a reload afterwards.";
    pub const RELOAD: &str = "Reload";
    pub const NO_PACKS: &str = "No data packs. They change recipes, loot or the world.";
    pub const NO_DATAPACKS_HERE: &str = "This version has no data packs.";
    pub const DELETE_FILE_BUTTON: &str = "Delete";
    pub const FILE_TEXT: &str = "The file is deleted. This cannot be undone.";

    pub fn restore_what(backup: &str) -> String {
        format!("Restore the backup {backup}?")
    }

    pub fn prune_text(keep: u32) -> String {
        format!("All backups but the {keep} newest are deleted. This cannot be undone.")
    }

    pub fn backing_up(name: &str) -> String {
        format!("Backing up {name}")
    }

    pub fn backed_up(id: &str, removed: usize) -> String {
        match removed {
            0 => format!("Backed up as {id}"),
            n => format!("Backed up as {id}; {n} older deleted"),
        }
    }

    pub fn restoring(name: &str) -> String {
        format!("Restoring {name}")
    }

    pub const RESTORED: &str = "The world is restored";

    pub fn adding(what: &str) -> String {
        format!("Adding {what}")
    }

    pub fn added(what: &str) -> String {
        format!("Added {what}")
    }

    pub fn delete_file(name: &str) -> String {
        format!("Delete {name}?")
    }

    // Mods or plugins
    pub const ADD_FILE: &str = "Add a file";
    pub const JAR_PATH: &str = "Path to a .jar file";
    pub const UPGRADE: &str = "Upgrade…";
    pub const PLAN_TITLE: &str = "Upgrades";
    pub const PLANNING: &str = "Looking for upgrades…";
    pub const UP_TO_DATE: &str = "Everything is up to date.";
    pub const APPLY: &str = "Upgrade";
    pub const ANYWAY: &str = "Upgrade despite the problems";
    pub const FIND: &str = "Find on Modrinth";
    pub const NO_CONTENT: &str = "Nothing here yet.";
    pub const VANILLA: &str = "Vanilla takes no mods or plugins";
    pub const VANILLA_TEXT: &str = "Data packs work: they are under World. For mods or plugins, \
        let the server run on another core under Settings.";
    pub const NOT_JAR: &str = "Give the full path of a .jar file.";
    pub const ON: &str = "On";

    pub fn exists(name: &str) -> String {
        format!("{name} is already there")
    }

    pub fn unknown_files(count: usize) -> String {
        format!("{count} files Modrinth does not know stay as they are.")
    }

    pub fn upgraded(upgraded: usize, added: usize) -> String {
        format!("Upgraded {upgraded}, added {added}; a server that runs needs a restart")
    }

    pub fn upgrading(name: &str) -> String {
        format!("Upgrading {name}")
    }

    // New server
    pub const WANT: &str = "What do you want to run?";
    pub const PLAIN: &str = "Plain Minecraft";
    pub const MODS: &str = "Mods";
    pub const PLUGINS: &str = "Plugins";
    pub const FROM_PACK: &str = "From an .mrpack";
    pub const PACK_FILE: &str = "Path to the .mrpack file";
    pub const PACK_HELP: &str = "The pack names the version and the loader.";
    pub const NAME: &str = "Name";
    pub const PACK_NAME_HELP: &str = "Empty: the name of the pack.";
    pub const NAME_AND_ICON: &str = "Name and icon";
    pub const CONNECT: &str = "Who can connect, and memory";
    pub const LOCAL: &str = "Only this computer";
    pub const EVERY: &str = "Every network";
    pub const ONE: &str = "One address";
    pub const ONE_HELP: &str = "An IP address or host name of this computer";
    pub const PORT: &str = "Port";
    pub const RULES: &str = "World and rules";
    pub const GAMEMODE: &str = "Game mode";
    pub const DIFFICULTY: &str = "Difficulty";
    pub const MAX_PLAYERS: &str = "Players at most";
    pub const SEED: &str = "Seed, optional";
    pub const ADVANCED: &str = "Advanced";
    pub const MOTD: &str = "Text in the server list";
    pub const WHITE_LIST: &str = "Only players on the whitelist may join";
    pub const ACCOUNTS: &str = "Players need a Minecraft account";
    pub const OTHER: &str = "Other lines of server.properties, KEY=VALUE";
    pub const EULA: &str = "I accept the Minecraft EULA";
    pub const EULA_WHY: &str = "Mojang asks for it before a server may run.";
    pub const EULA_LINK: &str = "Copy the link to the EULA";
    pub const EULA_NEEDED: &str = "Accept the EULA to create the server";
    pub const CREATE: &str = "Create server";
    pub const FORWARD: &str =
        "Players from the internet need your router to forward the port to this computer.";
    pub const LOG4SHELL: &str =
        "Minecraft 1.7 to 1.18 has the Log4Shell hole; rml closes it at every start.";
    pub const FOLIA: &str = "Most plugins do not support Folia: only those made for it work.";
    pub const VERSIONS_FAILED: &str = "The list of versions did not load: type the version.";
    pub const BAD_NAME: &str = "Give the server a name.";
    pub const BAD_VERSION: &str = "Choose a Minecraft version.";
    pub const BAD_LINE: &str = "Other lines are written as KEY=VALUE.";
    pub const BAD_ADDRESS: &str = "Give an IP address or a host name.";
    pub const BAD_PACK: &str = "Give the full path of an .mrpack file.";

    pub fn creating(name: &str) -> String {
        format!("Creating {name}")
    }

    pub fn created(name: &str) -> String {
        format!("Created {name}")
    }
}

// Settings
pub mod settings {
    pub const SUBTITLE: &str = "Folders, checks and the launcher itself";
    pub const RELOAD: &str = "Reload";
    pub const FOLDERS: &str = "Folders";
    pub const NOT_MOVED: &str = "Changing a folder does not move files";
    pub const CHANGE: &str = "Change…";
    pub const TO_DEFAULT: &str = "Back to the default folder";
    pub const ENVIRONMENT: &str = "environment";
    pub const READ_ONLY: &str = "not writable";
    pub const MADE_WHEN_NEEDED: &str = "Does not exist yet; made when needed.";
    pub const FOLDER: &str = "Folder";
    pub const NOT_MOVED_HELP: &str = "Files already there or in the old folder are not moved.";
    pub const NOT_ABSOLUTE: &str = "Give the full path, or one that starts with ~.";
    pub const SAVE: &str = "Save";
    pub const SAVED: &str = "Saved to paths.json. Files were not moved.";
    pub const CHECK_SETUP: &str = "Check the setup";
    pub const RUN_CHECK: &str = "Run check";
    pub const NETWORK: &str = "Also reach the Minecraft version list";
    pub const CHECKING: &str = "Checking…";
    pub const OK: &str = "OK";
    pub const WARNING: &str = "Warning";
    pub const REACHED: &str = "Minecraft version list reached";
    pub const NOT_ASKED: &str = "Version list not asked: offline mode is on";
    pub const NETWORK_PART: &str = "Network and more";
    pub const OFFLINE: &str = "Offline mode";
    pub const OFFLINE_ABOUT: &str =
        "Games start without fetching anything or renewing tokens. Shared with rml tui.";
    pub const OPEN_APPEARANCE: &str = "Open Appearance";
    pub const OPEN_CLEAN: &str = "Open Clean up";
    pub const FILE: &str = "Configuration file";
    pub const COPY: &str = "Copy";
    pub const RESTORE: &str = "Restore defaults…";
    pub const RESTORE_TITLE: &str = "Restore the default configuration?";
    pub const RESTORE_TEXT: &str = "This is rml init --force and cannot be undone. paths.json is \
        rewritten, so your own folders are forgotten, and the sample themes and icons are \
        written again. Files in your folders are not touched.";
    pub const RESTORE_BUTTON: &str = "Restore defaults";
    pub const RESTORING: &str = "Restoring the defaults";
    pub const RESTORED: &str = "Defaults restored";
    pub const UNREADABLE: &str = "paths.json is not valid";
    pub const ABOUT: &str = "About";

    pub fn folder(key: &str) -> (&'static str, &'static str) {
        match key {
            "versions_path" => ("Versions", "Minecraft versions"),
            "assets_path" => ("Assets", "Sounds and textures"),
            "libs_path" => ("Libraries", "Libraries of the game"),
            "auth_path" => ("Accounts", "Saved accounts"),
            "runtime_path" => ("Java", "Java runtimes"),
            "servers_path" => ("Servers", "Your own servers"),
            _ => ("Instances", "Instances"),
        }
    }

    pub fn folder_title(name: &str) -> String {
        format!("{name} folder")
    }

    pub fn saving(name: &str) -> String {
        format!("Saving the {name} folder")
    }

    pub fn default_is(path: &str) -> String {
        format!("Default: {path}")
    }

    pub fn overridden(key: &str) -> String {
        let name = key.trim_end_matches("_path").to_uppercase();
        format!("Set by RML_{name}_PATH for this run; paths.json is ignored while it is set.")
    }

    pub fn not_reached(error: &str) -> String {
        format!("Version list not reached: {error}")
    }
}

// Commands
pub mod commands {
    pub const SUBTITLE: &str = "Every command of rml, as a form";
    pub const FIND: &str = "Find a command";
    pub const NONE_MATCHES: &str = "No command matches.";
    pub const ARGUMENTS: &str = "Arguments";
    pub const OUTPUT: &str = "Output";
    pub const OUTPUT_RUNNING: &str = "Output (running)";
    pub const CHOOSE: &str = "Choose a command";
    pub const CHOOSE_TEXT: &str = "Its arguments appear here, with the command line they make.";
    pub const NO_ARGUMENTS: &str = "This command takes no arguments.";
    pub const REQUIRED: &str = "required";
    pub const SUGGEST: &str = "Suggestions";
    pub const NOT_SET: &str = "Not set";
    pub const CLEAR: &str = "Clear fields";
    pub const RUN: &str = "Run";
    pub const RUN_IT: &str = "Run it";
    pub const NOTHING_RAN: &str = "Nothing has run yet";
    pub const BUSY: &str = "A command runs already. Stop it or wait for it.";
    pub const CANNOT_RUN: &str = "Not run";
    pub const IN_TERMINAL: &str = "The command goes on in a terminal window.";
    #[cfg(all(unix, not(target_os = "macos")))]
    pub const NO_TERMINAL: &str = "No terminal was found. Copy the command line and run it in one, \
        or name yours in the variable TERMINAL.";
    pub const NEEDS_TERMINAL: &str =
        "This command asks questions. Copy the command line and run it in a terminal.";
    pub const EXPOSES: &str = "A password or token would be visible to every process in the \
        arguments. Run this one in a terminal.";
    pub const OFFLINE_IP: &str = "Offline mode is on: api.ipify.org is not asked.";

    pub fn default_is(value: &str) -> String {
        format!("Default: {value}")
    }

    pub fn more(count: usize) -> String {
        format!("{count} more: keep typing")
    }

    pub fn confirm_title(command: &str) -> String {
        format!("Run rml {command}?")
    }

    pub fn running(line: &str) -> String {
        format!("Running: {line}")
    }

    pub fn done(line: &str) -> String {
        format!("Done: {line}")
    }

    pub fn failed(line: &str, error: &str) -> String {
        format!("Failed ({error}): {line}")
    }
}

// Appearance
/// Paths: opening, copying and choosing them.
pub mod path {
    pub const OPEN: &str = "Open folder";
    pub const SHOW: &str = "Show in folder";
    pub const COPY: &str = "Copy path";
    pub const COPIED: &str = "Path copied";
    pub const BROWSE: &str = "Browse…";
    pub const FILE: &str = "Choose a file";
    pub const FOLDER: &str = "Choose a folder";
    pub const NO_PICKER: &str = "No file dialog can be opened: xdg-desktop-portal or zenity is missing. Type the path instead.";
    pub const IMAGES: &str = "Images";
    pub const JSON: &str = "JSON files";
    pub const ARCHIVES: &str = "Modpacks and archives";
    pub const JARS: &str = "Mods and plugins";
    pub const ZIPS: &str = "Zip archives";
}

pub mod appearance {
    use crate::gui::prefs::{Font, HomeBlock};

    pub const SUBTITLE: &str = "Changes show at once and are saved.";
    pub const MODE: &str = "Light or dark";
    pub const MODE_ABOUT: &str = "System follows the desktop.";
    pub const DARK: &str = "Dark";
    pub const LIGHT: &str = "Light";
    pub const SYSTEM: &str = "System";
    pub const THEME: &str = "Theme";
    pub const NEW_THEME: &str = "New theme";
    pub const EDIT: &str = "Edit and rename";
    pub const COPY: &str = "Copy";
    pub const DELETE: &str = "Delete";
    pub const DELETED: &str = "Theme deleted";
    pub const NAME: &str = "Name";
    pub const ROLES: &str = "Colours of the theme (also of rml tui)";
    pub const DARK_COLORS: &str = "Only here, dark mode";
    pub const LIGHT_COLORS: &str = "Only here, light mode";
    pub const DERIVED: &str = "derived";
    pub const SAVE_THEME: &str = "Save theme";
    pub const DISCARD: &str = "Discard";
    pub const SAVED: &str = "Theme saved";
    pub const BAD_COLOR: &str = "A colour is written as #rrggbb.";
    pub const USE: &str = "Use";
    pub const IN_USE: &str = "In use";
    pub const IMPORT_THEME: &str = "Import theme…";
    pub const EXPORT_THEME: &str = "Export theme";
    pub const BACKGROUND: &str = "Background";
    pub const EFFECT: &str = "Effect";
    pub const EFFECT_ABOUT: &str = "Stops while the window is not focused.";
    pub const OFF: &str = "Off";
    pub const MOTION: &str = "Motion";
    pub const MOTION_ABOUT: &str = "Effects stand still.";
    pub const LESS_MOTION: &str = "Less motion";
    pub const PICTURE: &str = "Picture";
    pub const PICTURE_ABOUT: &str = "Behind the window.";
    pub const CHOOSE_PICTURE: &str = "Choose picture…";
    pub const REMOVE_PICTURE: &str = "Remove";
    pub const DIM: &str = "Dimming";
    pub const DIM_ABOUT: &str = "How much of the picture is covered.";
    pub const SHAPE: &str = "Text and shape";
    pub const FONT: &str = "Font";
    pub const FONT_ABOUT: &str = "Of all text.";
    pub const SCALE: &str = "Size of everything";
    pub const SCALE_ABOUT: &str = "Text and controls.";
    pub const DENSITY: &str = "Density";
    pub const DENSITY_ABOUT: &str = "Room between rows and in buttons.";
    pub const COMPACT: &str = "Compact";
    pub const COZY: &str = "Cozy";
    pub const COMFORTABLE: &str = "Comfortable";
    pub const CORNERS: &str = "Corners";
    pub const CORNERS_ABOUT: &str = "0 is square, like a block.";
    pub const NAVIGATION: &str = "Navigation";
    pub const POSITION: &str = "Position";
    pub const POSITION_ABOUT: &str = "Where the sections are.";
    pub const LEFT: &str = "Left";
    pub const TOP: &str = "Top";
    pub const ICONS: &str = "Icons";
    pub const SECTIONS: &str = "Sections";
    pub const UP: &str = "Move up";
    pub const DOWN: &str = "Move down";
    pub const SHOWN: &str = "Shown";
    pub const HIDDEN: &str = "Hidden";
    pub const HOME: &str = "Home";
    pub const BLOCKS: &str = "Blocks of Home";
    pub const LIBRARY: &str = "Library";
    pub const LIBRARY_ABOUT: &str = "How instances are shown.";
    pub const GRID: &str = "Grid";
    pub const LIST: &str = "List";
    pub const ALL_PREFERENCES: &str = "All preferences";
    pub const EXPORT: &str = "Export…";
    pub const IMPORT: &str = "Import…";
    pub const RESET: &str = "Reset…";
    pub const RESET_TITLE: &str = "Reset the appearance?";
    pub const RESET_TEXT: &str = "Every preference of the window goes back to its default. \
        Theme files are not touched.";
    pub const RESET_BUTTON: &str = "Reset";
    pub const FILE: &str = "File";
    pub const FULL_PATH: &str = "The full path, or one that starts with ~.";
    pub const NEW_FILE: &str = "The full path of a file that does not exist yet.";
    pub const NOT_ABSOLUTE: &str = "Give the full path, or one that starts with ~.";
    pub const OK: &str = "OK";
    pub const EXPORTED: &str = "Exported";
    pub const APPLIED: &str = "Preferences applied";
    pub const NO_NAME: &str = "The theme has no name";
    pub const NO_SUCH_FILE: &str = "There is no such file";

    pub fn font(font: Font) -> &'static str {
        match font {
            Font::Inter => "Inter",
            Font::Manrope => "Manrope",
            Font::Mono => "Monospace",
            Font::System => "System",
        }
    }

    pub fn block(block: HomeBlock) -> &'static str {
        match block {
            HomeBlock::Play => "Play",
            HomeBlock::Instances => "Recently played",
            HomeBlock::Updates => "Updates",
            HomeBlock::Servers => "Your servers",
            HomeBlock::Discover => "Discover",
            HomeBlock::Screenshots => "Screenshots",
        }
    }

    pub fn copy_of(name: &str) -> String {
        format!("{name} copy")
    }

    pub fn delete_title(name: &str) -> String {
        format!("Delete the theme {name}?")
    }

    pub fn delete_text(path: &str) -> String {
        format!("The file {path} is removed. This cannot be undone.")
    }

    pub fn imported(name: &str) -> String {
        format!("Imported the theme {name}")
    }

    pub fn taken(name: &str) -> String {
        format!("There is a theme {name} already")
    }

    pub fn broken(path: &str) -> String {
        format!("Not a theme: {path}")
    }

    pub fn not_written(path: &str, error: &str) -> String {
        format!("{path} was not written: {error}")
    }

    pub fn not_a_picture(path: &str) -> String {
        format!("Not a picture: {path}")
    }
}

// Command palette
pub mod palette {
    pub const OPEN: &str = "Search";
    pub const PLACEHOLDER: &str = "Go to a page, instance, server or action";
    pub const PAGES: &str = "Go to";
    pub const INSTANCES: &str = "Instances";
    pub const SERVERS: &str = "Servers";
    pub const ACTIONS: &str = "Actions";
    pub const THEMES: &str = "Themes";
    pub const MOVE: &str = "Move";
    pub const OPEN_IT: &str = "Open";
    pub const CLOSE: &str = "Close";
    pub const NOTHING_TEXT: &str = "Try the name of a page, an instance, a server or a theme.";

    pub fn nothing(query: &str) -> String {
        format!("Nothing is called \u{201c}{query}\u{201d}")
    }

    pub fn theme(name: &str) -> String {
        format!("Use the theme {name}")
    }

    pub const NEW_INSTANCE: &str = "New instance";
    pub const IMPORT: &str = "Import a modpack";
    pub const NEW_SERVER: &str = "New server";
    pub const LIGHT: &str = "Switch to the light mode";
    pub const DARK: &str = "Switch to the dark mode";
    pub const EFFECTS_ON: &str = "Turn the background effect on";
    pub const EFFECTS_OFF: &str = "Turn the background effect off";
}

// The account menu
pub mod account {
    pub const NONE: &str = "No default account";
    pub const ACCOUNTS: &str = "Accounts";
    pub const SKINS: &str = "Skins";
}
