use std::path::PathBuf;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use rfd::{AsyncFileDialog, FileHandle};
use serde::{Deserialize, Serialize};

use crate::{ApiResult, json_body};

#[derive(Deserialize)]
struct Filter {
    name: String,
    extensions: Vec<String>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct DialogOptions {
    title: Option<String>,
    default_path: Option<PathBuf>,
    filters: Vec<Filter>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(crate) struct OpenOptions {
    #[serde(flatten)]
    dialog: DialogOptions,
    directory: bool,
    multiple: bool,
}

/// Matches the Tauri dialog return shapes. A cancelled dialog returns JSON null.
#[derive(Serialize)]
#[serde(untagged)]
pub(crate) enum Selection {
    Single(PathBuf),
    Multiple(Vec<PathBuf>),
}

fn dialog(options: DialogOptions, directory_only: bool) -> AsyncFileDialog {
    let mut dialog = AsyncFileDialog::new();
    if let Some(title) = options.title {
        dialog = dialog.set_title(title);
    }
    if let Some(path) = options.default_path {
        if directory_only || path.is_dir() {
            dialog = dialog.set_directory(path);
        } else {
            if let Some(parent) = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
            {
                dialog = dialog.set_directory(parent);
            }
            if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
                dialog = dialog.set_file_name(name);
            }
        }
    }
    for filter in options.filters {
        dialog = dialog.add_filter(filter.name, &filter.extensions);
    }
    dialog
}

fn single(file: FileHandle) -> Selection {
    Selection::Single(file.path().to_owned())
}

fn multiple(files: Vec<FileHandle>) -> Selection {
    Selection::Multiple(files.iter().map(|file| file.path().to_owned()).collect())
}

pub(crate) async fn open(
    body: Result<Json<OpenOptions>, JsonRejection>,
) -> ApiResult<Json<Option<Selection>>> {
    let options = json_body(body)?;
    let dialog = dialog(options.dialog, options.directory);
    let selection = match (options.directory, options.multiple) {
        (true, true) => dialog.pick_folders().await.map(multiple),
        (true, false) => dialog.pick_folder().await.map(single),
        (false, true) => dialog.pick_files().await.map(multiple),
        (false, false) => dialog.pick_file().await.map(single),
    };
    Ok(Json(selection))
}

pub(crate) async fn save(
    body: Result<Json<DialogOptions>, JsonRejection>,
) -> ApiResult<Json<Option<Selection>>> {
    let options = json_body(body)?;
    Ok(Json(dialog(options, false).save_file().await.map(single)))
}
