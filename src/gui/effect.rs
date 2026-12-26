//! What a page asks the application to do. Pages know neither the application nor
//! each other: everything beyond their own state goes through here.

use std::path::PathBuf;

use iced::Task;

use super::games::Spec;
use super::prefs::{Change, Prefs};
use super::route::Route;
use super::tasks::Job;
use super::theme::derive::Theme;
use super::theme::files::Themes;
use super::widgets::dialog::Confirm;
use super::widgets::feedback::{Kind, Toast};
use crate::shared::images::Source;

pub enum Do<M> {
    /// Work in the background that ends in a message to the page.
    Run(Task<M>),
    Go(Route),
    Toast(Toast),
    /// Ask first, and send the page a message on yes.
    Confirm(Confirm<M>),
    /// Put a change into the queue.
    Start(Job),
    /// Prepare and start a game, and show it.
    Play(Spec),
    /// Stop the job with this id.
    StopTask(u64),
    /// Put away a job that ended.
    DismissTask(u64),
    /// Ask, then end the game with this key.
    StopGame(String),
    Set(Change),
    /// Draw with this theme until the page is left, or with the chosen one again.
    Preview(Option<Box<Theme>>),
    /// The theme files were read again.
    Themes(Box<Themes>),
    /// All preferences were replaced.
    Prefs(Box<Prefs>),
    /// The offline mode, which `tui.json` keeps.
    Offline(bool),
    /// Load a picture for `env.images`.
    Image(Source),
    /// Show a directory in the file manager.
    Open(PathBuf),
    /// Read files of pictures again.
    ForgetImages,
    /// Show a preference without storing it.
    PreviewPref(Change),
}

#[must_use]
pub struct Effect<M>(pub Vec<Do<M>>);

impl<M> Effect<M> {
    pub fn none() -> Self {
        Self(Vec::new())
    }

    pub fn and(mut self, next: Do<M>) -> Self {
        self.0.push(next);
        self
    }

    /// Everything of `self`, then everything of `next`.
    pub fn and_all(mut self, next: Self) -> Self {
        self.0.extend(next.0);
        self
    }

    pub fn toast(kind: Kind, text: impl Into<String>) -> Self {
        Do::Toast(Toast::new(kind, text)).into()
    }

    pub fn map<N: Send + 'static>(self, f: impl Fn(M) -> N + Clone + Send + 'static) -> Effect<N>
    where
        M: Send + 'static,
    {
        let map = |one: Do<M>| match one {
            Do::Run(task) => Do::Run(task.map(f.clone())),
            Do::Confirm(ask) => Do::Confirm(ask.map(&f)),
            Do::Go(route) => Do::Go(route),
            Do::Toast(toast) => Do::Toast(toast),
            Do::Start(job) => Do::Start(job),
            Do::Play(spec) => Do::Play(spec),
            Do::StopGame(key) => Do::StopGame(key),
            Do::StopTask(id) => Do::StopTask(id),
            Do::DismissTask(id) => Do::DismissTask(id),
            Do::Set(change) => Do::Set(change),
            Do::Themes(themes) => Do::Themes(themes),
            Do::Preview(theme) => Do::Preview(theme),
            Do::Prefs(prefs) => Do::Prefs(prefs),
            Do::Offline(on) => Do::Offline(on),
            Do::Image(source) => Do::Image(source),
            Do::Open(path) => Do::Open(path),
            Do::ForgetImages => Do::ForgetImages,
            Do::PreviewPref(change) => Do::PreviewPref(change),
        };
        Effect(self.0.into_iter().map(map).collect())
    }
}

impl<M> From<Do<M>> for Effect<M> {
    fn from(one: Do<M>) -> Self {
        Self(vec![one])
    }
}
