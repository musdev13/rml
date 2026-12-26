//! The modpack an instance was made of: its update from Modrinth and its repair.

use std::sync::Arc;

use iced::widget::{column, row};
use iced::{Center, Fill, Task};
use rmlib::extra::instances::{
    Instances, PackEvent, PackPlan, PackRepairOptions, PackUpdateOptions, download_pack_version,
};
use rmlib::extra::modrinth::VersionType;

use super::{InstancePage, Message as Page, Open, form};
use crate::gui::effect::{Do, Effect};
use crate::gui::pages::Env;
use crate::gui::strings::instance as words;
use crate::gui::tasks::{Changed, Job};
use crate::gui::widgets::Element;
use crate::gui::widgets::data::badge;
use crate::gui::widgets::dialog::Dialog;
use crate::shared::text::{clean, sanitize};
use crate::shared::{Outcome, error};

/// Lines of a plan that are drawn; a pack can have thousands of files.
const SHOWN: usize = 200;

/// What would be done, with the downloaded `.mrpack` it is read from.
#[derive(Debug, Default)]
pub struct Planned {
    /// `None` if there is nothing newer.
    plan: Option<PackPlan>,
    /// A newer version that is not taken, for a later Minecraft.
    later: Option<String>,
    _archive: Option<tempfile::TempDir>,
}

#[derive(Debug)]
pub(super) struct Asked {
    repair: bool,
    asked: u64,
    plan: Option<Outcome<Arc<Planned>>>,
}

#[derive(Clone, Debug)]
pub enum Message {
    /// Whether to repair instead of updating.
    Ask(bool),
    Planned(u64, Outcome<Arc<Planned>>),
    Apply,
}

async fn plan(instances: Instances, name: String, repair: bool) -> Outcome<Arc<Planned>> {
    if repair {
        let options = PackRepairOptions::default();
        let plan = instances.plan_pack_repair(&name, &options).await;
        return Ok(Arc::new(Planned {
            plan: Some(plan.map_err(error)?),
            ..Planned::default()
        }));
    }
    let found = instances.pack_update(&name, VersionType::Release).await;
    let found = found.map_err(error)?;
    let later = found.later_minecraft.map(|v| {
        words::pack_later(
            &clean(&v.version_number),
            &clean(&v.game_versions.join(", ")),
        )
    });
    let Some(version) = found.update else {
        return Ok(Arc::new(Planned {
            later,
            ..Planned::default()
        }));
    };
    let dir = tempfile::tempdir().map_err(error)?;
    let archive = download_pack_version(&version, dir.path()).await;
    let archive = archive.map_err(error)?;
    let options = PackUpdateOptions::default();
    let plan = instances.plan_pack_update(&name, &archive, &options).await;
    Ok(Arc::new(Planned {
        plan: Some(plan.map_err(error)?),
        later,
        _archive: Some(dir),
    }))
}

impl InstancePage {
    pub(super) fn pack_update(&mut self, message: Message, env: &Env) -> Effect<Page> {
        self.menu = None;
        match message {
            Message::Ask(repair) => {
                self.asked_plan += 1;
                let asked = self.asked_plan;
                self.open = Some(Open::Pack(Asked {
                    repair,
                    asked,
                    plan: None,
                }));
                let (name, instances) = (self.name.clone(), env.instances());
                Do::Run(Task::future(async move {
                    let made = match instances() {
                        Ok(instances) => plan(instances, name, repair).await,
                        Err(e) => Err(e),
                    };
                    Page::Pack(Message::Planned(asked, made))
                }))
                .into()
            }
            Message::Planned(asked, made) => {
                if let Some(Open::Pack(open)) = &mut self.open
                    && open.asked == asked
                {
                    open.plan = Some(made);
                }
                Effect::none()
            }
            Message::Apply => self.apply_pack(env),
        }
    }

    fn apply_pack(&mut self, env: &Env) -> Effect<Page> {
        if let Some(refused) = self.refused(env) {
            return refused;
        }
        let Some(Open::Pack(open)) = &self.open else {
            return Effect::none();
        };
        let Some(Ok(planned)) = &open.plan else {
            return Effect::none();
        };
        if planned.plan.as_ref().is_none_or(PackPlan::is_empty) {
            return Effect::none();
        }
        let word = if open.repair {
            words::pack_repair()
        } else {
            words::pack_update()
        };
        let title = format!("{word} {}", sanitize(&self.name));
        let (planned, instances) = (planned.clone(), env.instances());
        self.open = None;
        let job = Job::online(title, Changed::Library, move |progress| async move {
            let Some(plan) = &planned.plan else {
                return Ok(String::new());
            };
            let told = progress.clone();
            let apply = async {
                let instances = instances()?;
                let done = instances.apply_pack(plan, move |event| match event {
                    PackEvent::Downloading { done, total } => {
                        told.stage(words::pack_downloading(done, total));
                    }
                    PackEvent::BackingUpWorld(world) => told.stage(clean(&world)),
                    PackEvent::WorldBackup(world) => {
                        told.stage(words::pack_backup(world.percent().into()));
                    }
                    PackEvent::Installing(file) => {
                        // Files change from here on
                        told.whole(true);
                        told.stage(clean(&file));
                    }
                    _ => {}
                });
                done.await.map_err(error)
            };
            let done = progress.bytes.track(apply).await?;
            Ok(words::pack_done(done.updated, done.added, done.removed))
        })
        .holds(self.game_key());
        Do::Start(job).into()
    }
}

pub(super) fn dialog<'a>(env: &'a Env, open: &'a Asked) -> Dialog<'a, Page> {
    let ui = &env.ui;
    let title = if open.repair {
        words::pack_repair()
    } else {
        words::pack_update()
    };
    let planned = match &open.plan {
        None => return form(env, title, ui.muted(words::checking()), None),
        Some(Err(e)) => {
            let text = ui.text(clean(e)).color(ui.c.error.text);
            return form(env, title, text, None);
        }
        Some(Ok(planned)) => planned,
    };
    let later = planned.later.as_deref().map(|text| ui.muted(text));
    let Some(plan) = planned.plan.as_ref().filter(|plan| !plan.is_empty()) else {
        let text = if open.repair {
            words::pack_whole()
        } else {
            words::up_to_date()
        };
        return form(env, title, column![ui.text(text), later].spacing(12), None);
    };
    let mut lines: Vec<(_, &'static str, String)> = Vec::new();
    let steps = [
        (&plan.minecraft, "Minecraft"),
        (&plan.loader, crate::gui::strings::shared::label("Loader")),
    ];
    for (step, what) in steps {
        if let Some(step) = step {
            let text = format!("{what}: {} → {}", step.from, step.to);
            lines.push((
                Some(ui.c.info),
                crate::gui::strings::shared::mark("version"),
                text,
            ));
        }
    }
    // First what of the user is lost
    for file in &plan.replaced {
        let text = format!("{}: {}", file.path, file.reason.as_str());
        lines.push((
            Some(ui.c.warning),
            crate::gui::strings::shared::mark("yours, replaced"),
            text,
        ));
    }
    for file in &plan.removed {
        lines.push((
            Some(ui.c.error),
            crate::gui::strings::shared::mark("remove"),
            file.clone(),
        ));
    }
    for file in &plan.updated {
        let text = if file.file == file.new_file {
            file.file.clone()
        } else {
            format!("{} → {}", file.file, file.new_file)
        };
        lines.push((
            Some(ui.c.info),
            crate::gui::strings::shared::mark("update"),
            text,
        ));
    }
    for file in &plan.added {
        lines.push((
            Some(ui.c.success),
            crate::gui::strings::shared::mark("add"),
            file.clone(),
        ));
    }
    for file in &plan.kept {
        let text = format!("{}: {}", file.path, file.reason.as_str());
        lines.push((None, crate::gui::strings::shared::mark("kept"), text));
    }
    let more = lines.len().saturating_sub(SHOWN);
    let drawn = lines.into_iter().take(SHOWN).map(|(tone, mark, text)| {
        let text = ui.text(clean(&text)).width(Fill);
        let line: Element<'a, Page> = row![badge(ui, tone, None, mark), text]
            .spacing(8)
            .align_y(Center)
            .into();
        line
    });
    let body = column![
        later,
        column(drawn).spacing(6),
        (more > 0).then(|| ui.muted(words::pack_more(more))),
        ui.muted(words::pack_note()),
    ]
    .spacing(12);
    let go = (title, false, Page::Pack(Message::Apply));
    form(env, title, body, Some(go))
}
