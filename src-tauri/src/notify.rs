//! Desktop notifications for newly arrived Inbox mail.
//! A small key/value table remembers the newest message already announced, so nothing is shown twice
//! and the very first sync (the whole mailbox) never floods the desktop.

use crate::{host::Host, storage};
use anyhow::Result;
use rusqlite::{params, OptionalExtension};

pub fn get_setting(key: &str) -> Option<String> {
    storage::with_db(|db| {
        db.execute_batch("CREATE TABLE IF NOT EXISTS app_settings (key TEXT PRIMARY KEY, value TEXT NOT NULL)")?;
        Ok(db.query_row("SELECT value FROM app_settings WHERE key=?1", [key], |r| r.get(0)).optional()?)
    })
    .ok()
    .flatten()
}

pub fn set_setting(key: &str, value: &str) -> Result<()> {
    storage::with_db(|db| {
        db.execute_batch("CREATE TABLE IF NOT EXISTS app_settings (key TEXT PRIMARY KEY, value TEXT NOT NULL)")?;
        db.execute(
            "INSERT INTO app_settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )?;
        Ok(())
    })
}

/// Colour themes the UI offers ("system" follows the desktop's light/dark choice). Dark is what a new install shows.
pub const THEMES: [&str; 3] = ["system", "dark", "light"];
pub const DEFAULT_THEME: &str = "dark";

/// The six themes of 1.8 to 1.12, mapped to the nearest of today's two.
fn from_old_theme(t: &str) -> Option<&'static str> {
    match t {
        "white" | "lightgrey" | "mediumgrey" | "colourful" => Some("light"),
        "darkgrey" | "black" => Some("dark"),
        _ => None,
    }
}

pub fn theme() -> String {
    match get_setting("theme") {
        Some(t) if THEMES.contains(&t.as_str()) => t,
        Some(t) => from_old_theme(&t).unwrap_or(DEFAULT_THEME).into(),
        None => DEFAULT_THEME.into(),
    }
}

pub fn set_theme(theme: &str) -> Result<()> {
    if !THEMES.contains(&theme) {
        anyhow::bail!("Unknown theme {theme}");
    }
    set_setting("theme", theme)
}

pub fn enabled() -> bool {
    get_setting("notifications").as_deref() != Some("off")
}

#[derive(Debug, PartialEq)]
pub struct NewMail {
    pub sender: String,
    pub subject: String,
}

/// Unread Inbox messages newer than the last announced one; advances the marker.
pub fn collect_new() -> Result<Vec<NewMail>> {
    let newest: Option<i64> = storage::with_db(|db| {
        Ok(db.query_row(
            "SELECT MAX(m.received_at) FROM messages m JOIN folders f ON f.id=m.folder_id WHERE f.well_known_name='inbox'",
            [],
            |r| r.get(0),
        )?)
    })?;
    let Some(newest) = newest else { return Ok(vec![]) };
    let marker = get_setting("notified_up_to").and_then(|v| v.parse::<i64>().ok());
    set_setting("notified_up_to", &newest.to_string())?;
    let Some(since) = marker else { return Ok(vec![]) }; // first run: just remember where we are
    storage::with_db(|db| {
        let mut st = db.prepare(
            "SELECT COALESCE(m.sender_name, m.sender_address, 'Someone'), COALESCE(m.subject, '(no subject)')
             FROM messages m JOIN folders f ON f.id=m.folder_id
             WHERE f.well_known_name='inbox' AND m.is_read=0 AND m.received_at > ?1
             ORDER BY m.received_at DESC LIMIT 50",
        )?;
        let rows = st.query_map([since], |r| Ok(NewMail { sender: r.get(0)?, subject: r.get(1)? }))?;
        Ok(rows.collect::<Result<_, _>>()?)
    })
}

/// Shows one notification per message, or a single summary when many arrive at once.
pub fn announce(host: &dyn Host) {
    if !enabled() {
        let _ = collect_new(); // keep the marker moving so turning it back on doesn't replay old mail
        return;
    }
    let new = match collect_new() {
        Ok(n) => n,
        Err(e) => {
            eprintln!("[graphite] notification check failed: {e}");
            return;
        }
    };
    let show = |title: &str, body: &str| {
        if let Err(e) = host.notify(title, body) {
            eprintln!("[graphite] notification failed: {e}");
        }
    };
    match new.len() {
        0 => {}
        1..=3 => new.iter().rev().for_each(|m| show(&m.sender, &m.subject)),
        n => show(&format!("{n} new messages"), &format!("Latest from {}: {}", new[0].sender, new[0].subject)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_run_is_silent_then_reports_only_new_unread() {
        let _guard = storage::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = std::env::temp_dir().join(format!("gm-notify-{}", uuid::Uuid::new_v4()));
        unsafe { std::env::set_var("XDG_CONFIG_HOME", tmp.join("cfg")) };
        storage::initialize(tmp.join("vault").to_str().unwrap()).unwrap();
        storage::with_db(|db| {
            db.execute_batch(
                "INSERT INTO accounts(id,email,display_name,created_at) VALUES('a','me@x.com','Me',0);
                 INSERT INTO folders(id,account_id,remote_id,display_name,well_known_name) VALUES('in','a','rin','Inbox','inbox');
                 INSERT INTO folders(id,account_id,remote_id,display_name) VALUES('p','a','rp','Projects');
                 INSERT INTO messages(id,account_id,folder_id,remote_id,subject,sender_name,received_at) VALUES('old','a','in','r1','Old','Ann',100);",
            )?;
            Ok(())
        })
        .unwrap();
        assert!(collect_new().unwrap().is_empty()); // first sync: silent
        storage::with_db(|db| {
            db.execute_batch(
                "INSERT INTO messages(id,account_id,folder_id,remote_id,subject,sender_name,received_at,is_read) VALUES('n1','a','in','r2','Hello','Bob',200,0);
                 INSERT INTO messages(id,account_id,folder_id,remote_id,subject,sender_name,received_at,is_read) VALUES('n2','a','in','r3','Seen','Cy',210,1);
                 INSERT INTO messages(id,account_id,folder_id,remote_id,subject,sender_name,received_at,is_read) VALUES('n3','a','p','r4','Other folder','Di',220,0);",
            )?;
            Ok(())
        })
        .unwrap();
        assert_eq!(collect_new().unwrap(), vec![NewMail { sender: "Bob".into(), subject: "Hello".into() }]);
        assert!(collect_new().unwrap().is_empty()); // nothing announced twice

        // the theme is kept in app settings: dark until chosen, unknown values refused, older themes mapped, a damaged one dark
        assert_eq!(theme(), "dark");
        set_theme("light").unwrap();
        assert_eq!(theme(), "light");
        assert!(set_theme("neon").is_err());
        assert!(set_theme("colourful").is_err()); // only today's names can be saved
        assert_eq!(theme(), "light");
        set_theme("system").unwrap();
        assert_eq!(theme(), "system");
        set_setting("theme", "colourful").unwrap(); // saved by 1.12
        assert_eq!(theme(), "light");
        set_setting("theme", "black").unwrap();
        assert_eq!(theme(), "dark");
        set_setting("theme", "neon").unwrap();
        assert_eq!(theme(), "dark");
    }
}
