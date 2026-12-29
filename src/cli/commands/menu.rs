//! `rml menu`: the settings of the menu inside the game for all games.

use clap::{Subcommand, ValueEnum};
use musutils::types::Status;
use rmlib::extra::ingame::{self, DEFAULT_HOTKEY, HOTKEYS, MenuSettings};

use crate::cli::fail;
use crate::cli::text::{sanitize, sanitize_lines};

pub const OPENGL_HELP: &str = "Use OpenGL for the menu: changes the game's setting, \
preferredGraphicsBackend in options.txt";

#[derive(Subcommand)]
pub enum MenuCommand {
    /// Add the menu to every game that does not say otherwise (recipes, inventory, item, files, configs)
    Enable,
    /// Start games without the menu (the default)
    Disable,
    /// Print the settings
    Show {
        #[arg(short, long, help = "Print JSON")]
        json: bool,
    },
    /// Choose the key a tap of which opens the menu
    Hotkey {
        #[arg(value_parser = hotkeys(), help = "The key (default: rshift, the Right Shift)")]
        key: String,
    },
    /// Make versions that start on Vulkan, where the menu cannot be drawn, use OpenGL
    Opengl {
        #[arg(action = clap::ArgAction::Set, value_name = "BOOL", help = OPENGL_HELP)]
        on: bool,
    },
    /// Put a default back
    Unset {
        #[arg(value_enum, help = "What to put back")]
        key: Key,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Key {
    Enabled,
    Hotkey,
    Opengl,
}

/// The names of [`HOTKEYS`], as a parser that completes and lists them.
pub fn hotkeys() -> clap::builder::PossibleValuesParser {
    clap::builder::PossibleValuesParser::new(HOTKEYS)
}

pub fn handle(command: MenuCommand) {
    let mut settings = ingame::load_global_settings().unwrap_or_else(|e| fail(sanitize_lines(&e)));
    let done = match command {
        MenuCommand::Show { json } => return show(&settings, json),
        MenuCommand::Enable => {
            settings.enabled = Some(true);
            "games start with the menu".to_string()
        }
        MenuCommand::Disable => {
            settings.enabled = Some(false);
            "games start without the menu".to_string()
        }
        MenuCommand::Hotkey { key } => {
            let done = format!("a tap of {key} opens the menu");
            settings.hotkey = Some(key);
            done
        }
        MenuCommand::Opengl { on } => {
            settings.opengl = Some(on);
            if on {
                "games with a choice of graphics are set to OpenGL when started with the menu"
                    .into()
            } else {
                "the graphics setting of games is left alone; what was changed stays".into()
            }
        }
        MenuCommand::Unset { key } => {
            match key {
                Key::Enabled => settings.enabled = None,
                Key::Hotkey => settings.hotkey = None,
                Key::Opengl => settings.opengl = None,
            }
            "the default again".to_string()
        }
    };
    ingame::save_global_settings(&settings).unwrap_or_else(|e| fail(sanitize_lines(&e)));
    println!("{}: {done}", Status::Ok.as_colored_str());
}

fn show(settings: &MenuSettings, json: bool) {
    let enabled = settings.enabled.unwrap_or(false);
    let hotkey = settings.hotkey.as_deref().unwrap_or(DEFAULT_HOTKEY);
    let opengl = settings.opengl.unwrap_or(false);
    if json {
        println!(
            "{}",
            serde_json::json!({"enabled": enabled, "hotkey": hotkey, "opengl": opengl})
        );
    } else {
        println!("enabled: {enabled}");
        println!("hotkey:  {}", sanitize(hotkey));
        println!("opengl:  {opengl} ({OPENGL_HELP})");
    }
}
