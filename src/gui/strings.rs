//! Names for every text of the interface. The texts themselves are in
//! `assets/langs/`, see [`super::lang`].

use crate::shared::size;

/// A function for each text of a part, which has the same name in the files.
macro_rules! texts {
    ($part:literal; $($(#[$about:meta])* $name:ident),+ $(,)?) => {
        $($(#[$about])* pub fn $name() -> &'static str {
            $crate::gui::lang::text(concat!($part, ".", stringify!($name)))
        })+
    };
}
use texts;
texts! {
    "common";
    app,
    internal_error,
    #[cfg(target_os = "linux")] no_display,
    nav_home,
    nav_library,
    nav_modrinth,
    nav_versions,
    nav_servers,
    nav_accounts,
    nav_skins,
    nav_logs,
    nav_commands,
    nav_clean,
    nav_appearance,
    nav_settings,
    back,
    cancel,
    close,
    dismiss,
    try_again,
    stop,
    play,
    tasks,
    tasks_empty,
    tasks_empty_text,
    tasks_clear,
    task_waiting,
    task_done,
    task_stopped,
    task_failed_word,
    stage_account,
    stage_resolve,
    stage_client,
    stage_libraries,
    stage_natives,
    stage_assets,
    stage_java,
    stage_loader_find,
    stop_game,
    quit,
    quit_button,
    quitting,
    quitting_text,
    game_running,
    game_preparing,
    game_stopping,
    game_ended,
    game_failed,
    game_leave,
    game_failed_title,
    game_refused_title,
    game_again,
    game_find,
    game_no_log,
    game_none,
    game_none_text,
    to_library,
    add_folder,
    import,
    new_instance,
    library_find,
    all,
    grid,
    list,
    reload,
    sort_recent,
    sort_name,
    sort_time,
    sort_version,
    instances,
    no_instance_matches,
    nothing_matches,
    clear_filter,
    folders,
    found,
    folder_missing,
    play_with,
    forget_folder,
    forget_text,
    remove,
    installed,
    installed_text,
    manage_versions,
    unreadable,
    open_folder,
    more,
    details,
    play_offline,
    play_options,
    show_log,
    contents,
    edit_settings,
    snapshots,
    delete,
    delete_instance,
    delete_text,
    play_held,
    delete_running,
    is_pack,
    column_name,
    column_version,
    column_loader,
    column_played,
    column_time,
    never,
    nothing,
    library_empty,
    library_empty_text,
    find_packs,
    library_failed,
    open_settings,
    folder_title,
    folder,
    folder_example,
    folder_help,
    folder_none,
    folder_relative,
    folder_known,
    open_instance,
    launch,
    copy_command,
    copied,
    in_terminal,
    name,
    name_empty,
    window_wrong,
    arrange,
    home_failed,
    home_empty_text,
    all_hidden,
    show_some,
    recently,
    updates,
    check_all,
    checking,
    no_updates,
    review,
    your_servers,
    all_servers,
    no_servers,
    create_one,
    discover,
    browse,
    screenshots,
    no_screenshots,
    loading,
    not_loaded,
    offline_here,
    already_running,
    show_game,
    more_ways,
    modpack,
    state_stopped,
    state_starting,
    state_running,
    state_stopping,
    state_crashed,
    state_orphaned,
    import_instead,
    versions_failed,
    step_version,
    step_name,
    step_options,
    next,
    create_instance,
    version_find,
    snapshot_versions,
    old_versions,
    installed_word,
    no_version_matches,
    only_installed,
    mod_loader,
    no_loader,
    loader_help,
    loader_version,
    latest_build,
    name_help,
    icon,
    on,
    memory,
    memory_default,
    account,
    who_plays,
    no_account,
    microsoft,
    ely,
    ely_about,
    nickname,
    nickname_default,
    backups,
    backups_about,
    backups_wrong,
    advanced_new,
    java_field,
    java_hint,
    window_size,
    jvm_args,
    game_args,
    wrapper,
    environment,
    betafix,
    start_folder,
    start_hint,
    versions_folder,
    assets_folder,
    libs_folder,
    accounts_folder,
    note_installed,
    note_downloads,
    import_from,
    import_path,
    import_example,
    import_help,
    import_read,
    import_no_path,
    reading,
    import_refused,
    kind_pack,
    kind_prism,
    taken,
    not_taken,
    nothing_left_out,
    optional,
    mods_word,
    files_word,
    downloaded,
    skip_command,
    skip_argument,
    skip_java,
    skip_variables,
    skip_link,
    skip_absolute,
    skip_server,
    skip_settings,
    mods_are_programs,
    mods_trust,
    trust,
    import_runs,
    stage_pack,
    what,
    offline_about,
    account_refreshed,
    for_this_launch,
    start_in,
    start_in_about,
    start_menu,
    start_world,
    start_server,
    world_hint,
    world_none,
    server_wrong,
    width,
    height,
    width_and_height,
    sides_wrong,
    advanced,
    as_set,
    off,
    java_and_args,
    loader_and_fixes,
    account_by_hand,
    folders_and_files,
    build_none,
    nickname_word,
    from_account,
    token,
    xuid,
    game_folder_word,
    game_folder_hint,
    start_folder_hint,
    client_jar,
    jar_neoforge,
    version_json,
    log_file,
    load_from,
    not_for_instances,
    folder_version,
    version_none,
    without_instance,
    save_settings,
    settings_file,
    save_help,
    save,
    save_title,
    just_command,
    just_title,
    line_wrong,
    nothing_to_play,
    nothing_to_play_text,
    replace,
    replace_text,
    icon_default,
}

pub fn no_window(error: &str) -> String {
    format!("the window could not be opened: {error}")
}

// Navigation

// Common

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

pub fn quit_text(names: &[String]) -> String {
    format!(
        "Still running: {}. Closing the window stops games and downloads; changes of files are finished first.",
        names.join(", ")
    )
}

// Games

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
        0 => nothing().into(),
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

// Forms of new things and launches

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

pub fn installed_version(id: &str) -> String {
    format!("{id} (installed version)")
}

pub fn game_folder(path: &str) -> String {
    format!("{path} (game folder)")
}

pub fn saved_as(name: &str) -> String {
    format!("Saved: {name}.")
}

pub fn replace_file(path: &str) -> String {
    format!("Replace {path}?")
}

// Icons

pub fn icons_hint(dir: &str) -> String {
    format!("Put PNG files into {dir} to choose them here.")
}

// The page of an instance

pub mod instance {
    super::texts! {
        "instance";
        pack_update,
        pack_repair,
        pack_whole,
        pack_note,
        tab_overview,
        tab_mods,
        tab_packs,
        tab_shaders,
        tab_worlds,
        tab_servers,
        tab_screenshots,
        tab_snapshots,
        tab_logs,
        tab_settings,
        failed,
        part_failed,
        running,
        more_play,
        play_go,
        copy,
        rename,
        take,
        roll_back,
        export,
        shortcut_add,
        shortcut_desktop,
        shortcut_remove,
        delete,
        crashed,
        see_logs,
        time_played,
        launches,
        last_session,
        last_played,
        jump_back,
        play_world,
        join,
        latest_shot,
        all_shots,
        not_played,
        not_played_text,
        this,
        memory,
        java,
        java_usual,
        account,
        offline_account,
        modpack,
        snapshot,
        none_yet,
        folder,
        edit,
        show_all,
        filter,
        add_file,
        find,
        check,
        checking,
        name,
        version,
        size,
        enabled,
        on,
        off,
        details,
        remove,
        enable,
        disable,
        upgrade,
        nothing_matches,
        no_mods,
        no_packs,
        no_shaders,
        empty_content,
        vanilla,
        vanilla_text,
        choose_loader,
        lock_file,
        lock_text,
        locked_text,
        verify,
        lock,
        lock_again,
        lock_written,
        lock_clean,
        remove_mod_text,
        remove_file_text,
        add_file_title,
        path,
        add_file_help,
        path_none,
        path_relative,
        look_up,
        state,
        disabled,
        channel_release,
        channel_beta,
        channel_alpha,
        allow,
        up_to_date,
        upgrade_note,
        blocked,
        close,
        no_worlds,
        no_worlds_text,
        not_backed,
        change,
        back_up_all,
        back_up,
        keep,
        keep_help,
        keep_wrong,
        force_backup,
        force_restore,
        no_backups,
        deleted_world,
        backups,
        hide_backups,
        restore,
        restore_go,
        replace,
        as_copy,
        restore_note,
        world_name,
        name_taken,
        no_servers,
        no_servers_text,
        servers_text,
        add_server,
        add_server_title,
        address,
        address_help,
        name_none,
        address_wrong,
        remove_server_text,
        no_shots,
        no_shots_text,
        open_newest,
        open_viewer,
        delete_shot,
        delete_shot_title,
        delete_word,
        show_more_word,
        no_snapshots,
        no_snapshots_text,
        snapshots_text,
        take_title,
        take_go,
        message,
        message_example,
        message_help,
        manual,
        auto,
        no_message,
        roll_go,
        roll_note,
        delete_snapshot_word,
        unfinished,
        unfinished_text,
        recover,
        nothing_snapshot,
        no_log,
        no_log_text,
        log_file,
        all_logs,
        copy_title,
        copy_name,
        copy_help,
        copy_go,
        rename_title,
        new_name,
        rename_help,
        rename_go,
        export_title,
        export_file,
        pack_version,
        include,
        include_help,
        export_note,
        export_go,
        file_exists,
        file_relative,
        delete_text,
        show_title,
        text,
        json,
        copy_clipboard,
        copy_command,
        general,
        game,
        advanced,
        show_text,
        default,
        save,
        discard,
        only_changed,
        saved,
        unreadable_settings,
        bad_memory,
        bad_window,
        bad_version,
        bad_backup,
        no_account,
        no_loader,
    }
    pub fn newer(version: &str) -> String {
        format!("{version} available")
    }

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
        format!("{} ({left} left)", show_more_word())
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
            0 => no_backups().into(),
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
    super::texts! {
        "catalog";
        update_to,
        other_versions,
        replaces,
        search,
        into,
        no_target,
        find_target,
        instance,
        server,
        folder,
        game_version,
        add_version,
        loader,
        category,
        client_side,
        server_side,
        per_page,
        drop_filters,
        fit,
        quilt_note,
        installed,
        install,
        by_name,
        by_name_label,
        by_name_help,
        several_where,
        several_show,
        show,
        copy_json,
        copy_command,
        copied,
        import_pack,
        previous,
        next,
        nothing,
        nothing_text,
        no_answer,
        about,
        versions,
        dependencies,
        team,
        downloads_word,
        followers,
        license,
        updated,
        links,
        page,
        source,
        issues,
        wiki,
        discord,
        copy_link,
        all_channels,
        all_versions,
        all_loaders,
        only_fits,
        fits,
        no_fit,
        copy_id,
        no_versions,
        no_versions_text,
        no_dependencies,
        all_optional,
        install_together,
        not_on_modrinth,
        loading,
        planning,
        new_instance_pack,
        snapshot_note,
        nothing_to_do,
        exists,
        replace,
        allow_problems,
        world,
        no_world,
        download_to,
        world_note,
        running,
        no_file,
        picture,
        types_all,
        types_mods,
        types_modpacks,
        types_resource_packs,
        types_shaders,
        types_data_packs,
        types_plugins,
        types_worlds,
        sorts_relevance,
        sorts_downloads,
        sorts_follows,
        sorts_newest,
        sorts_updated,
        sides_any,
        sides_required,
        sides_optional,
    }
    pub fn types() -> [&'static str; 8] {
        [
            types_all(),
            types_mods(),
            types_modpacks(),
            types_resource_packs(),
            types_shaders(),
            types_data_packs(),
            types_plugins(),
            types_worlds(),
        ]
    }
    pub fn sorts() -> [&'static str; 5] {
        [
            sorts_relevance(),
            sorts_downloads(),
            sorts_follows(),
            sorts_newest(),
            sorts_updated(),
        ]
    }
    pub fn sides() -> [&'static str; 3] {
        [sides_any(), sides_required(), sides_optional()]
    }

    pub fn installing_several(count: usize, into: &str) -> String {
        format!("Installing {count} projects into {into}")
    }

    pub fn installed_several(count: usize, into: &str) -> String {
        format!("{count} projects are installed into {into}")
    }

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
    super::texts! {
        "versions";
        find,
        reload,
        copy_json,
        copied,
        free_space,
        from_json,
        type_word,
        released,
        changed,
        address,
        java_word,
        loaders,
        used_by_word,
        installed_word,
        install,
        new_instance,
        verify,
        repair,
        remove,
        choose,
        nothing,
        no_list,
        show_more,
        client,
        libraries,
        assets,
        soft,
        json_path,
        json_help,
        not_absolute,
        stable,
        core,
        core_note,
        no_builds,
        loading,
        runtimes,
        needs,
        managed,
        system,
        install_java,
        by_number,
        by_version,
        provider,
        component,
        no_java,
        no_java_text,
        fine,
        running,
        java_running,
        remove_text,
        remove_java_text,
        tabs_minecraft,
        tabs_mod_loaders,
        tabs_java,
        kinds_releases,
        kinds_snapshots,
        kinds_old_beta,
        kinds_old_alpha,
        kinds_installed,
        kinds_all,
        providers_mojang,
        providers_adoptium_eclipse_temurin,
        providers_openjdk,
    }
    pub fn tabs() -> [&'static str; 3] {
        [tabs_minecraft(), tabs_mod_loaders(), tabs_java()]
    }
    pub fn kinds() -> [&'static str; 6] {
        [
            kinds_releases(),
            kinds_snapshots(),
            kinds_old_beta(),
            kinds_old_alpha(),
            kinds_installed(),
            kinds_all(),
        ]
    }
    pub fn providers() -> [&'static str; 3] {
        [
            providers_mojang(),
            providers_adoptium_eclipse_temurin(),
            providers_openjdk(),
        ]
    }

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
    super::texts! {
        "accounts";
        subtitle,
        add,
        microsoft,
        ely,
        ely_browser,
        offline,
        game,
        no_default,
        default,
        none,
        none_text,
        sign_ms,
        use_offline,
        failed,
        uuid,
        license,
        owns,
        not_owns,
        not_checked,
        session,
        session_renews,
        session_ends,
        session_kept,
        name_only,
        used_by,
        no_instance,
        set_default,
        clear_default,
        renew,
        use_word,
        delete,
        delete_button,
        open_browser,
        copy_code,
        copy_address,
        asking,
        waiting,
        enter_code,
        signing_in,
        sign_in,
        login,
        password,
        two_factor,
        needs_code,
        needs_both,
        no_license,
        bad_address,
        name,
        name_help,
        add_button,
        instance,
        use_button,
        no_instances,
        choose_instance,
        site,
        site_account,
        no_site,
        no_sites,
        current,
        make_current,
        open_skins,
        site_about,
        site_none,
        site_variable,
        site_loading,
        from_browser,
        by_key,
        forget,
        key,
        key_help,
        save,
        browser_title,
        browser_text,
        browser_button,
        forget_title,
        site_saved,
        site_forgotten,
        advanced,
        machine,
        machine_about,
        machine_saved,
        machine_none,
        machine_refresh,
        machine_data,
        machine_logout,
        logout_title,
        logout_text,
        logout_button,
        logged_out,
        refreshed,
        patch,
        patch_about,
        patching,
        patched,
    }
    pub fn forget_site(name: &str) -> String {
        format!("The key of {name} is removed. Accounts for the game are not touched.")
    }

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
    super::texts! {
        "skins";
        color_blue,
        color_green,
        color_orange,
        color_purple,
        color_red,
        color_teal,
        color_grey,
        account,
        worn_now,
        drag,
        subtitle,
        upload,
        catalogue,
        mine,
        wardrobe,
        worn,
        signed_out,
        signed_out_text,
        accounts,
        tag,
        uploader,
        any_kind,
        any_model,
        any_color,
        classic,
        slim,
        old,
        best,
        newest,
        sensitive,
        clear,
        none,
        none_text,
        failed,
        needs_login,
        previous,
        next,
        no_name_search,
        choose,
        outer,
        model,
        kind,
        worn_by,
        views,
        tags,
        name,
        description,
        by,
        wear,
        take_off,
        download,
        edit,
        delete,
        delete_button,
        delete_text,
        take_off_title,
        take_off_text,
        wear_text,
        file,
        file_help,
        check,
        upload_button,
        save_as,
        save,
        convert,
        overwrite_title,
        replace,
        uploading,
        not_yours,
        edited,
        edit_title,
        tags_help,
    }
    pub fn colors() -> [(&'static str, &'static str); 7] {
        [
            (color_blue(), "3b6fd4"),
            (color_green(), "3f9a4a"),
            (color_orange(), "d98a2b"),
            (color_purple(), "8a52c4"),
            (color_red(), "c24040"),
            (color_teal(), "2f9d8f"),
            (color_grey(), "808080"),
        ]
    }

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
    super::texts! {
        "logs";
        subtitle,
        analysis,
        launcher,
        game,
        report,
        search,
        no_match,
        previous,
        next,
        follow,
        reload,
        analyse_file,
        copy,
        open_folder,
        none,
        none_text,
        never,
        failed,
        unknown,
        unknown_text,
        hints,
        suspects,
        evidence,
        mods,
        fix,
        read,
        file,
        file_help,
        analyse,
    }

    pub fn matched(at: usize, total: usize) -> String {
        format!("{at} of {total}")
    }
    pub fn confidence(word: &str) -> String {
        format!("{word} confidence")
    }
}

// Clean up
pub mod clean {
    super::texts! {
        "clean";
        kept_custom,
        kept_custom_why,
        kept_java,
        kept_java_why,
        kept_own,
        kept_own_why,
        subtitle,
        copy_json,
        again,
        busy,
        busy_text,
        can_be_freed,
        preview,
        would,
        kept,
        left,
        nothing,
        nothing_text,
        failed,
        cleaning,
        failed_items,
        button,
    }
    pub fn kept_rows() -> [(&'static str, &'static str); 3] {
        [
            (kept_custom(), kept_custom_why()),
            (kept_java(), kept_java_why()),
            (kept_own(), kept_own_why()),
        ]
    }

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
    super::texts! {
        "welcome";
        title,
        about,
        skip_all,
        folders,
        folders_about,
        root,
        root_help,
        root_wrong,
        check,
        writable,
        not_writable,
        no_java,
        account,
        account_about,
        microsoft,
        name,
        name_help,
        look,
        look_about,
        dark,
        light,
        system,
        instance,
        instance_about,
        instance_name,
        version,
        loader,
        vanilla,
        no_versions,
        loading,
        back,
        skip,
        next,
        finish,
        skip_finish,
        setting_up,
        completions_about,
        completions,
        steps_folders,
        steps_account,
        steps_look,
        steps_first_instance,
    }
    pub fn steps() -> [&'static str; 4] {
        [
            steps_folders(),
            steps_account(),
            steps_look(),
            steps_first_instance(),
        ]
    }

    pub fn java(found: &str) -> String {
        format!("Java found: {found}.")
    }
}

// Your own servers
pub mod hosting {
    super::texts! {
        "hosting";
        care,
        friends,
        friends_here,
        friends_home,
        friends_closed,
        friends_open,
        friends_firewall,
        friends_far,
        friends_vpn,
        friends_accounts,
        check_accounts,
        back_up_world,
        quick,
        quick_list,
        quick_save,
        quick_say,
        quick_day,
        quick_clear,
        quick_reload,
        quick_help,
        new,
        filter,
        yours,
        joined,
        joined_text,
        goes_on,
        none,
        none_text,
        unreadable,
        one_unreadable,
        hidden_entry,
        start,
        start_again,
        restart,
        kill,
        kill_button,
        delete,
        delete_button,
        open,
        folder,
        join,
        play_join,
        eula_title,
        eula_text,
        eula_button,
        stop_button,
        stopped,
        starting,
        running,
        stopping,
        crashed,
        orphaned,
        unknown,
        orphan_text,
        open_warning,
        needs_stop,
        wait,
        kill_text,
        delete_text,
        tab_console,
        tab_players,
        tab_settings,
        tab_world,
        tab_mods,
        tab_plugins,
        waits_unknown,
        find_lines,
        all,
        warnings,
        errors,
        this_start,
        start_before,
        command,
        command_off,
        command_before,
        send,
        no_output,
        address,
        only_here,
        for_network,
        public,
        public_asking,
        public_text,
        copy,
        this_run,
        players,
        nobody,
        while_running,
        process,
        restarts,
        memory,
        online_word,
        whitelist,
        operators,
        bans,
        player_name,
        name_or_ip,
        reason,
        add,
        kick,
        ban,
        make_op,
        deop,
        pardon,
        remove,
        empty_list,
        lists_stopped,
        sent,
        removed,
        op_text,
        ban_text,
        launch_settings,
        properties,
        ram,
        ram_help,
        java,
        java_help,
        jvm,
        auto_restart,
        keep,
        keep_help,
        icon,
        search_properties,
        hidden,
        show,
        hide,
        new_secret,
        default,
        save,
        discard,
        saved,
        bad_port,
        bad_keep,
        program,
        change,
        change_title,
        change_text,
        change_button,
        core,
        version,
        build,
        newest,
        builds_loading,
        no_build,
        downgrade,
        downloading,
        libraries,
        installer,
        backups,
        back_up,
        keep_newest,
        restore,
        restore_button,
        no_backups,
        restore_text,
        prune_title,
        prune_button,
        datapacks,
        pack_path,
        pack_path_help,
        reload,
        no_packs,
        no_datapacks_here,
        delete_file_button,
        file_text,
        restored,
        add_file,
        jar_path,
        upgrade,
        plan_title,
        planning,
        up_to_date,
        apply,
        anyway,
        find,
        no_content,
        vanilla,
        vanilla_text,
        not_jar,
        on,
        want,
        plain,
        mods,
        plugins,
        from_pack,
        pack_file,
        pack_help,
        name,
        pack_name_help,
        name_and_icon,
        connect,
        local,
        every,
        one,
        one_help,
        port,
        rules,
        gamemode,
        difficulty,
        max_players,
        seed,
        advanced,
        motd,
        white_list,
        accounts,
        other,
        eula,
        eula_why,
        eula_link,
        eula_needed,
        create,
        forward,
        log4shell,
        folia,
        versions_failed,
        bad_name,
        bad_version,
        bad_line,
        bad_address,
        bad_pack,
    }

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

    pub fn delete_what(name: &str) -> String {
        format!("Delete {name}?")
    }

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

    pub fn waits(changes: &str) -> String {
        format!("Used after a restart: {changes}")
    }

    // Console

    pub fn found(count: usize) -> String {
        match count {
            1 => "1 line".into(),
            n => format!("{n} lines"),
        }
    }

    // Players

    pub fn op_what(name: &str) -> String {
        format!("Make {name} an operator?")
    }

    pub fn ban_what(name: &str) -> String {
        format!("Ban {name}?")
    }

    // Settings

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

    pub fn creating(name: &str) -> String {
        format!("Creating {name}")
    }

    pub fn created(name: &str) -> String {
        format!("Created {name}")
    }
}

// Settings
pub mod settings {
    super::texts! {
        "settings";
        subtitle,
        reload,
        folders,
        not_moved,
        change,
        to_default,
        environment,
        read_only,
        made_when_needed,
        folder_word,
        not_moved_help,
        not_absolute,
        save,
        saved,
        check_setup,
        run_check,
        network,
        checking,
        ok,
        warning,
        reached,
        not_asked,
        network_part,
        offline,
        offline_about,
        open_appearance,
        open_clean,
        file,
        copy,
        restore,
        restore_title,
        restore_text,
        restore_button,
        restoring,
        restored,
        unreadable,
        about,
    }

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
    super::texts! {
        "commands";
        subtitle,
        find,
        none_matches,
        arguments,
        output,
        output_running,
        choose,
        choose_text,
        no_arguments,
        required,
        suggest,
        not_set,
        clear,
        run,
        run_it,
        nothing_ran,
        busy,
        cannot_run,
        in_terminal,
        #[cfg(all(unix, not(target_os = "macos")))] no_terminal,
        needs_terminal,
        exposes,
        offline_ip,
    }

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
    super::texts! {
        "path";
        open,
        show,
        copy,
        copied,
        browse,
        file,
        folder,
        no_picker,
        images,
        json,
        archives,
        jars,
        zips,
    }
}

pub mod appearance {
    super::texts! {
        "appearance";
        language,
        language_text,
        language_system,
        subtitle,
        mode,
        mode_about,
        dark,
        light,
        system,
        theme,
        new_theme,
        edit,
        copy,
        delete,
        deleted,
        name,
        roles,
        dark_colors,
        light_colors,
        derived,
        save_theme,
        discard,
        saved,
        bad_color,
        use_word,
        in_use,
        import_theme,
        export_theme,
        background,
        effect,
        effect_about,
        off,
        motion,
        motion_about,
        less_motion,
        picture,
        picture_about,
        choose_picture,
        remove_picture,
        dim,
        dim_about,
        shape,
        font_word,
        font_about,
        scale,
        scale_about,
        density,
        density_about,
        compact,
        cozy,
        comfortable,
        corners,
        corners_about,
        navigation,
        position,
        position_about,
        left,
        top,
        icons,
        sections,
        up,
        down,
        shown,
        hidden,
        home,
        blocks,
        library,
        library_about,
        grid,
        list,
        all_preferences,
        export,
        import,
        reset,
        reset_title,
        reset_text,
        reset_button,
        file,
        full_path,
        new_file,
        not_absolute,
        ok,
        exported,
        applied,
        no_name,
        no_such_file,
    }
    use crate::gui::prefs::{Font, HomeBlock};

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
    super::texts! {
        "palette";
        open,
        placeholder,
        pages,
        instances,
        servers,
        actions,
        themes,
        move_word,
        open_it,
        close,
        nothing_text,
        new_instance,
        import,
        new_server,
        light,
        dark,
        effects_on,
        effects_off,
    }

    pub fn nothing(query: &str) -> String {
        format!("Nothing is called \u{201c}{query}\u{201d}")
    }

    pub fn theme(name: &str) -> String {
        format!("Use the theme {name}")
    }
}

// The account menu
pub mod account {
    super::texts! {
        "account";
        none,
        accounts,
        skins,
    }
}
