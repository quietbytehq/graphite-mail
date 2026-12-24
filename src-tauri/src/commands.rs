//! Backend commands shared by the desktop IPC adapters and other callers.

use crate::auth::{self, Account};
use crate::host::{Event, Host};
use crate::{
    attachments, calendar, contacts, drafts, folders, google, images, imap, later, links, local_contacts,
    mail, migrate, notify, outbox, rules, storage, sync,
};

pub type CmdResult<T> = Result<T, String>;

pub async fn sign_in(host: &dyn Host) -> CmdResult<Account> {
    auth::sign_in(|url| host.open_url(url).map_err(anyhow::Error::msg))
        .await
        .map_err(|e| e.to_string())
}

pub fn current_account() -> Option<Account> {
    auth::current_account()
}

pub fn sign_out() -> CmdResult<()> {
    for a in auth::accounts() {
        let _ = sync::forget_account_data(&a.email);
        imap::forget(&a.email);
    }
    auth::sign_out().map_err(|e| e.to_string())
}

pub fn list_accounts() -> Vec<Account> {
    auth::accounts()
}

/// Removes one account: its sign-in and its downloaded mail and calendar.
pub fn remove_account(email: String) -> CmdResult<()> {
    sync::forget_account_data(&email).map_err(|e| e.to_string())?;
    imap::forget(&email);
    auth::sign_out_account(Some(&email)).map_err(|e| e.to_string())
}

pub async fn add_google_account(host: &dyn Host) -> CmdResult<Account> {
    google::sign_in(|url| host.open_url(url).map_err(anyhow::Error::msg))
        .await
        .map_err(|e| e.to_string())
}

/// The Contacts view: directory and personal contacts matching `query` (optionally of one account), and how each
/// Microsoft account's contacts stand (not granted yet, blocked by the organisation, …).
pub fn contacts_overview(query: String, account: Option<String>) -> CmdResult<contacts::Overview> {
    contacts::overview(&query, account.as_deref()).map_err(|e| e.to_string())
}

pub fn contact_detail(id: String) -> CmdResult<contacts::Detail> {
    contacts::detail(&id).map_err(|e| e.to_string())
}

pub async fn refresh_contacts(account: Option<String>) -> CmdResult<Vec<contacts::AccountStatus>> {
    contacts::refresh(account.as_deref())
        .await
        .map_err(|e| e.to_string())
}

/// "Grant access": asks Microsoft for the Contacts permissions for one account (opens the browser), then syncs.
pub async fn grant_contacts(
    host: &dyn Host,
    email: String,
) -> CmdResult<Vec<contacts::AccountStatus>> {
    let acc = auth::accounts()
        .into_iter()
        .find(|a| a.email.eq_ignore_ascii_case(&email))
        .ok_or("Unknown account")?;
    if acc.provider != "microsoft" {
        return Err("Contacts are available for Microsoft 365 accounts.".into());
    }
    let open = |url: &str| host.open_url(url).map_err(anyhow::Error::msg);
    let got = auth::sign_in_scoped(open, acc.rules, true, Some(&email), acc.personal)
        .await
        .map_err(|e| e.to_string())?;
    if !got.email.eq_ignore_ascii_case(&email) {
        return Err(format!(
            "You signed in as {}, but this is for {email}. Please try again with {email}.",
            got.email
        ));
    }
    contacts::refresh(Some(&email))
        .await
        .map_err(|e| e.to_string())
}

/// Forgets one account's downloaded contacts (they stay on the server) until "Refresh contacts".
pub fn remove_cached_contacts(email: String) -> CmdResult<()> {
    contacts::remove_cached_for(&email).map_err(|e| e.to_string())
}

/// Details of several contacts at once (the right-click menu of a selection).
pub fn contact_details(ids: Vec<String>) -> CmdResult<Vec<contacts::Detail>> {
    ids.iter()
        .map(|id| contacts::detail(id))
        .collect::<anyhow::Result<_>>()
        .map_err(|e| e.to_string())
}

pub fn set_contact_favourite(id: String, on: bool) -> CmdResult<()> {
    contacts::set_favourite(&id, on).map_err(|e| e.to_string())
}

/// Saves contacts as a vCard 3.0 file at `path` (chosen in the save dialog); returns how many.
pub fn export_vcards(ids: Vec<String>, path: String) -> CmdResult<usize> {
    contacts::export_vcards(&ids, &path).map_err(|e| e.to_string())
}

/// Block sender for an address (Contacts view): a rule sending its mail to Junk.
pub async fn block_address(account: String, address: String) -> CmdResult<String> {
    rules::block_address(&account, &address)
        .await
        .map_err(|e| e.to_string())
}

/// "Import contacts…" (Gmail app-password accounts): a vCard or Google Contacts CSV file into the Imported group.
pub fn import_contacts(account: String, path: String) -> CmdResult<local_contacts::ImportReport> {
    local_contacts::import_file(&account, &path).map_err(|e| e.to_string())
}

/// To/Cc/Bcc suggestions while writing from `account` (Microsoft 365 contacts, or the local contacts of a Gmail
/// app-password account).
pub fn suggest_recipients(query: String, account: String) -> CmdResult<Vec<contacts::Suggestion>> {
    contacts::suggest(&query, &account, 8).map_err(|e| e.to_string())
}

/// Whether "Add Google account" can work in this build (false when it was built without the Google client secret).
pub fn google_sign_in_available() -> bool {
    google::sign_in_available()
}

/// Gives up on a browser sign-in that is still waiting (the user cancelled, or it took too long).
pub fn cancel_sign_in() {
    auth::cancel_sign_in();
}

/// Gmail with an app password (IMAP + SMTP): checks both servers accept it, then keeps it in the keyring.
/// Needs no Google sign-in client, so it works in every build.
pub async fn add_imap_account(
    email: String,
    password: String,
    settings: Option<imap::ImapSettings>,
) -> CmdResult<Account> {
    imap::add_account(&email, &password, settings)
        .await
        .map_err(|e| e.to_string())
}

/// The link a user can send their IT administrator to approve Graphite Mail for the organisation.
pub fn admin_consent_link(email: Option<String>) -> String {
    auth::admin_consent_url(email.as_deref())
}

/// Confirms the stored session still works by silently refreshing a token.
pub async fn check_session() -> CmdResult<bool> {
    Ok(auth::access_token().await.is_ok())
}

#[derive(serde::Serialize)]
pub struct SetupState {
    ready: bool,
    default_dir: String,
}

pub fn setup_state() -> CmdResult<SetupState> {
    Ok(SetupState {
        ready: storage::open_existing().map_err(|e| e.to_string())?,
        default_dir: storage::default_data_dir(),
    })
}

pub fn initialize_storage(path: String) -> CmdResult<()> {
    storage::initialize(&path).map_err(|e| e.to_string())
}

/// Whether the system keyring (sign-in tokens, app passwords) can be used, and if not, what to do: in the strict
/// snap the `password-manager-service` interface must be connected once.
pub fn keyring_status() -> auth::KeyringStatus {
    auth::keyring_status()
}

pub async fn sync_now(host: &dyn Host) -> CmdResult<sync::SyncReport> {
    let result = sync::sync_all().await.map_err(|e| e.to_string());
    if result.is_ok() {
        notify::announce(host);
    }
    host.sync_now_finished(&result);
    result
}

pub fn get_notifications() -> bool {
    notify::enabled()
}

pub fn set_notifications(host: &dyn Host, on: bool) -> CmdResult<()> {
    notify::set_setting("notifications", if on { "on" } else { "off" })
        .map_err(|e| e.to_string())?;
    if on {
        let _ = host.notify(
            "Graphite Mail",
            "Notifications are on. You'll see new Inbox mail here.",
        );
    }
    Ok(())
}

pub fn list_folders() -> CmdResult<Vec<mail::Folder>> {
    mail::folders().map_err(|e| e.to_string())
}

pub fn list_messages(
    folder_id: String,
    offset: i64,
    limit: i64,
) -> CmdResult<Vec<mail::MessageRow>> {
    mail::messages(&folder_id, offset, limit).map_err(|e| e.to_string())
}

/// Whether this sender's remote images are always loaded.
pub fn image_sender_allowed(address: String) -> CmdResult<bool> {
    images::allowed(&address).map_err(|e| e.to_string())
}

/// "Always load images from this sender" (allowed) or "Stop loading them".
pub fn set_image_sender(address: String, allowed: bool) -> CmdResult<()> {
    images::set(&address, allowed).map_err(|e| e.to_string())
}

pub async fn get_message(id: String) -> CmdResult<mail::MessageDetail> {
    // IMAP accounts download a body when it is first opened, if the background download hasn't reached it yet.
    // Offline, this gives up quickly and shows what is here; the next open tries again.
    match tokio::time::timeout(std::time::Duration::from_secs(15), imap::ensure_body(&id)).await {
        Ok(Err(e)) => eprintln!("[graphite] couldn't download the message: {e}"),
        Err(_) => eprintln!("[graphite] downloading the message took too long"),
        Ok(Ok(())) => {}
    }
    mail::message(&id).map_err(|e| e.to_string())
}

pub fn search_messages(query: String) -> CmdResult<Vec<mail::MessageRow>> {
    mail::search(&query, 200).map_err(|e| e.to_string())
}

pub fn set_read(id: String, read: bool) -> CmdResult<()> {
    outbox::set_read(&id, read).map_err(|e| e.to_string())
}

pub fn set_flag(id: String, flagged: bool) -> CmdResult<()> {
    outbox::set_flag(&id, flagged).map_err(|e| e.to_string())
}

pub fn move_message(id: String, folder_id: String) -> CmdResult<()> {
    outbox::move_to(&id, &folder_id).map_err(|e| e.to_string())
}

pub fn delete_message(id: String) -> CmdResult<()> {
    outbox::delete(&id).map_err(|e| e.to_string())
}

pub fn copy_message(id: String, folder_id: String) -> CmdResult<()> {
    outbox::copy_to(&id, &folder_id).map_err(|e| e.to_string())
}

pub fn mark_spam(id: String) -> CmdResult<()> {
    outbox::mark_spam(&id).map_err(|e| e.to_string())
}

/// Adds a server rule sending the message's sender to Junk / Spam; returns the blocked address.
pub async fn block_sender(id: String) -> CmdResult<String> {
    rules::block_sender(&id).await.map_err(|e| e.to_string())
}

/// The colour theme: "system" (follow the desktop) or one of the named themes.
pub fn get_theme() -> String {
    notify::theme()
}

pub fn set_theme(theme: String) -> CmdResult<()> {
    notify::set_theme(&theme).map_err(|e| e.to_string())
}

pub async fn send_mail(draft: outbox::Draft, send_at: Option<i64>) -> CmdResult<bool> {
    let later = send_at.is_some();
    outbox::send_later(draft, send_at).map_err(|e| e.to_string())?;
    if later {
        return Ok(true); // waits in the queue for its time
    }
    // Try to send right away; if offline it stays queued for the next sync.
    Ok(outbox::replay().await.is_ok())
}

pub fn pending_actions() -> CmdResult<i64> {
    outbox::pending_count().map_err(|e| e.to_string())
}

pub fn pending_details() -> CmdResult<Vec<outbox::QueueItem>> {
    outbox::overview().map_err(|e| e.to_string())
}

/// Puts changes that were rejected back in line for another try, and tries them now.
pub async fn retry_pending() -> CmdResult<()> {
    outbox::retry_failed().map_err(|e| e.to_string())?;
    outbox::replay()
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Gives up on changes the server rejected.
pub fn discard_failed() -> CmdResult<()> {
    outbox::discard_failed().map_err(|e| e.to_string())
}

pub fn data_folder_info() -> CmdResult<migrate::Info> {
    migrate::info().map_err(|e| e.to_string())
}

/// Moves the database and saved mail to a new folder, safely. Progress is sent as "migration-progress" events.
pub async fn move_data_folder(host: impl Host + 'static, target: String) -> CmdResult<String> {
    tokio::task::spawn_blocking(move || {
        migrate::run(&target, |progress| {
            host.emit(Event::MigrationProgress(progress))
        })
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

pub async fn list_attachments(message_id: String) -> CmdResult<Vec<attachments::AttachmentRow>> {
    attachments::list(&message_id)
        .await
        .map_err(|e| e.to_string())
}

/// Downloads (if needed) and opens an attachment with the system's default program.
pub async fn open_attachment(host: &dyn Host, id: String) -> CmdResult<()> {
    let path = attachments::prepare_open(&id)
        .await
        .map_err(|e| e.to_string())?;
    host.open_path(&path)
}

pub async fn save_attachment(id: String, dest: String) -> CmdResult<String> {
    attachments::save(&id, &dest)
        .await
        .map(|p| p.to_string_lossy().into_owned())
        .map_err(|e| e.to_string())
}

pub fn save_draft(draft: drafts::DraftRow) -> CmdResult<String> {
    drafts::save(draft).map_err(|e| e.to_string())
}

pub fn list_drafts() -> CmdResult<Vec<drafts::DraftRow>> {
    drafts::list().map_err(|e| e.to_string())
}

pub fn delete_draft(id: String) -> CmdResult<()> {
    drafts::delete(&id).map_err(|e| e.to_string())
}

pub fn get_signature(email: String) -> String {
    drafts::get_signature(&email)
}

pub fn set_signature(email: String, text: String) -> CmdResult<()> {
    drafts::set_signature(&email, &text).map_err(|e| e.to_string())
}

pub fn snooze_message(id: String, until: i64) -> CmdResult<()> {
    later::snooze(&id, until).map_err(|e| e.to_string())
}

pub fn unsnooze_message(id: String) -> CmdResult<()> {
    later::unsnooze(&id).map_err(|e| e.to_string())
}

pub fn list_snoozed() -> CmdResult<Vec<later::Snoozed>> {
    later::snoozed().map_err(|e| e.to_string())
}

pub fn list_scheduled() -> CmdResult<Vec<later::Scheduled>> {
    later::scheduled().map_err(|e| e.to_string())
}

pub async fn send_scheduled_now(seq: i64) -> CmdResult<()> {
    later::send_now(seq).map_err(|e| e.to_string())?;
    let _ = outbox::replay().await;
    Ok(())
}

/// Stops a scheduled message and puts it back in Drafts; returns the draft's id.
pub fn cancel_scheduled(seq: i64) -> CmdResult<String> {
    later::cancel(seq).map_err(|e| e.to_string())
}

pub fn list_templates() -> Vec<later::Template> {
    later::templates()
}

pub fn save_template(name: String, html: String) -> CmdResult<later::Template> {
    later::save_template(&name, &html).map_err(|e| e.to_string())
}

pub fn delete_template(id: String) -> CmdResult<()> {
    later::delete_template(&id).map_err(|e| e.to_string())
}

pub fn list_rules() -> CmdResult<Vec<rules::RuleView>> {
    rules::list().map_err(|e| e.to_string())
}

/// Creates a rule, or updates it when it has an id.
pub async fn save_rule(rule: rules::Rule) -> CmdResult<()> {
    if rule.id.is_some() {
        rules::update(rule).await
    } else {
        rules::create(rule).await.map(|_| ())
    }
    .map_err(|e| e.to_string())
}

pub async fn delete_rule(id: String) -> CmdResult<()> {
    rules::delete(&id).await.map_err(|e| e.to_string())
}

pub async fn set_rule_enabled(id: String, on: bool) -> CmdResult<()> {
    rules::set_enabled(&id, on).await.map_err(|e| e.to_string())
}

/// Applies a rule to the mail already in a folder; returns how many messages it matched.
pub async fn run_rule(id: String, folder_id: String) -> CmdResult<usize> {
    let n = rules::run_now(&id, &folder_id).map_err(|e| e.to_string())?;
    let _ = outbox::replay().await;
    Ok(n)
}

/// One-time extra permission for mail rules on one account (opens the browser).
pub async fn enable_rules(host: &dyn Host, email: String) -> CmdResult<Account> {
    let open = |url: &str| host.open_url(url).map_err(anyhow::Error::msg);
    let found = auth::accounts()
        .into_iter()
        .find(|a| a.email.eq_ignore_ascii_case(&email))
        .ok_or("Unknown account")?;
    if found.provider == imap::PROVIDER {
        return Ok(found); // rules of app-password accounts are kept on this computer: nothing to allow
    }
    let provider = found.provider;
    let acc = if provider == "google" {
        google::sign_in_with(open, true, Some(&email)).await
    } else {
        auth::sign_in_with(open, true, Some(&email)).await
    }
    .map_err(|e| e.to_string())?;
    if !acc.email.eq_ignore_ascii_case(&email) {
        return Err(format!(
            "You signed in as {}, but this rule belongs to {email}. Please try again with {email}.",
            acc.email
        ));
    }
    Ok(acc)
}

pub fn list_calendars() -> CmdResult<Vec<calendar::Calendar>> {
    calendar::calendars().map_err(|e| e.to_string())
}

pub fn list_events(start: i64, end: i64) -> CmdResult<Vec<calendar::Event>> {
    calendar::events(start, end).map_err(|e| e.to_string())
}

pub async fn rsvp_event(id: String, response: String) -> CmdResult<()> {
    calendar::rsvp(&id, &response).map_err(|e| e.to_string())?;
    let _ = outbox::replay().await;
    Ok(())
}

pub async fn create_event(event: calendar::NewEvent) -> CmdResult<String> {
    let id = calendar::create(event).map_err(|e| e.to_string())?;
    let _ = outbox::replay().await;
    Ok(id)
}

pub async fn delete_event(id: String) -> CmdResult<()> {
    calendar::delete(&id).map_err(|e| e.to_string())?;
    let _ = outbox::replay().await;
    Ok(())
}

/// Opens a web link in the system browser (used by the UI, e.g. "Join meeting"). Only http/https are accepted.
pub fn open_link(host: &dyn Host, url: String) -> CmdResult<()> {
    let u = links::external(&url)?;
    eprintln!("[graphite] opening link: {u}");
    host.open_url(u.as_str()).inspect_err(|e| {
        eprintln!("[graphite] open_link failed: {e}");
    })
}

/// The UI has drawn its first screen; the splash may hand over to the main window.
static UI_READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(crate) fn ui_ready() -> bool {
    UI_READY.load(std::sync::atomic::Ordering::SeqCst)
}

pub fn app_ready() {
    UI_READY.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Lets the UI report JavaScript errors to the terminal for debugging.
pub fn log_js(message: String) {
    eprintln!("[graphite][ui] {message}");
}

pub async fn create_folder(
    name: String,
    parent_id: Option<String>,
    account: Option<String>,
) -> CmdResult<String> {
    folders::create(&name, parent_id.as_deref(), account.as_deref())
        .await
        .map_err(|e| e.to_string())
}

pub async fn rename_folder(id: String, name: String) -> CmdResult<()> {
    folders::rename(&id, &name).await.map_err(|e| e.to_string())
}

pub async fn delete_folder(id: String) -> CmdResult<()> {
    folders::delete(&id).await.map_err(|e| e.to_string())
}

/// Clear the private cache of attachments opened by a previous run.
pub fn prepare_opened_attachments() {
    attachments::clear_temp();
}

/// Sync every minute while signed in and publish the result after each pass.
pub async fn run_background_sync(host: impl Host) {
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        if auth::current_account().is_some() && storage::read_bootstrap().is_some() {
            let result = sync::sync_all().await.map_err(|e| e.to_string());
            match &result {
                Ok(_) => notify::announce(&host),
                Err(e) => eprintln!("[graphite] background sync failed: {e}"),
            }
            host.emit(Event::SyncFinished(result));
        }
    }
}
