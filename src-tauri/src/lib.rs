mod attachments;
mod drafts;
mod auth;
mod calendar;
pub mod commands;
mod contacts;
mod folders;
mod google;
pub mod host;
mod http;
mod imap;
mod images;
mod later;
mod links;
mod mail;
mod notify;
mod migrate;
mod outbox;
mod rules;
mod storage;
#[cfg(test)]
mod security_tests;
#[cfg(test)]
mod platform_tests;
#[cfg(test)]
mod personal_tests;
mod local_contacts;
mod sync;

use auth::Account;
use commands::{CmdResult, SetupState};
use host::{Event, Host, TauriHost};

#[tauri::command]
async fn sign_in(app: tauri::AppHandle) -> CmdResult<Account> {
    commands::sign_in(&TauriHost(app)).await
}

#[tauri::command]
fn current_account() -> Option<Account> {
    commands::current_account()
}

#[tauri::command]
fn sign_out() -> CmdResult<()> {
    commands::sign_out()
}

#[tauri::command]
fn list_accounts() -> Vec<Account> {
    commands::list_accounts()
}

#[tauri::command]
fn remove_account(email: String) -> CmdResult<()> {
    commands::remove_account(email)
}

#[tauri::command]
async fn add_google_account(app: tauri::AppHandle) -> CmdResult<Account> {
    commands::add_google_account(&TauriHost(app)).await
}

#[tauri::command]
fn contacts_overview(query: String, account: Option<String>) -> CmdResult<contacts::Overview> {
    commands::contacts_overview(query, account)
}

#[tauri::command]
fn contact_detail(id: String) -> CmdResult<contacts::Detail> {
    commands::contact_detail(id)
}

#[tauri::command]
async fn refresh_contacts(account: Option<String>) -> CmdResult<Vec<contacts::AccountStatus>> {
    commands::refresh_contacts(account).await
}

#[tauri::command]
async fn grant_contacts(app: tauri::AppHandle, email: String) -> CmdResult<Vec<contacts::AccountStatus>> {
    commands::grant_contacts(&TauriHost(app), email).await
}

#[tauri::command]
fn remove_cached_contacts(email: String) -> CmdResult<()> {
    commands::remove_cached_contacts(email)
}

#[tauri::command]
fn contact_details(ids: Vec<String>) -> CmdResult<Vec<contacts::Detail>> {
    commands::contact_details(ids)
}

#[tauri::command]
fn set_contact_favourite(id: String, on: bool) -> CmdResult<()> {
    commands::set_contact_favourite(id, on)
}

#[tauri::command]
fn export_vcards(ids: Vec<String>, path: String) -> CmdResult<usize> {
    commands::export_vcards(ids, path)
}

#[tauri::command]
async fn block_address(account: String, address: String) -> CmdResult<String> {
    commands::block_address(account, address).await
}

#[tauri::command]
fn import_contacts(account: String, path: String) -> CmdResult<local_contacts::ImportReport> {
    commands::import_contacts(account, path)
}

#[tauri::command]
fn suggest_recipients(query: String, account: String) -> CmdResult<Vec<contacts::Suggestion>> {
    commands::suggest_recipients(query, account)
}

#[tauri::command]
fn google_sign_in_available() -> bool {
    commands::google_sign_in_available()
}

#[tauri::command]
fn cancel_sign_in() {
    commands::cancel_sign_in()
}

#[tauri::command]
async fn add_imap_account(email: String, password: String, settings: Option<imap::ImapSettings>) -> CmdResult<Account> {
    commands::add_imap_account(email, password, settings).await
}

#[tauri::command]
fn admin_consent_link(email: Option<String>) -> String {
    commands::admin_consent_link(email)
}

#[tauri::command]
async fn check_session() -> CmdResult<bool> {
    commands::check_session().await
}

#[tauri::command]
fn setup_state() -> CmdResult<SetupState> {
    commands::setup_state()
}

#[tauri::command]
fn initialize_storage(path: String) -> CmdResult<()> {
    commands::initialize_storage(path)
}

#[tauri::command]
fn keyring_status() -> auth::KeyringStatus {
    commands::keyring_status()
}

#[tauri::command]
async fn sync_now(app: tauri::AppHandle) -> CmdResult<sync::SyncReport> {
    commands::sync_now(&TauriHost(app)).await
}

#[tauri::command]
fn get_notifications() -> bool {
    commands::get_notifications()
}

#[tauri::command]
fn set_notifications(app: tauri::AppHandle, on: bool) -> CmdResult<()> {
    commands::set_notifications(&TauriHost(app), on)
}

#[tauri::command]
fn list_folders() -> CmdResult<Vec<mail::Folder>> {
    commands::list_folders()
}

#[tauri::command]
fn list_messages(folder_id: String, offset: i64, limit: i64) -> CmdResult<Vec<mail::MessageRow>> {
    commands::list_messages(folder_id, offset, limit)
}

#[tauri::command]
fn image_sender_allowed(address: String) -> CmdResult<bool> {
    commands::image_sender_allowed(address)
}

#[tauri::command]
fn set_image_sender(address: String, allowed: bool) -> CmdResult<()> {
    commands::set_image_sender(address, allowed)
}

#[tauri::command]
async fn get_message(id: String) -> CmdResult<mail::MessageDetail> {
    commands::get_message(id).await
}

#[tauri::command]
fn search_messages(query: String) -> CmdResult<Vec<mail::MessageRow>> {
    commands::search_messages(query)
}

#[tauri::command]
fn set_read(id: String, read: bool) -> CmdResult<()> {
    commands::set_read(id, read)
}

#[tauri::command]
fn set_flag(id: String, flagged: bool) -> CmdResult<()> {
    commands::set_flag(id, flagged)
}

#[tauri::command]
fn move_message(id: String, folder_id: String) -> CmdResult<()> {
    commands::move_message(id, folder_id)
}

#[tauri::command]
fn delete_message(id: String) -> CmdResult<()> {
    commands::delete_message(id)
}

#[tauri::command]
fn copy_message(id: String, folder_id: String) -> CmdResult<()> {
    commands::copy_message(id, folder_id)
}

#[tauri::command]
fn mark_spam(id: String) -> CmdResult<()> {
    commands::mark_spam(id)
}

#[tauri::command]
async fn block_sender(id: String) -> CmdResult<String> {
    commands::block_sender(id).await
}

#[tauri::command]
fn get_theme() -> String {
    commands::get_theme()
}

#[tauri::command]
fn set_theme(theme: String) -> CmdResult<()> {
    commands::set_theme(theme)
}

#[tauri::command]
async fn send_mail(draft: outbox::Draft, send_at: Option<i64>) -> CmdResult<bool> {
    commands::send_mail(draft, send_at).await
}

#[tauri::command]
fn pending_actions() -> CmdResult<i64> {
    commands::pending_actions()
}

#[tauri::command]
fn pending_details() -> CmdResult<Vec<outbox::QueueItem>> {
    commands::pending_details()
}

#[tauri::command]
async fn retry_pending() -> CmdResult<()> {
    commands::retry_pending().await
}

#[tauri::command]
fn discard_failed() -> CmdResult<()> {
    commands::discard_failed()
}

#[tauri::command]
fn data_folder_info() -> CmdResult<migrate::Info> {
    commands::data_folder_info()
}

#[tauri::command]
async fn move_data_folder(app: tauri::AppHandle, target: String) -> CmdResult<String> {
    commands::move_data_folder(TauriHost(app), target).await
}

#[tauri::command]
async fn list_attachments(message_id: String) -> CmdResult<Vec<attachments::AttachmentRow>> {
    commands::list_attachments(message_id).await
}

#[tauri::command]
async fn open_attachment(app: tauri::AppHandle, id: String) -> CmdResult<()> {
    commands::open_attachment(&TauriHost(app), id).await
}

#[tauri::command]
async fn save_attachment(id: String, dest: String) -> CmdResult<String> {
    commands::save_attachment(id, dest).await
}

#[tauri::command]
fn save_draft(draft: drafts::DraftRow) -> CmdResult<String> {
    commands::save_draft(draft)
}

#[tauri::command]
fn list_drafts() -> CmdResult<Vec<drafts::DraftRow>> {
    commands::list_drafts()
}

#[tauri::command]
fn delete_draft(id: String) -> CmdResult<()> {
    commands::delete_draft(id)
}

#[tauri::command]
fn get_signature(email: String) -> String {
    commands::get_signature(email)
}

#[tauri::command]
fn set_signature(email: String, text: String) -> CmdResult<()> {
    commands::set_signature(email, text)
}

#[tauri::command]
fn snooze_message(id: String, until: i64) -> CmdResult<()> {
    commands::snooze_message(id, until)
}

#[tauri::command]
fn unsnooze_message(id: String) -> CmdResult<()> {
    commands::unsnooze_message(id)
}

#[tauri::command]
fn list_snoozed() -> CmdResult<Vec<later::Snoozed>> {
    commands::list_snoozed()
}

#[tauri::command]
fn list_scheduled() -> CmdResult<Vec<later::Scheduled>> {
    commands::list_scheduled()
}

#[tauri::command]
async fn send_scheduled_now(seq: i64) -> CmdResult<()> {
    commands::send_scheduled_now(seq).await
}

#[tauri::command]
fn cancel_scheduled(seq: i64) -> CmdResult<String> {
    commands::cancel_scheduled(seq)
}

#[tauri::command]
fn list_templates() -> Vec<later::Template> {
    commands::list_templates()
}

#[tauri::command]
fn save_template(name: String, html: String) -> CmdResult<later::Template> {
    commands::save_template(name, html)
}

#[tauri::command]
fn delete_template(id: String) -> CmdResult<()> {
    commands::delete_template(id)
}

#[tauri::command]
fn list_rules() -> CmdResult<Vec<rules::RuleView>> {
    commands::list_rules()
}

#[tauri::command]
async fn save_rule(rule: rules::Rule) -> CmdResult<()> {
    commands::save_rule(rule).await
}

#[tauri::command]
async fn delete_rule(id: String) -> CmdResult<()> {
    commands::delete_rule(id).await
}

#[tauri::command]
async fn set_rule_enabled(id: String, on: bool) -> CmdResult<()> {
    commands::set_rule_enabled(id, on).await
}

#[tauri::command]
async fn run_rule(id: String, folder_id: String) -> CmdResult<usize> {
    commands::run_rule(id, folder_id).await
}

#[tauri::command]
async fn enable_rules(app: tauri::AppHandle, email: String) -> CmdResult<Account> {
    commands::enable_rules(&TauriHost(app), email).await
}

#[tauri::command]
fn list_calendars() -> CmdResult<Vec<calendar::Calendar>> {
    commands::list_calendars()
}

#[tauri::command]
fn list_events(start: i64, end: i64) -> CmdResult<Vec<calendar::Event>> {
    commands::list_events(start, end)
}

#[tauri::command]
async fn rsvp_event(id: String, response: String) -> CmdResult<()> {
    commands::rsvp_event(id, response).await
}

#[tauri::command]
async fn create_event(event: calendar::NewEvent) -> CmdResult<String> {
    commands::create_event(event).await
}

#[tauri::command]
async fn delete_event(id: String) -> CmdResult<()> {
    commands::delete_event(id).await
}

#[tauri::command]
fn open_link(app: tauri::AppHandle, url: String) -> CmdResult<()> {
    commands::open_link(&TauriHost(app), url)
}

/// Decides every navigation request of the app window (including those from the email frame).
/// Web links open in the system browser; mailto: links start a new message; the app itself loads normally.
/// This runs inside the web engine, so it works even though scripts are switched off inside emails.
fn handle_link(app: &tauri::AppHandle, url: &tauri::Url) -> bool {
    match links::classify(url, cfg!(dev)) {
        links::Action::Allow => true,
        links::Action::OpenExternal(target) => {
            let host = TauriHost(app.clone());
            // Off the UI thread, so a slow browser start can never freeze the window.
            std::thread::spawn(move || {
                eprintln!("[graphite] opening link: {target}");
                if let Err(e) = host.open_url(&target) {
                    eprintln!("[graphite] could not open link: {e}");
                    host.emit(Event::LinkFailed(target));
                }
            });
            false
        }
        links::Action::Compose(address) => {
            TauriHost(app.clone()).emit(Event::Mailto(address));
            false
        }
        links::Action::Deny => {
            eprintln!("[graphite] blocked a link: {}", url.scheme());
            false
        }
    }
}

fn allow_navigation(app: &tauri::AppHandle, url: &tauri::Url) -> bool {
    handle_link(app, url)
}

/// A link in an email asks for a new window: never open one, hand the address to the same checks instead.
fn new_window_request(app: &tauri::AppHandle, url: tauri::Url) -> tauri::webview::NewWindowResponse<tauri::Wry> {
    let _ = handle_link(app, &url);
    tauri::webview::NewWindowResponse::Deny
}

/// How long the splash animation (public/splash.html) runs.
const SPLASH_MS: u64 = 5100;

#[tauri::command]
fn app_ready() {
    commands::app_ready()
}

#[tauri::command]
fn log_js(message: String) {
    commands::log_js(message)
}

#[tauri::command]
async fn create_folder(name: String, parent_id: Option<String>, account: Option<String>) -> CmdResult<String> {
    commands::create_folder(name, parent_id, account).await
}

#[tauri::command]
async fn rename_folder(id: String, name: String) -> CmdResult<()> {
    commands::rename_folder(id, name).await
}

#[tauri::command]
async fn delete_folder(id: String) -> CmdResult<()> {
    commands::delete_folder(id).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            app_ready,
            list_accounts,
            save_draft,
            list_drafts,
            delete_draft,
            get_signature,
            set_signature,
            snooze_message,
            unsnooze_message,
            list_snoozed,
            list_scheduled,
            send_scheduled_now,
            cancel_scheduled,
            list_templates,
            save_template,
            delete_template,
            list_attachments,
            open_attachment,
            save_attachment,
            list_rules,
            save_rule,
            delete_rule,
            set_rule_enabled,
            run_rule,
            enable_rules,
            remove_account,
            add_google_account,
            add_imap_account,
            google_sign_in_available,
            contacts_overview,
            contact_detail,
            refresh_contacts,
            grant_contacts,
            remove_cached_contacts,
            import_contacts,
            suggest_recipients,
            set_contact_favourite,
            contact_details,
            export_vcards,
            block_address,
            cancel_sign_in,
            admin_consent_link,
            get_notifications,
            set_notifications,
            create_folder,
            rename_folder,
            delete_folder,
            sign_in,
            current_account,
            sign_out,
            check_session,
            setup_state,
            initialize_storage,
            keyring_status,
            sync_now,
            list_folders,
            list_messages,
            get_message,
            image_sender_allowed,
            set_image_sender,
            search_messages,
            set_read,
            set_flag,
            move_message,
            delete_message,
            copy_message,
            mark_spam,
            block_sender,
            get_theme,
            set_theme,
            send_mail,
            pending_actions,
            pending_details,
            data_folder_info,
            move_data_folder,
            retry_pending,
            discard_failed,
            list_calendars,
            list_events,
            rsvp_event,
            create_event,
            delete_event,
            open_link,
            log_js
        ])
        .setup(|app| {
            commands::prepare_opened_attachments();
            let handle = app.handle().clone();
            let handle2 = app.handle().clone();
            let cfg = app.config().app.windows[0].clone();
            // The main window loads in the background, hidden, while the splash animation plays.
            let main = tauri::WebviewWindowBuilder::from_config(app.handle(), &cfg)?
                .visible(false)
                // Developer tools only in debug builds (release builds also lack the "devtools" feature).
                .devtools(cfg!(debug_assertions))
                .on_navigation(move |url| allow_navigation(&handle, url))
                .on_new_window(move |url, _features| new_window_request(&handle2, url))
                .build()?;
            match tauri::WebviewWindowBuilder::new(app, "splash", tauri::WebviewUrl::App("splash.html".into()))
                // The splash only ever shows its own page: no links, no other pages, no windows.
                .devtools(cfg!(debug_assertions))
                .on_navigation(|url| links::classify(url, cfg!(dev)) == links::Action::Allow)
                .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
                .title("Graphite Mail")
                .inner_size(520.0, 520.0)
                .decorations(false)
                .resizable(false)
                .center()
                .always_on_top(true)
                .skip_taskbar(true)
                .build()
            {
                Ok(splash) => {
                    tauri::async_runtime::spawn(async move {
                        // Wait for the whole animation, and for the UI to be ready (but never longer than 12 s).
                        tokio::time::sleep(std::time::Duration::from_millis(SPLASH_MS)).await;
                        for _ in 0..180 {
                            if commands::ui_ready() {
                                break;
                            }
                            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                        }
                        let _ = main.show();
                        let _ = main.set_focus();
                        let _ = splash.close();
                    });
                }
                Err(e) => {
                    eprintln!("[graphite] splash window failed: {e}");
                    let _ = main.show();
                }
            }
            tauri::async_runtime::spawn(commands::run_background_sync(TauriHost(app.handle().clone())));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
