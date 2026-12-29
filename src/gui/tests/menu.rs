//! The menu inside the game, for all games and for one instance.

use serde_json::{Value, json};

use super::*;
use crate::gui::app::Message;
use crate::gui::pages;
use crate::gui::pages::testing::{
    InstanceMessage, SettingKey, SettingsMessage, SettingsPageMessage,
};
use crate::gui::route::{InstanceTab, Route, Section};

fn stored(path: std::path::PathBuf) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_settings_page_stores_it_for_all_games() {
    let mut bench = Bench::new("{}");
    let file = bench.dir.path().join("config").join("menu.json");
    bench
        .run(Message::Go(Route::Section(Section::Settings)))
        .await;
    let set = |message| Message::Page(pages::Message::Settings(message));
    bench.run(set(SettingsPageMessage::MenuEnabled(true))).await;
    bench.run(set(SettingsPageMessage::MenuHotkey("f8"))).await;
    bench.run(set(SettingsPageMessage::MenuOpengl(true))).await;
    assert_eq!(
        stored(file),
        json!({"enabled": true, "hotkey": "f8", "opengl": true})
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_instance_can_say_otherwise() {
    let mut bench = Bench::new("{}");
    let dir = bench.dir.path().join("instances").join("Zebra");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rml.json"), r#"{ "version_id": "1.21.1" }"#).unwrap();
    let name = "Zebra".to_string();
    let tab = InstanceTab::Settings;
    bench.run(Message::Go(Route::Instance { name, tab })).await;
    let send =
        |message| Message::Page(pages::Message::Instance(InstanceMessage::Settings(message)));
    let set = |key, value: &str| send(SettingsMessage::Set(key, value.into()));
    bench.run(set(SettingKey::Menu, "false")).await;
    bench.run(set(SettingKey::MenuHotkey, "insert")).await;
    bench.run(send(SettingsMessage::Save)).await;
    let config = stored(dir.join("rml.json"));
    assert_eq!(
        config["menu"],
        json!({"enabled": false, "hotkey": "insert"})
    );
    assert_eq!(config["version_id"], "1.21.1");
}
