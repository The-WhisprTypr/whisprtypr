//! Linux only: terminals do not paste with Ctrl+V. To the shell it means "take the next key
//! literally", so nothing appears and the next key is swallowed. They paste the selection with
//! Shift+Insert, and so do the terminals inside code editors, whose text fields take it too.

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{Atom, AtomEnum, ConnectionExt, Window};
use x11rb::rust_connection::RustConnection;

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

fn focused_classes() -> Option<Vec<String>> {
    let (x, screen) = RustConnection::connect(None).ok()?;
    let root = x.setup().roots.get(screen)?.root;
    let active = x.intern_atom(true, b"_NET_ACTIVE_WINDOW").ok()?.reply().ok()?.atom;
    let named = window_property(&x, root, active).and_then(|w| classes(&x, w));
    if named.is_some() {
        return named;
    }
    // No window manager that says so: start at the focus and go up to the window with a name.
    let mut window = x.get_input_focus().ok()?.reply().ok()?.focus;
    for _ in 0..16 {
        if window <= 1 || window == root {
            break;
        }
        if let Some(found) = classes(&x, window) {
            return Some(found);
        }
        window = x.query_tree(window).ok()?.reply().ok()?.parent;
    }
    None
}

fn window_property(x: &RustConnection, window: Window, name: Atom) -> Option<Window> {
    let reply = x.get_property(false, window, name, AtomEnum::WINDOW, 0, 1).ok()?.reply().ok()?;
    let value = reply.value32()?.next();
    value.filter(|w| *w != 0)
}

/// WM_CLASS: the instance and the class, each ended by a zero.
fn classes(x: &RustConnection, window: Window) -> Option<Vec<String>> {
    let reply = x.get_property(false, window, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256).ok()?.reply().ok()?;
    let names: Vec<String> =
        reply.value.split(|b| *b == 0).filter(|n| !n.is_empty()).map(|n| String::from_utf8_lossy(n).into_owned()).collect();
    (!names.is_empty()).then_some(names)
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
