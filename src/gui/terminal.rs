//! Commands that ask questions, in a terminal window of their own.

use crate::shared::command::Invocation;
use crate::shared::{Outcome, error, process};

/// Whether it can be handed over: a terminal may drop what is not an argument.
pub fn takes(invocation: &Invocation) -> bool {
    cfg!(any(windows, all(unix, not(target_os = "macos"))))
        && invocation.env.is_empty()
        && invocation.stdin.is_none()
}

/// Terminals and what comes before the command to run in them.
#[cfg(all(unix, not(target_os = "macos")))]
const TERMINALS: [(&str, &[&str]); 11] = [
    ("xdg-terminal-exec", &[]),
    ("kitty", &["-e"]),
    ("alacritty", &["-e"]),
    ("foot", &[]),
    ("ghostty", &["-e"]),
    ("wezterm", &["start", "--"]),
    ("konsole", &["-e"]),
    ("gnome-terminal", &["--"]),
    ("xfce4-terminal", &["-x"]),
    ("x-terminal-emulator", &["-e"]),
    ("xterm", &["-e"]),
];

/// Keeps the window open until what the command said was read.
#[cfg(all(unix, not(target_os = "macos")))]
const SCRIPT: &str = r#""$@"; printf '\nPress Enter to close '; read -r _"#;

#[cfg(all(unix, not(target_os = "macos")))]
fn words(command: &std::process::Command) -> Vec<std::ffi::OsString> {
    let mut words: Vec<std::ffi::OsString> =
        ["sh", "-c", SCRIPT, "sh", "env"].map(Into::into).to_vec();
    // Some terminals run it in a process that does not have our variables
    for (name, value) in command.get_envs() {
        if let Some(value) = value {
            let mut word = name.to_os_string();
            word.push("=");
            word.push(value);
            words.push(word);
        }
    }
    words.push(command.get_program().to_os_string());
    words.extend(command.get_args().map(Into::into));
    words
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn open(invocation: &Invocation) -> Outcome<()> {
    use std::process::{Command, Stdio};
    let mut child = process::rml(invocation).map_err(error)?;
    // Only for output that is read by us
    child.env_remove(crate::cli::commands::versions::install::TUI_PROGRESS);
    let words = words(child.as_std());
    let own = std::env::var("TERMINAL").unwrap_or_default();
    let own = Some(own.trim()).filter(|t| !t.is_empty());
    let known = |name: &str| {
        let base = name.rsplit('/').next().unwrap_or(name);
        let found = TERMINALS.iter().find(|t| t.0 == base);
        found.map_or(&["-e"][..], |t| t.1)
    };
    let own = own.map(|name| (name, known(name)));
    for (name, before) in own.into_iter().chain(TERMINALS) {
        let mut command = Command::new(name);
        command.args(before).args(&words);
        command.stdin(Stdio::null());
        command.stdout(Stdio::null()).stderr(Stdio::null());
        match command.spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || child.wait());
                return Ok(());
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(error(e)),
        }
    }
    Err(crate::gui::strings::commands::no_terminal().into())
}

#[cfg(windows)]
pub fn open(invocation: &Invocation) -> Outcome<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
    let mut child = process::rml(invocation).map_err(error)?;
    child.env_remove(crate::cli::commands::versions::install::TUI_PROGRESS);
    let command = child.as_std_mut().creation_flags(CREATE_NEW_CONSOLE);
    command.spawn().map(drop).map_err(error)
}

#[cfg(not(any(windows, all(unix, not(target_os = "macos")))))]
pub fn open(_: &Invocation) -> Outcome<()> {
    Err(crate::gui::strings::commands::needs_terminal().into())
}

#[cfg(all(test, unix, not(target_os = "macos")))]
mod tests {
    use super::*;

    #[test]
    fn the_command_stays_one_word_for_each_argument() {
        let mut command = std::process::Command::new("printf");
        command
            .args(["%s|", "a b", "$(id)", "'"])
            .env("KEPT", "x y");
        let words = words(&command);
        let mut run = std::process::Command::new(&words[0]);
        run.args(&words[1..]).stdin(std::process::Stdio::null());
        let out = run.output().unwrap().stdout;
        let out = String::from_utf8(out).unwrap();
        assert!(out.starts_with("a b|$(id)|'|"), "{out}");
    }
}
