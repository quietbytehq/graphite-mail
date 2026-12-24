# Graphite Mail: office workspace roadmap

The goal is a mail, calendar and contacts app that looks and works like part of an office suite (ONLYOFFICE-style).

**The rule for every feature:** it uses something Office 365 / Outlook.com itself provides, so it behaves the same in Outlook on the web and on the phone. Gmail accounts get a feature only where Gmail offers the same thing to apps. There are no features that exist only on this computer.

Branch: `feature/post-workspace`. Nothing is merged or tagged without Faisal.

## Phase 1: workspace look, Dark and Light (done)

- A tab strip on top: the workspace tab (Mail, Calendar or Contacts), messages opened in their own tab, and the message being written in its own tab.
- A flat ribbon, Calendar and Contacts as rows in the side pane, a compact list above the reader, and a status bar.
- Dark (the default) and Light, plus Match system. Older saved themes are mapped to the nearest one.

## Phase 2: links to the office suite

- **Attachments open in the sister apps** (approved, done): documents in Write, spreadsheets and CSV in Ledger, presentations in Deck, PDFs in Proof, each in its own window (`/opt/quietbyte-office/quietbyte-office --force-use-window <file>`). Other files, the snap (which can't see `/opt`; the default app is normally the suite there too) and Windows (until the suite has a Windows build) use the default app.
- Not approved yet: "Send as email" from the editors, save an email as PDF, mail merge.

## Phase 3: everyday mail

| Feature | Microsoft 365 / Outlook.com | Gmail | Status |
|---|---|---|---|
| Send later | The server holds the message in the Outbox and sends it at the time (deferred send, MAPI `PidTagDeferredSendTime` as a Graph extended property). Deleting it from the Outbox cancels it. | Not offered (Gmail has no send-later for apps) | Done |
| Unread first | A sort order for the list on screen; nothing is stored | Same | Done |
| Conversation view | Graph `conversationId` | Gmail `threadId` / `X-GM-THRID` | To do |
| Snooze | Not available to apps (Graph only snoozes calendar reminders) | Not available | Dropped |
| Templates | Not available to apps | Not available | Dropped |
| HTML signatures per account | Not available (Microsoft has no plans for roaming signatures in Graph) | Not available | Dropped; the existing simple signature stays |

## Phase 4: Office 365 features

| Feature | Microsoft 365 / Outlook.com | Gmail |
|---|---|---|
| Focused inbox | Graph `inferenceClassification` | Not offered |
| Flags with due dates | Graph `followupFlag` | Not offered (Gmail stars have no dates) |
| Categories | Graph `outlookCategories` and message `categories` | Labels (already supported) |
| Email to task | Microsoft To Do through Graph | Google Tasks, once Google sign-in is verified |
| Free/busy when inviting | Graph `getSchedule` | Google Calendar free/busy, once Google sign-in is verified |

## Phase 5: search

| Feature | Microsoft 365 / Outlook.com | Gmail |
|---|---|---|
| Search the whole mailbox on the server | Graph `$search` | Gmail search |
| Saved searches | Exchange search folders (Graph `mailSearchFolder`), shown in Outlook too | Not offered |

## Later

- Google sign-in for Gmail calendar, contacts and tasks, once Google's app verification is done. The client secret never goes into public builds.
- Shared and delegated mailboxes (Graph).

## Working rules

- Development, builds and tests happen on the dev VM `Faisal-Dev`, in `~/projects/graphite-mail`. Builds are logged to `~/build-logs/`.
- Small commits pushed to the feature branch. Releases (v* tags, Snap Store) are Faisal's call.
- No secrets in the repo. No school or employer data in screenshots or test data.
