use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use o365mail_lib::commands;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::{ApiError, ApiResult, AppState, json_body};

fn argument<T: DeserializeOwned>(args: &mut Map<String, Value>, name: &str) -> ApiResult<T> {
    let value = args.remove(name).unwrap_or(Value::Null);
    serde_json::from_value(value)
        .map_err(|error| ApiError::bad_request(format!("invalid argument `{name}`: {error}")))
}

fn encode(value: impl Serialize) -> ApiResult<Json<Value>> {
    serde_json::to_value(value)
        .map(Json)
        .map_err(ApiError::internal)
}

pub(crate) async fn command(
    State(state): State<AppState>,
    Path(name): Path<String>,
    body: Result<Json<Map<String, Value>>, JsonRejection>,
) -> ApiResult<Json<Value>> {
    let mut args = json_body(body)?;
    let host = state.host;

    macro_rules! respond {
        (plain, $result:expr) => {
            encode($result)
        };
        (fallible, $result:expr) => {
            encode($result.map_err(ApiError::bad_request)?)
        };
    }
    macro_rules! invoke {
        (background $kind:ident, $command:ident $(, $argument:expr)*) => {{
            let result = tokio::task::spawn_blocking(move || {
                Ok::<_, ApiError>(commands::$command($($argument),*))
            }).await.map_err(ApiError::internal)??;
            respond!($kind, result)
        }};
        (async $kind:ident, $command:ident $(, $argument:expr)*) => {{
            respond!($kind, commands::$command($($argument),*).await)
        }};
    }

    macro_rules! arg {
        (host_ref) => {
            &host
        };
        (host_owned) => {
            host
        };
        ($name:literal) => {
            argument(&mut args, $name)?
        };
    }
    macro_rules! routes {
        ($($mode:ident $kind:ident $name:ident($($arg:tt),*);)*) => {
            match name.as_str() {
                $(stringify!($name) => invoke!($mode $kind, $name $(, arg!($arg))*),)*
                _ => Err(ApiError(StatusCode::NOT_FOUND, "Unknown command".into())),
            }
        };
    }

    routes! {
        async fallible sign_in(host_ref);
        background plain current_account();
        background fallible sign_out();
        background plain list_accounts();
        background fallible remove_account("email");
        async fallible add_google_account(host_ref);
        background fallible contacts_overview("query", "account");
        background fallible contact_detail("id");
        async fallible refresh_contacts("account");
        async fallible grant_contacts(host_ref, "email");
        background fallible remove_cached_contacts("email");
        background fallible contact_details("ids");
        background fallible set_contact_favourite("id", "on");
        background fallible export_vcards("ids", "path");
        async fallible block_address("account", "address");
        background fallible import_contacts("account", "path");
        background fallible suggest_recipients("query", "account");
        background plain google_sign_in_available();
        background plain cancel_sign_in();
        async fallible add_imap_account("email", "password", "settings");
        background plain admin_consent_link("email");
        async fallible check_session();
        background fallible setup_state();
        background fallible initialize_storage("path");
        background plain keyring_status();
        async fallible sync_now(host_ref);
        background plain get_notifications();
        background fallible set_notifications(host_ref, "on");
        background fallible list_folders();
        background fallible list_messages("folderId", "offset", "limit");
        background fallible image_sender_allowed("address");
        background fallible set_image_sender("address", "allowed");
        async fallible get_message("id");
        background fallible search_messages("query");
        background fallible set_read("id", "read");
        background fallible set_flag("id", "flagged");
        background fallible move_message("id", "folderId");
        background fallible delete_message("id");
        background fallible copy_message("id", "folderId");
        background fallible mark_spam("id");
        async fallible block_sender("id");
        background plain get_theme();
        background fallible set_theme("theme");
        async fallible send_mail("draft", "sendAt");
        background fallible pending_actions();
        background fallible pending_details();
        async fallible retry_pending();
        background fallible discard_failed();
        background fallible data_folder_info();
        async fallible move_data_folder(host_owned, "target");
        async fallible list_attachments("messageId");
        async fallible open_attachment(host_ref, "id");
        async fallible save_attachment("id", "dest");
        background fallible save_draft("draft");
        background fallible list_drafts();
        background fallible delete_draft("id");
        background plain get_signature("email");
        background fallible set_signature("email", "text");
        background fallible snooze_message("id", "until");
        background fallible unsnooze_message("id");
        background fallible list_snoozed();
        background fallible list_scheduled();
        async fallible send_scheduled_now("seq");
        background fallible cancel_scheduled("seq");
        background plain list_templates();
        background fallible save_template("name", "html");
        background fallible delete_template("id");
        background fallible list_rules();
        async fallible save_rule("rule");
        async fallible delete_rule("id");
        async fallible set_rule_enabled("id", "on");
        async fallible run_rule("id", "folderId");
        async fallible enable_rules(host_ref, "email");
        background fallible list_calendars();
        background fallible list_events("start", "end");
        async fallible rsvp_event("id", "response");
        async fallible create_event("event");
        async fallible delete_event("id");
        background fallible open_link(host_ref, "url");
        background plain app_ready();
        background plain log_js("message");
        async fallible create_folder("name", "parentId", "account");
        async fallible rename_folder("id", "name");
        async fallible delete_folder("id");
    }
}
