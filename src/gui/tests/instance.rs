//! The page of an instance: what its tabs do to the files.

use std::io::Write;
use std::path::{Path, PathBuf};

use rmlib::extra::resman::servers::Servers;

use super::Bench;
use crate::gui::app::Message;
use crate::gui::games::Spec;
use crate::gui::pages::testing::{
    ActionMessage, ContentMessage, InstanceMessage, SettingKey, SettingsMessage, SnapshotMessage,
    WorldMessage,
};
use crate::gui::pages::{self};
use crate::gui::pick::NoPicker;
use crate::gui::route::{InstanceTab, Route, Section};
use crate::gui::widgets::feedback::Kind;
use crate::shared::content::ContentKind;

fn archive(path: &Path, name: &str, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    zip.start_file(name, zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(text.as_bytes()).unwrap();
    zip.finish().unwrap();
}

pub fn jar(path: &Path, id: &str, name: &str, version: &str) {
    let text = format!(
        r#"{{ "schemaVersion": 1, "id": "{id}", "name": "{name}", "version": "{version}" }}"#
    );
    archive(path, "fabric.mod.json", &text);
}

fn write(path: PathBuf, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// An instance with something on every tab.
pub fn instance(bench: &Bench, name: &str) -> PathBuf {
    let dir = bench.dir.path().join("instances").join(name);
    write(
        dir.join("rml.json"),
        r#"{ "version_id": "1.21.1", "fabric": "0.16.9", "ram": "6G", "username": "Steve" }"#,
    );
    let mods = dir.join("mods");
    jar(&mods.join("sodium.jar"), "sodium", "Sodium", "0.6.5");
    jar(&mods.join("iris.jar"), "iris", "Iris", "1.8.1");
    jar(
        &mods.join("lithium.jar.disabled"),
        "lithium",
        "Lithium",
        "0.14.3",
    );
    archive(
        &dir.join("resourcepacks").join("faithful.zip"),
        "pack.mcmeta",
        r#"{ "pack": { "pack_format": 34, "description": "Faithful 32x" } }"#,
    );
    archive(
        &dir.join("shaderpacks").join("complementary.zip"),
        "shaders/final.fsh",
        "",
    );
    write(dir.join("saves/Home/level.dat"), "first");
    let shot = dir.join("screenshots/2026-12-20_18.22.05.png");
    std::fs::create_dir_all(shot.parent().unwrap()).unwrap();
    let picture = image::RgbaImage::from_fn(320, 180, |x, y| {
        image::Rgba([(x / 2) as u8, 120, y as u8, 255])
    });
    picture.save(shot).unwrap();
    Servers::at(&dir)
        .add("Friends", "play.example.net")
        .unwrap();
    write(
        dir.join("logs/latest.log"),
        "[18:02:11] [main/INFO]: Loading Minecraft 1.21.1\n\
         [18:02:12] [main/WARN]: A mod is old\n\
         [18:49:40] [Render thread/INFO]: Stopping!\n",
    );
    dir
}

impl Bench {
    pub async fn on(&mut self, message: InstanceMessage) {
        self.run(Message::Page(pages::Message::Instance(message)))
            .await;
    }

    pub async fn open(&mut self, name: &str, tab: InstanceTab) {
        let name = name.to_string();
        self.run(Message::Go(Route::Instance { name, tab })).await;
    }
}

fn files(bench: &mut Bench, kind: ContentKind) -> Vec<(String, bool)> {
    let data = bench.app.pages.instance().data();
    let rows = data.content(kind).as_ref().unwrap();
    rows.iter().map(|r| (r.file.clone(), r.enabled)).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn mods_are_disabled_removed_and_added() {
    let mut bench = Bench::new("{}");
    let dir = instance(&bench, "Zebra");
    bench.open("Zebra", InstanceTab::Mods).await;
    let data = bench.app.pages.instance().data();
    let row = data.mods.as_ref().unwrap()[0].clone();
    assert_eq!(row.file, "iris.jar");

    let toggle = ContentMessage::Toggle(ContentKind::Mods, row);
    bench.on(InstanceMessage::Content(toggle)).await;
    assert!(dir.join("mods/iris.jar.disabled").is_file());
    assert!(!files(&mut bench, ContentKind::Mods)[0].1);

    let ask = ContentMessage::AskRemove(ContentKind::Mods, vec!["sodium.jar".into()]);
    bench.on(InstanceMessage::Content(ask)).await;
    assert!(dir.join("mods/sodium.jar").is_file());
    bench.run(Message::Yes).await;
    assert!(!dir.join("mods/sodium.jar").exists());
    assert!(dir.join("mods/sodium.jar.removed").is_file());
    assert_eq!(files(&mut bench, ContentKind::Mods).len(), 2);

    let source = bench.dir.path().join("downloads/added.jar");
    jar(&source, "added", "Added", "1.0");
    let add = |m| InstanceMessage::Content(m);
    bench
        .on(add(ContentMessage::AskAdd(ContentKind::Mods)))
        .await;
    // Tests open no picker: as on a system without one, the path is typed
    assert!(!bench.app.pages.instance().has_dialog());
    let typed = ContentMessage::Picked(ContentKind::Mods, Err(NoPicker));
    bench.on(add(typed)).await;
    bench
        .on(add(ContentMessage::Path("added.jar".into())))
        .await;
    bench.on(add(ContentMessage::Add)).await;
    assert!(bench.app.pages.instance().has_dialog());
    let path = source.display().to_string();
    bench.on(add(ContentMessage::Path(path))).await;
    bench.on(add(ContentMessage::Add)).await;
    assert!(dir.join("mods/added.jar").is_file());
    assert_eq!(files(&mut bench, ContentKind::Mods).len(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_changes_under_a_running_game() {
    let mut bench = Bench::new("{}");
    let dir = instance(&bench, "Zebra");
    bench.open("Zebra", InstanceTab::Mods).await;
    let spec = Spec::instance("Zebra", String::new(), true);
    bench.app.env.games.add(spec, None);
    let data = bench.app.pages.instance().data();
    let row = data.mods.as_ref().unwrap()[0].clone();
    let toggle = ContentMessage::Toggle(ContentKind::Mods, row);
    bench.on(InstanceMessage::Content(toggle)).await;
    assert!(dir.join("mods/iris.jar").is_file());
    assert_eq!(bench.app.toasts[0].toast.kind, Kind::Warning);
    let delete = InstanceMessage::Actions(ActionMessage::AskDelete);
    bench.on(delete).await;
    assert!(bench.app.confirm.is_none());
    let rename = InstanceMessage::Actions(ActionMessage::AskRename);
    bench.on(rename).await;
    assert!(!bench.app.pages.instance().has_dialog());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_world_is_backed_up_and_restored() {
    let mut bench = Bench::new("{}");
    let dir = instance(&bench, "Zebra");
    bench.open("Zebra", InstanceTab::Worlds).await;
    let worlds = InstanceMessage::Worlds;
    bench
        .on(worlds(WorldMessage::AskBackup(Some("Home".into()))))
        .await;
    bench.on(worlds(WorldMessage::Backup)).await;
    let data = bench.app.pages.instance().data();
    let backup = data.worlds.as_ref().unwrap()[0].backups[0].clone();

    write(dir.join("saves/Home/level.dat"), "second");
    let ask = WorldMessage::AskRestore("Home".into(), backup.id.clone(), backup.size);
    bench.on(worlds(ask)).await;
    bench.on(worlds(WorldMessage::Restore)).await;
    let level = std::fs::read_to_string(dir.join("saves/Home/level.dat")).unwrap();
    assert_eq!(level, "first");

    // Keeping only the newest deletes the older ones
    bench
        .on(worlds(WorldMessage::AskBackup(Some("Home".into()))))
        .await;
    bench.on(worlds(WorldMessage::Keep("1".into()))).await;
    bench.on(worlds(WorldMessage::Backup)).await;
    let data = bench.app.pages.instance().data();
    assert_eq!(data.worlds.as_ref().unwrap()[0].backups.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn servers_and_screenshots_are_changed() {
    let mut bench = Bench::new("{}");
    let dir = instance(&bench, "Zebra");
    bench.open("Zebra", InstanceTab::Servers).await;
    let worlds = InstanceMessage::Worlds;
    bench.on(worlds(WorldMessage::AskServer)).await;
    bench
        .on(worlds(WorldMessage::ServerName("Other".into())))
        .await;
    bench.on(worlds(WorldMessage::AddServer)).await;
    assert_eq!(Servers::at(&dir).list().unwrap().len(), 1);
    bench
        .on(worlds(WorldMessage::ServerAddress("[::1]:25566".into())))
        .await;
    bench.on(worlds(WorldMessage::AddServer)).await;
    assert_eq!(Servers::at(&dir).list().unwrap().len(), 2);
    let data = bench.app.pages.instance().data();
    let server = data.servers.as_ref().unwrap()[0].server.clone().unwrap();
    bench
        .on(worlds(WorldMessage::AskRemoveServer(server)))
        .await;
    bench.run(Message::Yes).await;
    let left = Servers::at(&dir).list().unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].name, "Other");

    let name = "2026-12-20_18.22.05.png";
    bench
        .on(worlds(WorldMessage::AskDeleteShot(name.into())))
        .await;
    bench.run(Message::Yes).await;
    assert!(!dir.join("screenshots").join(name).exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_snapshot_is_taken_and_rolled_back_to() {
    let mut bench = Bench::new("{}");
    let dir = instance(&bench, "Zebra");
    bench.open("Zebra", InstanceTab::Snapshots).await;
    let snapshots = InstanceMessage::Snapshots;
    bench.on(snapshots(SnapshotMessage::AskTake)).await;
    bench
        .on(snapshots(SnapshotMessage::Text("before".into())))
        .await;
    bench.on(snapshots(SnapshotMessage::Take)).await;
    let data = bench.app.pages.instance().data();
    let (list, _) = data.snapshots.as_ref().unwrap();
    let id = list[0].id;
    assert_eq!(list[0].message.as_deref(), Some("before"));

    std::fs::remove_file(dir.join("mods/sodium.jar")).unwrap();
    bench
        .on(snapshots(SnapshotMessage::AskRollback(None)))
        .await;
    assert!(bench.app.pages.instance().has_dialog());
    assert!(!dir.join("mods/sodium.jar").exists());
    bench.on(snapshots(SnapshotMessage::Rollback(id))).await;
    assert!(dir.join("mods/sodium.jar").is_file());

    bench.on(snapshots(SnapshotMessage::AskDelete(id))).await;
    bench.run(Message::Yes).await;
    let data = bench.app.pages.instance().data();
    let (list, _) = data.snapshots.as_ref().unwrap();
    assert!(list.iter().all(|s| s.id != id));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_instance_is_copied_renamed_exported_and_deleted() {
    let mut bench = Bench::new("{}");
    let dir = instance(&bench, "Zebra");
    let root = dir.parent().unwrap().to_path_buf();
    bench.open("Zebra", InstanceTab::Overview).await;
    let actions = InstanceMessage::Actions;
    bench.on(actions(ActionMessage::AskCopy)).await;
    bench.on(actions(ActionMessage::Name("zebra".into()))).await;
    bench.on(actions(ActionMessage::Submit)).await;
    assert!(bench.app.pages.instance().has_dialog());
    bench.on(actions(ActionMessage::Name("Other".into()))).await;
    bench.on(actions(ActionMessage::Submit)).await;
    assert!(root.join("Other/mods/sodium.jar").is_file());

    bench.on(actions(ActionMessage::AskRename)).await;
    bench.on(actions(ActionMessage::Name("Horse".into()))).await;
    bench.on(actions(ActionMessage::Submit)).await;
    assert!(root.join("Horse").is_dir() && !dir.exists());
    assert_eq!(bench.app.pages.instance().name(), "Horse");
    let route = Route::Instance {
        name: "Horse".into(),
        tab: InstanceTab::Overview,
    };
    assert_eq!(bench.app.route, route);

    // A file that is there is not written over
    let pack = root.join("pack.mrpack");
    std::fs::write(&pack, "mine").unwrap();
    bench.on(actions(ActionMessage::AskExport)).await;
    let file = ActionMessage::File(pack.display().to_string());
    bench.on(actions(file)).await;
    bench.on(actions(ActionMessage::Export)).await;
    assert_eq!(std::fs::read_to_string(&pack).unwrap(), "mine");

    bench.on(actions(ActionMessage::AskDelete)).await;
    bench.run(Message::Typed("Horse".into())).await;
    bench.run(Message::Yes).await;
    assert!(!root.join("Horse").exists());
    assert_eq!(bench.app.route, Route::Section(Section::Library));
}

#[tokio::test(flavor = "multi_thread")]
async fn settings_are_saved_and_unset() {
    let mut bench = Bench::new("{}");
    let dir = instance(&bench, "Zebra");
    bench.open("Zebra", InstanceTab::Settings).await;
    let set = |key, value: &str| InstanceMessage::Settings(SettingsMessage::Set(key, value.into()));
    let save = InstanceMessage::Settings(SettingsMessage::Save);
    bench.on(set(SettingKey::Ram, "lots")).await;
    bench.on(save.clone()).await;
    assert_eq!(bench.app.toasts[0].toast.kind, Kind::Warning);
    bench.on(set(SettingKey::Ram, "")).await;
    bench.on(set(SettingKey::Loader, "quilt")).await;
    bench.on(set(SettingKey::LoaderVersion, "")).await;
    bench.on(set(SettingKey::Window, "1280x720")).await;
    bench.on(set(SettingKey::Backup, "3")).await;
    bench.on(save.clone()).await;
    let read = || -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(dir.join("rml.json")).unwrap()).unwrap()
    };
    let stored = read();
    assert_eq!(stored["ram"], serde_json::Value::Null);
    assert_eq!(stored["quilt"], "latest");
    assert_eq!(stored["fabric"], serde_json::Value::Null);
    assert_eq!(stored["window"]["width"], 1280);
    assert_eq!(stored["username"], "Steve");

    bench.on(set(SettingKey::Window, "")).await;
    bench.on(set(SettingKey::Loader, "")).await;
    bench.on(save).await;
    let stored = read();
    assert_eq!(stored["window"], serde_json::Value::Null);
    assert_eq!(stored["quilt"], serde_json::Value::Null);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_does_not_outlive_its_page() {
    let mut bench = Bench::new("{}");
    let (first, second) = (instance(&bench, "First"), instance(&bench, "Second"));
    bench.open("First", InstanceTab::Overview).await;
    bench.open("Second", InstanceTab::Overview).await;
    let delete = InstanceMessage::Actions(ActionMessage::AskDelete);
    bench.on(delete).await;
    assert!(bench.app.confirm.is_some());
    // As the button of the mouse does, which the dialog does not hold back
    bench.run(Message::Back).await;
    assert!(bench.app.confirm.is_none());
    bench.app.typed = "Second".into();
    bench.run(Message::Yes).await;
    assert!(first.is_dir() && second.is_dir());
}
