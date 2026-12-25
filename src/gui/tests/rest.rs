//! Pictures of the pages of accounts, skins, logs, cleaning and first run, as in
//! `shots.rs`.

use std::sync::Arc;

use iced::Size;

use super::Bench;
use crate::gui::app::Message;
use crate::gui::pages;
use crate::gui::pages::testing_rest::{
    AccountsLoaded, Cause, CleanItem, Entry, LogsTab, Plan, SkinDetail, Verdict, WelcomeMessage,
    WelcomeStep,
};
use crate::gui::prefs::Mode;
use crate::gui::route::{Route, Section};
use crate::shared::accounts::{AccountRow, SiteRow, SkinRow};
use crate::shared::library::Target;

const WIDE: Size = Size::new(1280.0, 800.0);

async fn shoot(bench: &mut Bench, name: &str) {
    let picture = bench.picture(WIDE).await;
    super::save(&picture, name);
}

async fn go(route: Route) -> Bench {
    let mut bench = Bench::new(r#"{ "mode": "dark" }"#);
    bench.run(Message::Go(route)).await;
    bench
}

#[tokio::test(flavor = "multi_thread")]
async fn accounts() {
    let mut bench = go(Route::Section(Section::Accounts)).await;
    let entry = |provider, name: &str, default, used: &[&str]| {
        Arc::new(Entry {
            row: AccountRow {
                provider,
                default,
                name: name.into(),
                uuid: "6b1d9f04-2a7c-4e53-9d18-c4f0a2b7e965".into(),
                license: (provider == "ms").then_some(true),
                icon: None,
            },
            used_by: used.iter().map(|s| s.to_string()).collect(),
            renews: true,
        })
    };
    let data = AccountsLoaded {
        entries: vec![
            entry("ms", "Kestrel_Ash", true, &["Fabric Survival", "Quilt Lab"]),
            entry("ely", "miralind", false, &["Vanilla 26.2"]),
            entry("offline", "MusPlayer", false, &[]),
        ],
        instances: vec!["Fabric Survival".into()],
        machine: true,
    };
    let site = SiteRow {
        nickname: "miralind".into(),
        ..SiteRow::default()
    };
    bench.app.pages.accounts().show(data, Ok(Some(site)));
    shoot(&mut bench, "accounts").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn skins() {
    let mut bench = go(Route::Section(Section::Skins)).await;
    let rows = (0..8u64).map(|n| SkinRow {
        id: 5_300_000 + n,
        slim: n % 2 == 0,
        tags: vec!["blue".into(), "apron".into()],
        wearers: 12 * n,
        views: 340 * n,
        icon: None,
    });
    let detail = SkinDetail {
        name: "Blue apron".into(),
        uploader: "miralind".into(),
        ..SkinDetail::default()
    };
    bench.app.pages.skins().show(rows.collect(), 0, detail);
    shoot(&mut bench, "skins").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn logs() {
    let mut bench = go(Route::Section(Section::Logs)).await;
    let target = Target {
        name: "Fabric Survival".into(),
        dir: bench.dir.path().into(),
        ..Target::default()
    };
    let verdict = Verdict {
        read: vec!["~/rml/instances/Fabric Survival/logs/latest.log".into()],
        causes: vec![Cause {
            title: "Out of memory".into(),
            confidence: "high",
            summary: "The game needed more memory than it was given.".into(),
            evidence: "java.lang.OutOfMemoryError: Java heap space".into(),
            fix: "Give the instance more memory.".into(),
            command: Some("rml instance edit 'Fabric Survival' --ram 6G".into()),
            ..Cause::default()
        }],
        ..Verdict::default()
    };
    let lines = vec![
        "[19:02:11] [main/INFO]: Loading Minecraft 1.21.1".to_string(),
        "[19:02:14] [Render thread/WARN]: Slow".into(),
        "[19:03:02] [Render thread/ERROR]: Unreported exception".into(),
        "java.lang.OutOfMemoryError: Java heap space".into(),
    ];
    let page = bench.app.pages.logs();
    page.show(
        target.clone(),
        LogsTab::Analysis,
        verdict.clone(),
        Vec::new(),
    );
    shoot(&mut bench, "logs").await;
    let page = bench.app.pages.logs();
    page.show(target, LogsTab::Game, verdict, lines);
    shoot(&mut bench, "logs-game").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn clean() {
    let mut bench = go(Route::Section(Section::Clean)).await;
    let item = |category, path: &str, bytes| CleanItem {
        category,
        path: path.into(),
        bytes,
    };
    bench.app.pages.clean().show(Plan {
        items: vec![
            item(
                "libraries",
                "~/rml/libs/org/lwjgl/3.3.1/lwjgl.jar",
                41 << 20,
            ),
            item("libraries", "~/rml/libs/com/mojang/brigadier.jar", 3 << 20),
            item("assets", "~/rml/assets/indexes/5.json", 190 << 20),
            item("java", "~/rml/runtime/java-runtime-gamma", 120 << 20),
        ],
        refused: vec![("natives", "another launcher uses the directory".into())],
        versions: 412 << 20,
    });
    shoot(&mut bench, "clean").await;
}

fn everything(dir: &std::path::Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let entries = std::fs::read_dir(dir).unwrap().flatten();
    let mut found: Vec<_> = entries
        .map(|e| (e.path(), std::fs::read(e.path()).unwrap_or_default()))
        .collect();
    found.sort();
    found
}

#[tokio::test(flavor = "multi_thread")]
async fn first_run_writes_nothing_before_it_is_finished() {
    let mut bench = go(Route::Welcome).await;
    let before = everything(bench.dir.path());
    shoot(&mut bench, "welcome").await;
    use WelcomeMessage as W;
    for message in [
        W::Next,
        W::Offline("Alex".into()),
        W::Next,
        W::Mode(Mode::Light),
        W::Next,
        W::Name("World".into()),
        W::Version("1.21.1".into()),
        W::Back,
        W::Skip,
        W::SkipAll,
    ] {
        let message = pages::Message::Welcome(message);
        bench.run(Message::Page(message)).await;
    }
    assert_eq!(everything(bench.dir.path()), before);
}
