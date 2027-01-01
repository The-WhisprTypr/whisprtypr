//! Which application the user is writing in, so that the text can suit it.
//!
//! Looked at only when "adapt to the app" is on, and never stored or sent anywhere.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub(crate) use linux::focused_classes;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActiveApp {
    /// Program name, window class or bundle id.
    pub name: String,
    /// Window title, where the system tells.
    pub title: String,
}

/// The application with the focus. On macOS this has to run on the main thread.
pub fn focused() -> Option<ActiveApp> {
    #[cfg(target_os = "linux")]
    return linux::focused();
    #[cfg(target_os = "macos")]
    return macos::focused();
    #[cfg(windows)]
    return windows::focused();
    #[allow(unreachable_code)]
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Chat,
    Ai,
    Code,
    Email,
}

/// Program names in lower case. All of them are compared with the whole name or its last part.
const PROGRAMS: &[(Kind, &[&str])] = &[
    (Kind::Chat, &[
        "slack", "discord", "teams", "ms-teams", "msteams", "microsoft teams", "whatsapp", "whatsapp.root", "telegram", "telegram-desktop",
        "telegramdesktop", "signal", "signal-desktop", "messenger", "messages", "mobilesms", "skype", "element", "viber", "viberpc", "zulip", "mattermost", "wechat", "line",
    ]),
    (Kind::Ai, &["chatgpt", "claude", "claude-desktop", "claudefordesktop", "gemini", "perplexity", "copilot", "lm studio", "lm-studio", "chat"]),
    (Kind::Code, &[
        "code", "code - insiders", "code-insiders", "code-oss", "vscode", "vscodium", "codium", "cursor", "windsurf", "zed", "dev.zed.zed", "trae", "kiro", "antigravity", "positron",
        "devenv", "xcode", "idea", "idea64", "intellij", "webstorm", "webstorm64", "pycharm", "pycharm64", "goland", "goland64", "phpstorm", "phpstorm64", "rider", "rider64", "clion",
        "clion64", "rubymine", "rubymine64", "rustrover", "rustrover64", "studio", "studio64", "sublime_text", "sublime_text_4", "nvim", "neovide", "emacs",
        "windowsterminal", "terminal", "iterm2", "warp", "ghostty", "alacritty", "kitty", "konsole", "gnome-terminal-server", "gnome-terminal", "wezterm", "wezterm-gui", "powershell", "pwsh", "cmd", "xterm", "ptyxis",
    ]),
    (Kind::Email, &["outlook", "olk", "mail", "thunderbird", "spark", "spark desktop", "superhuman", "hxoutlook", "geary", "evolution", "mailspring", "airmail", "betterbird"]),
];

/// Names a website puts in its window title.
const SITES: &[(Kind, &[&str])] = &[
    (Kind::Chat, &["slack", "discord", "whatsapp", "whatsapp web", "messenger", "telegram", "telegram web", "microsoft teams", "google chat", "linkedin messaging"]),
    (Kind::Ai, &["chatgpt", "claude", "gemini", "google gemini", "perplexity", "copilot", "microsoft copilot", "deepseek", "grok", "le chat", "mistral"]),
    (Kind::Email, &["gmail", "outlook", "mail", "proton mail", "yahoo mail", "fastmail", "zoho mail", "icloud mail", "superhuman"]),
    (Kind::Code, &["github codespaces", "replit", "stackblitz", "codesandbox", "visual studio code"]),
];

const BROWSERS: &[&str] = &[
    "chrome", "google-chrome", "google chrome", "chromium", "chromium-browser", "firefox", "firefox_firefox", "navigator", "org.mozilla.firefox", "msedge", "microsoft-edge", "edgemac", "microsoft edge", "safari",
    "brave", "brave-browser", "brave browser", "opera", "vivaldi", "vivaldi-stable", "arc", "zen", "zen-browser", "librewolf", "thebrowser.browser", "browser", "dia", "comet",
    // Windows shows store apps under this name.
    "applicationframehost",
];

/// "com.tinyspeck.slackmacgap", "Slack.exe" and "slack" are all found by their parts.
fn names(name: &str) -> Vec<String> {
    let name = name.to_lowercase();
    name.split('\n')
        .flat_map(|name| {
            let name = name.trim().trim_end_matches(".exe");
            [name.to_string(), name.rsplit('.').next().unwrap_or(name).to_string()]
        })
        .filter(|n| !n.is_empty())
        .collect()
}

fn is_one_of(names: &[String], list: &[&str]) -> bool {
    names.iter().any(|n| list.contains(&n.as_str()))
}

impl ActiveApp {
    pub fn is_browser(&self) -> bool {
        is_one_of(&names(&self.name), BROWSERS)
    }

    pub fn kind(&self) -> Option<Kind> {
        let names = names(&self.name);
        if !is_one_of(&names, BROWSERS) {
            return PROGRAMS.iter().find(|(_, list)| is_one_of(&names, list)).map(|(kind, _)| *kind);
        }
        // "Inbox (3) - me@gmail.com - Gmail - Google Chrome". The browser's own name is last, and
        // a site's name is at one end of the rest, so look from the outside in.
        let mut title = self.title.to_lowercase();
        for divider in [" | ", " — ", " – ", " · ", " • "] {
            title = title.replace(divider, " - ");
        }
        let parts: Vec<String> = title
            .split(" - ")
            .map(|p| p.trim().trim_start_matches(|c: char| c == '(' || c.is_ascii_digit() || c == ')' || c == ' ').to_string())
            .collect();
        parts
            .iter()
            .rev()
            .find_map(|part| SITES.iter().find(|(_, list)| list.contains(&part.as_str())).map(|(kind, _)| *kind))
    }

    /// Whether the user's own word for an application fits this one.
    pub fn is_called(&self, wanted: &str) -> bool {
        let wanted = wanted.trim().to_lowercase();
        !wanted.is_empty()
            && (self.name.to_lowercase().contains(&wanted) || (self.is_browser() && self.title.to_lowercase().contains(&wanted)))
    }
}

/// How each kind of application is written for. Stored as JSON in the settings.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct AppStyles {
    pub enabled: bool,
    pub chat: String,
    pub ai: String,
    pub code: String,
    pub email: String,
    /// The user's own choices, looked at first.
    pub own: Vec<OwnStyle>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct OwnStyle {
    pub app: String,
    pub style: String,
}

impl Default for AppStyles {
    fn default() -> Self {
        Self {
            enabled: true,
            chat: "chat".to_string(),
            ai: "prompt".to_string(),
            code: "technical".to_string(),
            email: "clean".to_string(),
            own: Vec::new(),
        }
    }
}

impl AppStyles {
    /// The style for `app`. `None` means the one chosen for everything else.
    pub fn style_for(&self, app: &ActiveApp) -> Option<&str> {
        if !self.enabled {
            return None;
        }
        if let Some(own) = self.own.iter().find(|own| app.is_called(&own.app)) {
            return Some(&own.style);
        }
        Some(match app.kind()? {
            Kind::Chat => &self.chat,
            Kind::Ai => &self.ai,
            Kind::Code => &self.code,
            Kind::Email => &self.email,
        })
        .filter(|style| !style.is_empty() && *style != "default")
        .map(|s| s.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str, title: &str) -> ActiveApp {
        ActiveApp { name: name.into(), title: title.into() }
    }

    #[test]
    fn programs_are_known_on_every_system() {
        for (kind, names) in [
            (Kind::Chat, ["Slack.exe", "Slack\ncom.tinyspeck.slackmacgap", "discord"]),
            (Kind::Ai, ["ChatGPT\ncom.openai.chat", "claude.exe", "Claude\ncom.anthropic.claudefordesktop"]),
            (Kind::Code, ["Code.exe", "Visual Studio Code\ncom.microsoft.VSCode", "org.gnome.Ptyxis"]),
            (Kind::Email, ["OUTLOOK.EXE", "Mail\ncom.apple.mail", "thunderbird"]),
        ] {
            for name in names {
                assert_eq!(app(name, "").kind(), Some(kind), "{name}");
            }
        }
        for name in ["winword.exe", "Notes\ncom.apple.Notes", "libreoffice-writer", ""] {
            assert_eq!(app(name, "Slack").kind(), None, "{name}");
        }
    }

    #[test]
    fn websites_are_known_by_their_title() {
        for (title, kind) in [
            ("Inbox (3) - me@gmail.com - Gmail - Google Chrome", Some(Kind::Email)),
            ("general (Channel) - Acme - Slack — Mozilla Firefox", Some(Kind::Chat)),
            ("ChatGPT - Google Chrome", Some(Kind::Ai)),
            ("Trip plan - Claude", Some(Kind::Ai)),
            ("(2) WhatsApp - Microsoft Edge", Some(Kind::Chat)),
            ("How Slack became popular - News - Google Chrome", None),
            ("", None),
        ] {
            assert_eq!(app("chrome.exe", title).kind(), kind, "{title}");
        }
    }

    #[test]
    fn own_choices_come_first() {
        let mut styles = AppStyles::default();
        styles.own.push(OwnStyle { app: "notion".into(), style: "notes".into() });
        styles.own.push(OwnStyle { app: "slack".into(), style: "business".into() });
        assert_eq!(styles.style_for(&app("Notion.exe", "")), Some("notes"));
        assert_eq!(styles.style_for(&app("slack", "")), Some("business"));
        assert_eq!(styles.style_for(&app("discord", "")), Some("chat"));
        assert_eq!(styles.style_for(&app("winword.exe", "")), None);
        styles.chat = "default".into();
        assert_eq!(styles.style_for(&app("discord", "")), None);
        styles.enabled = false;
        assert_eq!(styles.style_for(&app("slack", "")), None);
        // An older version knew nothing of this, and a damaged value must not stop the app.
        assert_eq!(serde_json::from_str::<AppStyles>("{}").unwrap(), AppStyles::default());
    }
}
