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
pub const IMPORT_HELP: &str = "A .mrpack, an instance folder or an exported zip.";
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
