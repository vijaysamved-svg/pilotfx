//! Community and project links (shown in Help ▸, the About dialog, the start screen and the
//! header's Discord button).

pub const APP_NAME: &str = "PilotFX";
pub const APP_SLUG: &str = "pilotfx";
pub const DISCORD: &str = "https://github.com/storytold";
pub const WEBSITE: &str = "https://github.com/storytold";
pub const APP_PAGE: &str = "https://github.com/storytold/effectcraft";
pub const GITHUB: &str = "https://github.com/storytold/effectcraft";
pub const ISSUES: &str = "https://github.com/storytold/effectcraft/issues";

/// Sibling apps of the DeskPilot family: (name, what it is, GitHub repo, app page).
pub const SIBLINGS: &[(&str, &str)] = &[
    ("PilotPhoto", "pilotphoto"),
    ("PilotVector", "pilotvector"),
    ("PilotFilm", "pilotfilm"),
    ("PilotLight", "pilotlight"),
    ("PilotPDF", "pilotpdf"),
    ("PilotDesign", "pilotdesign"),
];

pub fn github_of(slug: &str) -> String {
    format!("https://github.com/storytold/{slug}")
}
pub fn page_of(slug: &str) -> String {
    format!("https://github.com/storytold")
}
