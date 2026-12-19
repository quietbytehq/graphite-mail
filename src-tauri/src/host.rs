//! Desktop integrations used by shared commands.

use std::path::Path;
use std::sync::Arc;
use tauri::Emitter;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

use crate::commands::CmdResult;
pub use crate::{migrate::Progress, sync::SyncReport};

pub enum Event {
    SyncFinished(CmdResult<SyncReport>),
    MigrationProgress(Progress),
    Mailto(String),
    LinkFailed(String),
}

pub trait Host: Send + Sync {
    fn open_url(&self, url: &str) -> CmdResult<()>;
    fn open_path(&self, path: &Path) -> CmdResult<()>;
    fn notify(&self, title: &str, body: &str) -> CmdResult<()>;
    fn emit(&self, event: Event);

    /// The Tauri UI handles manual sync from the invoke result and listens for background sync events.
    fn sync_now_finished(&self, _result: &CmdResult<SyncReport>) {}
}

pub(crate) struct TauriHost(pub(crate) tauri::AppHandle);

impl Host for TauriHost {
    fn open_url(&self, url: &str) -> CmdResult<()> {
        self.0
            .opener()
            .open_url(url, None::<&str>)
            .map_err(|e| e.to_string())
    }

    fn open_path(&self, path: &Path) -> CmdResult<()> {
        self.0
            .opener()
            .open_path(path.to_string_lossy(), None::<&str>)
            .map_err(|e| e.to_string())
    }

    fn notify(&self, title: &str, body: &str) -> CmdResult<()> {
        self.0
            .notification()
            .builder()
            .title(title)
            .body(body)
            .show()
            .map_err(|e| e.to_string())
    }

    fn emit(&self, event: Event) {
        let _ = match event {
            Event::SyncFinished(result) => self.0.emit("sync-finished", result),
            Event::MigrationProgress(progress) => self.0.emit("migration-progress", progress),
            Event::Mailto(address) => self.0.emit("mailto", address),
            Event::LinkFailed(target) => self.0.emit("link-failed", target),
        };
    }
}

#[derive(Clone)]
pub struct HeadlessHost {
    publish: Arc<dyn Fn(Event) + Send + Sync>,
}

impl HeadlessHost {
    pub fn new(publish: impl Fn(Event) + Send + Sync + 'static) -> Self {
        Self {
            publish: Arc::new(publish),
        }
    }
}

impl Host for HeadlessHost {
    fn open_url(&self, url: &str) -> CmdResult<()> {
        open::that_detached(url).map_err(|e| e.to_string())
    }

    fn open_path(&self, path: &Path) -> CmdResult<()> {
        open::that_detached(path).map_err(|e| e.to_string())
    }

    fn notify(&self, title: &str, body: &str) -> CmdResult<()> {
        notify_rust::Notification::new()
            .appname("Graphite Mail")
            .summary(title)
            .body(body)
            .show()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn emit(&self, event: Event) {
        (self.publish)(event);
    }

    fn sync_now_finished(&self, result: &CmdResult<SyncReport>) {
        self.emit(Event::SyncFinished(result.clone()));
    }
}
