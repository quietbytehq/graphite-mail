//! Snoozed mail, scheduled sending and saved templates.
//!
//! All three are kept on this computer, so they work the same for Microsoft 365, Outlook.com, Gmail and other IMAP
//! accounts: neither Microsoft Graph nor the Gmail API offers snooze or send-later to apps. The catch is that the app
//! has to be running when the time comes; the next sync after that (at most a minute) does the work.

use anyhow::{bail, Result};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{drafts, notify, storage};

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

// ---- Snooze ----

#[derive(Serialize, Debug, PartialEq)]
pub struct Snoozed {
    pub message_id: String,
    pub until: i64,
}

/// Hides a message until `until` (Unix seconds); it comes back unread.
pub fn snooze(id: &str, until: i64) -> Result<()> {
    if until <= now() {
        bail!("Choose a time in the future.");
    }
    storage::with_db(|db| {
        let n = db.execute(
            "INSERT INTO snoozed(message_id, until) SELECT id, ?2 FROM messages WHERE id=?1
             ON CONFLICT(message_id) DO UPDATE SET until=excluded.until",
            params![id, until],
        )?;
        if n == 0 {
            bail!("That message is no longer here.");
        }
        Ok(())
    })
}

/// Brings a snoozed message back now.
pub fn unsnooze(id: &str) -> Result<()> {
    storage::with_db(|db| {
        db.execute("DELETE FROM snoozed WHERE message_id=?1", [id])?;
        Ok(())
    })
}

pub fn snoozed() -> Result<Vec<Snoozed>> {
    storage::with_db(|db| {
        let mut st = db.prepare("SELECT message_id, until FROM snoozed ORDER BY until")?;
        let rows = st.query_map([], |r| Ok(Snoozed { message_id: r.get(0)?, until: r.get(1)? }))?;
        Ok(rows.collect::<Result<_, _>>()?)
    })
}

/// Brings back the mail whose time has come, marked unread so it is noticed (the change syncs to the server).
pub fn wake_due() -> Result<Vec<String>> {
    let due: Vec<String> = storage::with_db(|db| {
        let tx = db.unchecked_transaction()?;
        let ids = {
            let mut st = tx.prepare("SELECT message_id FROM snoozed WHERE until <= ?1")?;
            let rows = st.query_map([now()], |r| r.get::<_, String>(0))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        tx.execute("DELETE FROM snoozed WHERE until <= ?1", [now()])?;
        tx.commit()?;
        Ok(ids)
    })?;
    for id in &due {
        if let Err(e) = crate::outbox::set_read(id, false) {
            eprintln!("[graphite] a snoozed message came back but couldn't be marked unread: {e}");
        }
    }
    Ok(due)
}

// ---- Scheduled sending ----

#[derive(Serialize, Debug)]
pub struct Scheduled {
    pub seq: i64,
    pub send_at: i64,
    pub subject: String,
    pub to: Vec<String>,
    pub from: Option<String>,
}

/// Messages waiting for their send time (the queue holds them with `next_retry_at` = the send time).
pub fn scheduled() -> Result<Vec<Scheduled>> {
    storage::with_db(|db| {
        let mut st = db.prepare(
            "SELECT q.seq_id, (CASE WHEN q.operation='SEND' AND json_valid(q.payload_json) THEN COALESCE(json_extract(q.payload_json,'$.send_at'),0) ELSE 0 END), q.payload_json, a.email
             FROM offline_mutation_queue q LEFT JOIN accounts a ON a.id=q.account_id
             WHERE q.failed=0 AND (CASE WHEN q.operation='SEND' AND json_valid(q.payload_json) THEN COALESCE(json_extract(q.payload_json,'$.send_at'),0) ELSE 0 END) > ?1
             ORDER BY 2",
        )?;
        let rows = st.query_map([now()], |r| {
            let p: Value = serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or(Value::Null);
            Ok(Scheduled {
                seq: r.get(0)?,
                send_at: r.get(1)?,
                subject: p["subject"].as_str().unwrap_or("").into(),
                to: p["to"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default(),
                from: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    })
}

/// Sends a scheduled message at the next sync instead of waiting.
pub fn send_now(seq: i64) -> Result<()> {
    storage::with_db(|db| {
        let n = db.execute(
            "UPDATE offline_mutation_queue SET next_retry_at=0, payload_json=json_remove(payload_json,'$.send_at')
             WHERE seq_id=?1 AND operation='SEND' AND failed=0",
            [seq],
        )?;
        if n == 0 {
            bail!("That message has already been sent.");
        }
        Ok(())
    })
}

/// Stops a scheduled message and puts it back in Drafts (with its original attachments). Returns the draft's id.
pub fn cancel(seq: i64) -> Result<String> {
    let found: Option<(String, String, Option<String>)> = storage::with_db(|db| {
        Ok(db
            .query_row(
                "SELECT q.payload_json, q.local_entity_id, a.email FROM offline_mutation_queue q
                 LEFT JOIN accounts a ON a.id=q.account_id
                 WHERE q.seq_id=?1 AND q.failed=0 AND (CASE WHEN q.operation='SEND' AND json_valid(q.payload_json) THEN COALESCE(json_extract(q.payload_json,'$.send_at'),0) ELSE 0 END) > ?2",
                params![seq, now()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?)
    })?;
    let Some((payload, entity, from)) = found else {
        bail!("That message is already on its way, so it can't be stopped.");
    };
    let p: Value = serde_json::from_str(&payload)?;
    let list = |k: &str| p[k].as_array().map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default();
    let mode = p["mode"].as_str().unwrap_or("new").to_string();
    let id = drafts::save(drafts::DraftRow {
        reply_to: (mode != "new").then_some(entity),
        mode,
        from,
        to: list("to"),
        cc: list("cc"),
        bcc: list("bcc"),
        subject: p["subject"].as_str().unwrap_or("").into(),
        html: p["html"].as_str().unwrap_or("").into(),
        attachments: p["source_paths"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default(),
        ..Default::default()
    })?;
    storage::with_db(|db| {
        db.execute("DELETE FROM offline_mutation_queue WHERE seq_id=?1", [seq])?;
        Ok(())
    })?;
    Ok(id)
}

// ---- Templates ----

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Template {
    pub id: String,
    pub name: String,
    pub html: String,
}

pub fn templates() -> Vec<Template> {
    notify::get_setting("templates").and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Saves a template; one with the same name (any case) is replaced.
pub fn save_template(name: &str, html: &str) -> Result<Template> {
    let name = name.trim();
    if name.is_empty() {
        bail!("Give the template a name.");
    }
    let mut all = templates();
    let id = all
        .iter()
        .find(|t| t.name.eq_ignore_ascii_case(name))
        .map(|t| t.id.clone())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    all.retain(|t| t.id != id);
    let t = Template { id, name: name.into(), html: html.into() };
    all.push(t.clone());
    all.sort_by_key(|t| t.name.to_lowercase());
    notify::set_setting("templates", &serde_json::to_string(&all)?)?;
    Ok(t)
}

pub fn delete_template(id: &str) -> Result<()> {
    let mut all = templates();
    all.retain(|t| t.id != id);
    notify::set_setting("templates", &serde_json::to_string(&all)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(tag: &str) {
        let tmp = std::env::temp_dir().join(format!("gm-later-{tag}-{}", uuid::Uuid::new_v4()));
        unsafe { std::env::set_var("XDG_CONFIG_HOME", tmp.join("cfg")) };
        storage::initialize(tmp.join("vault").to_str().unwrap()).unwrap();
        storage::with_db(|db| {
            db.execute_batch(
                "INSERT INTO accounts(id,email,display_name,created_at) VALUES('a','me@x.com','Me',0);
                 INSERT INTO folders(id,account_id,remote_id,display_name,well_known_name) VALUES('in','a','rin','Inbox','inbox');
                 INSERT INTO messages(id,account_id,folder_id,remote_id,subject,sender_name,received_at,is_read) VALUES('m1','a','in','r1','Hello','Ann',100,1);
                 INSERT INTO messages(id,account_id,folder_id,remote_id,subject,sender_name,received_at,is_read) VALUES('m2','a','in','r2','Other','Bob',200,1);",
            )?;
            Ok(())
        })
        .unwrap();
    }
    fn ids(folder: &str) -> Vec<String> {
        crate::mail::messages(folder, 0, 50).unwrap().into_iter().map(|m| m.id).collect()
    }

    #[test]
    fn snoozed_mail_leaves_the_folder_and_comes_back_unread() {
        let _g = storage::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        setup("snooze");
        assert!(snooze("m1", now() - 5).is_err(), "only a time in the future");
        assert!(snooze("nope", now() + 60).is_err(), "only a message that exists");
        snooze("m1", now() + 3600).unwrap();
        assert_eq!(ids("in"), ["m2"]);
        assert_eq!(ids("all-inboxes"), ["m2"]);
        assert_eq!(ids("snoozed"), ["m1"]);
        assert!(wake_due().unwrap().is_empty(), "not yet");
        // time passes
        storage::with_db(|db| Ok(db.execute("UPDATE snoozed SET until=?1", [now() - 1])?)).unwrap();
        assert_eq!(wake_due().unwrap(), ["m1"]);
        assert_eq!(ids("in"), ["m2", "m1"]);
        assert!(ids("snoozed").is_empty());
        let unread: bool = storage::with_db(|db| Ok(db.query_row("SELECT is_read=0 FROM messages WHERE id='m1'", [], |r| r.get(0))?)).unwrap();
        assert!(unread, "it comes back unread");
        // unsnooze brings it back straight away
        snooze("m2", now() + 60).unwrap();
        unsnooze("m2").unwrap();
        assert!(snoozed().unwrap().is_empty());
    }

    #[test]
    fn scheduled_mail_waits_and_can_be_sent_now_or_put_back_in_drafts() {
        let _g = storage::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        setup("sched");
        let make = |_at: Option<i64>| crate::outbox::Draft {
            mode: "new".into(), reply_to: None, to: vec!["b@y.com".into()], cc: vec![], bcc: vec!["c@z.com".into()],
            subject: "Timetable".into(), html: "<p>Hi</p>".into(), from: Some("me@x.com".into()), attachments: vec![],
        };
        let send = |at: Option<i64>| crate::outbox::send_later(make(at), at);
        assert!(send(Some(now() - 10)).is_err(), "a send time in the past is refused");
        send(Some(now() + 3600)).unwrap();
        let s = scheduled().unwrap();
        assert_eq!(s.len(), 1);
        assert_eq!((s[0].subject.as_str(), s[0].to.clone(), s[0].from.as_deref()), ("Timetable", vec!["b@y.com".to_string()], Some("me@x.com")));
        assert_eq!(crate::outbox::pending_count().unwrap(), 0, "a scheduled message isn't 'waiting to sync'");
        // the queue holds it back until its time
        let held: i64 = storage::with_db(|db| Ok(db.query_row("SELECT next_retry_at FROM offline_mutation_queue", [], |r| r.get(0))?)).unwrap();
        assert!(held > now() + 3500);
        // put back in Drafts, with the blind copy kept
        let id = cancel(s[0].seq).unwrap();
        assert!(scheduled().unwrap().is_empty());
        let d = drafts::list().unwrap().into_iter().find(|d| d.id.as_deref() == Some(id.as_str())).unwrap();
        assert_eq!((d.to.as_str(), d.bcc.as_str(), d.subject.as_str()), ("b@y.com", "c@z.com", "Timetable"));
        // or sent now
        send(Some(now() + 3600)).unwrap();
        let seq = scheduled().unwrap()[0].seq;
        send_now(seq).unwrap();
        assert!(scheduled().unwrap().is_empty());
        assert_eq!(crate::outbox::pending_count().unwrap(), 1);
        assert!(cancel(seq).is_err(), "once it's going it can't be stopped");
    }

    #[test]
    fn templates_are_kept_by_name() {
        let _g = storage::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        setup("tpl");
        assert!(templates().is_empty());
        assert!(save_template("  ", "<p>x</p>").is_err());
        let a = save_template("Thanks", "<p>Thank you!</p>").unwrap();
        save_template("Absent", "<p>I'm away</p>").unwrap();
        let again = save_template("thanks", "<p>Many thanks!</p>").unwrap();
        assert_eq!(a.id, again.id, "same name replaces");
        assert_eq!(templates().iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["Absent", "thanks"]);
        delete_template(&a.id).unwrap();
        assert_eq!(templates().len(), 1);
    }
}
