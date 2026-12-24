# Graphite Mail: office workspace roadmap

The goal: a mail, calendar and contacts app that looks and works like part of an office suite (ONLYOFFICE-style), with every feature working for **Microsoft 365 / Outlook.com** and **Gmail**. A feature uses the provider's own server feature where one exists, so it shows up on the phone and the web too. Where the provider has none, it runs locally in Graphite and says so.

Branch: `feature/post-workspace`. Each phase is its own pull request. Nothing is merged or tagged without Faisal.

## Phase 1: workspace look, Dark and Light (this PR)

- A tab strip on top with the app mark. The first tab is the workspace (Mail, Calendar or Contacts). A message can open in its own tab (double-click it, or use "Open in its own tab"). The message being written also gets a tab, so it no longer covers the mail.
- A flat ribbon (Home, Folder, View), a side pane with Calendar and Contacts as rows above the mailboxes, a compact message list on top with the reader below, and a status bar (sync state, accounts, queue, theme, Settings, sign out).
- Two themes, Dark and Light. Dark is the default for new installs. "Match system" stays available. A Light/Dark switch sits in the tab strip.
- Older saved themes carry over: White, Light Grey, Medium Grey and Colourful become Light; Dark Grey and Black become Dark. This happens in both the app and the Rust settings.

## Phase 2: links to the office suite

| Feature | Microsoft 365 | Gmail | How |
|---|---|---|---|
| Open an attachment in Write, Ledger or Proof | yes | yes | Local: hand the saved file to the ONLYOFFICE desktop editors when they're installed, otherwise to the default app |
| "Send as email" from the editors | yes | yes | Local: a `graphite-mail --compose --attach <file>` entry point (and mailto with an attachment) |
| Save an email as PDF | yes | yes | Local: render the sanitised message, print to PDF |
| Mail merge (Ledger list + Write letter) | yes | yes | Local: merge, then send through the normal outbox one by one with a rate limit |

## Phase 3: everyday mail

Done in the second PR: scheduled send (local, both providers), snooze, templates, unread first. Still to do: HTML signatures per account and conversation view.

| Feature | Microsoft 365 | Gmail | How |
|---|---|---|---|
| Scheduled send | yes | yes | Local outbox with a send-at time. Graph's deferred delivery (`PidTagDeferredSendTime`) is used when the computer may be off. Gmail has no send-later API, so for Gmail the app must be running (the UI says so). |
| Snooze | yes | yes | Local: move to a Snoozed folder or label, bring it back at the time. Works offline. |
| Templates and quick replies | yes | yes | Local templates, shared by all accounts |
| Signature per account | yes | yes | Already stored per account. Add HTML signatures and a choice for new mail vs replies. |
| Conversation view | yes | yes | Graph `conversationId`. Gmail API `threadId`, or `X-GM-THRID` over IMAP. Grouped locally. |
| Unread first / Focused | yes | partial | Unread-first is local for both. Focused uses Graph `inferenceClassification`. Gmail's categories (Primary) map through labels (`CATEGORY_PERSONAL`). |

## Phase 4: calendar and tasks

| Feature | Microsoft 365 | Gmail | How |
|---|---|---|---|
| Email to task | yes | local | Microsoft To Do through Graph (`/me/todo/lists`). Gmail: local tasks, plus Google Tasks once Google sign-in is verified. |
| Email to meeting | yes | yes* | Graph events. *Gmail calendar needs Google sign-in (Phase 6). Until then it's an .ics invite sent by mail. |
| Today panel (next meetings, flagged mail, tasks) | yes | yes | Local view over synced data |
| Free/busy when inviting | yes | later | Graph `getSchedule`. Gmail needs the Calendar API (Phase 6). |

## Phase 5: search

| Feature | Microsoft 365 | Gmail | How |
|---|---|---|---|
| One search across mail, contacts, calendar and attachments' names | yes | yes | Local full-text index (SQLite FTS5) over everything synced, plus server search when online |
| Saved searches (shown in the side pane) | yes | yes | Local |

## Phase 6: later

- Google sign-in for Gmail calendar and contacts, once Google's app verification is done. The client secret never goes into public builds.
- S/MIME (Microsoft 365) and PGP (any account).
- Shared and delegated mailboxes (Graph). Gmail delegation where the account allows it.

## Working rules

- Development, builds and tests happen on the dev VM `Faisal-Dev`, in `~/projects/graphite-mail`. Builds are logged to `~/build-logs/`.
- Small commits pushed to the feature branch. Releases (v* tags, Snap Store) are Faisal's call.
- No secrets in the repo. No school or employer data in screenshots or test data.
