//! Linux only: terminals do not paste with Ctrl+V. To the shell it means "take the next key
//! literally", so nothing appears and the next key is swallowed. They paste the selection with
//! Shift+Insert, and so do the terminals inside code editors, whose text fields take it too.

use crate::active_app::focused_classes;

/// Window classes, in lower case. One that starts with * stands for every name with that end.
const TERMINALS: &[&str] = &[
    "*term", "*terminal", "*terminal-server", "*terminal-emulator", "alacritty", "kitty", "konsole", "yakuake",
    "terminator", "tilix", "guake", "tilda", "urxvt", "rxvt", "st", "st-256color", "foot", "ghostty", "warp", "hyper",
    "tabby", "ptyxis", "blackbox", "kgx", "contour", "rio", "putty",
    // Code editors with a terminal inside. In their editor Shift+Insert pastes as well.
    "code", "code-oss", "code - insiders", "code-insiders", "vscodium", "codium", "cursor", "windsurf", "antigravity", "positron", "trae", "kiro",
];

pub fn is_terminal(class: &str) -> bool {
    // "org.gnome.Ptyxis" and "com.mitchellh.ghostty" end in the name that counts.
    let class = class.to_lowercase();
    let last = class.rsplit('.').next().unwrap_or(&class);
    TERMINALS.iter().any(|name| match name.strip_prefix('*') {
        Some(end) => class.ends_with(end) || last.ends_with(end),
        None => class == *name || last == *name,
    })
}

/// Whether the window that gets the keys is one of them. Without X11 the answer is no.
pub fn has_focus() -> bool {
    focused_classes().is_some_and(|classes| classes.iter().any(|c| is_terminal(c)))
}

#[cfg(test)]
mod tests {
    use super::is_terminal;

    #[test]
    fn knows_terminals_and_editors_with_one() {
        for class in [
            "XTerm", "xterm", "Gnome-terminal", "gnome-terminal-server", "konsole", "org.kde.konsole", "Alacritty", "kitty",
            "org.wezfurlong.wezterm", "com.mitchellh.ghostty", "org.gnome.Ptyxis", "xfce4-terminal", "Xfce4-terminal", "Code", "Cursor", "VSCodium", "st-256color",
        ] {
            assert!(is_terminal(class), "{class}");
        }
    }

    #[test]
    fn leaves_every_other_window_alone() {
        for class in ["firefox", "Google-chrome", "Slack", "libreoffice-writer", "gedit", "org.gnome.TextEditor", "jetbrains-idea", "Gimp", "steam", "codeblocks", ""] {
            assert!(!is_terminal(class), "{class}");
        }
    }
}
