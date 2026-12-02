//! Help menu: community and project links (the frontend opens `Event::OpenUrl`).

use serde_json::{Value, json};

use super::{CommandSpec, always, str_p};
use crate::{Event, Result, Session, cmd};

fn open(s: &mut Session, url: String) -> Result<Value> {
    s.events.push(Event::OpenUrl(url.clone()));
    Ok(json!({"url": url}))
}

/// PilotFX is part of DeskPilot Studio and works fully offline: it has no community, website or
/// online pages to open, so these commands only say so (they stay for scripts that call them).
fn offline(_s: &mut Session) -> Result<Value> {
    Ok(json!({"available": false, "note": "PilotFX works offline as part of DeskPilot Studio; there is no online page."}))
}

fn sibling(s: &mut Session, _p: &Value) -> Result<Value> {
    offline(s)
}

/// The docs folder shipped next to pilotfx.exe (DeskPilot copies it there).
fn local_docs() -> std::path::PathBuf {
    std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("docs"))).unwrap_or_else(|| std::path::PathBuf::from("docs"))
}

/// Help ▸ PilotFX Help / Scripting Help / Expression Reference / Effect Reference.
fn docs(s: &mut Session, p: &Value) -> Result<Value> {
    let page = match str_p(p, "page").unwrap_or("help") {
        "scripting" => "docs/control-protocol.md",
        // The reader-facing expression reference is not written yet: the closest page is the parity notes.
        "expressions" => "docs/scripting-parity.md",
        "effects" => "docs/effects.md",
        "agents" => "docs/agents.md",
        _ => "docs/user/index.md",
    };
    let path = local_docs().join(page.trim_start_matches("docs/"));
    open(s, format!("file:///{}", path.to_string_lossy().replace('\\', "/")))
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!("help.docs", "PilotFX Help...", [], Some("F1"), "{page?: help|scripting|expressions|effects|agents}", always, docs),
        cmd!("help.discord", "Join the DeskPilot Discord...", ["Help"], None, "{}", always, |s, _| offline(s)),
        cmd!("help.website", "DeskPilot Website", ["Help"], None, "{}", always, |s, _| offline(s)),
        cmd!("help.appPage", "PilotFX Home Page", ["Help"], None, "{}", always, |s, _| offline(s)),
        cmd!("help.github", "PilotFX on GitHub", ["Help"], None, "{}", always, |s, _| offline(s)),
        cmd!("help.onlineTutorials", "Online Tutorials...", ["Help"], None, "{}", always, |s, _| offline(s)),
        cmd!("help.inAppTutorials", "In-App Tutorials...", ["Help"], None, "{} → the Home screen's Learn tab", always, |s, p| super::frontend(
            s,
            "help.inAppTutorials",
            p
        )),
        cmd!("help.reportIssue", "Provide Feedback...", ["Help"], None, "{}", always, |s, _| offline(s)),
        cmd!(
            "help.sibling",
            "Other DeskPilot Apps",
            [],
            None,
            "{app: pilotphoto|pilotvector|pilotfilm|pilotlight|pilotpdf|pilotdesign, kind?: page|github}",
            always,
            sibling
        ),
    ]
}
