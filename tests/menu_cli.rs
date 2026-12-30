//! `rml menu`, the settings of an instance and what a launch takes of them.
#![cfg(all(unix, feature = "ingame", feature = "instances"))]

use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

fn run(root: &TempDir, args: &[&str]) -> Output {
    let o = Command::new(env!("CARGO_BIN_EXE_rml"))
        .current_dir(root.path())
        .env("HOME", root.path())
        .env("XDG_CONFIG_HOME", root.path().join("config"))
        // Not the password store of whoever runs the tests
        .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(o.status.success(), "{args:?} {o:?}");
    o
}

fn text(output: Output) -> String {
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn a_launch_takes_the_flag_then_the_instance_then_all_games() {
    let root = TempDir::new().unwrap();
    let write = |path: &str, data: &str| {
        let path = root.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, data).unwrap();
    };
    write(
        "rml/versions/test/test.json",
        r#"{"id":"test","mainClass":"Main","libraries":[],"assetIndex":{"id":"test"}}"#,
    );
    write("rml/versions/test/test.jar", "");
    write("jdk/bin/java", "");
    write("jdk/release", "JAVA_VERSION=\"17\"\n");
    write(
        "one/rml.json",
        r#"{"version_id":"test","java":"../jdk/bin/java"}"#,
    );
    let command = |extra: &[&str]| {
        let mut args = vec!["run", "--instance", "one", "--just-command"];
        args.extend(extra);
        text(run(&root, &args))
    };
    let agent = |key: &str| format!("rml-ingame.jar=hotkey={key}");

    assert!(!command(&[]).contains("-javaagent"));
    assert!(command(&["--menu"]).contains(&agent("rshift")));

    run(&root, &["menu", "enable"]);
    run(&root, &["menu", "hotkey", "f8"]);
    run(&root, &["menu", "opengl", "true"]);
    assert_eq!(
        text(run(&root, &["menu", "show", "--json"])).trim(),
        r#"{"enabled":true,"hotkey":"f8","opengl":true}"#
    );
    assert!(command(&[]).contains(&agent("f8")));
    assert!(!command(&["--no-menu"]).contains("-javaagent"));
    assert!(command(&["--menu-hotkey", "end"]).contains(&agent("end")));

    write(
        "one/rml.json",
        r#"{"version_id":"test","java":"../jdk/bin/java","menu":{"enabled":false}}"#,
    );
    assert!(!command(&[]).contains("-javaagent"));
}
