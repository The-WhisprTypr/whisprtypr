//! X11 only. A Wayland compositor does not tell who has the focus.

use super::ActiveApp;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{Atom, AtomEnum, ConnectionExt, Window};
use x11rb::rust_connection::RustConnection;

/// Class names of the window with the focus. Without X11 there is no answer.
pub(crate) fn focused_classes() -> Option<Vec<String>> {
    let (x, screen) = RustConnection::connect(None).ok()?;
    focused_window(&x, screen).map(|(_, classes)| classes)
}

pub fn focused() -> Option<ActiveApp> {
    let (x, screen) = RustConnection::connect(None).ok()?;
    let (window, classes) = focused_window(&x, screen)?;
    Some(ActiveApp { name: classes.join("\n"), title: title(&x, window).unwrap_or_default() })
}

fn title(x: &RustConnection, window: Window) -> Option<String> {
    let atom = |name: &[u8]| Some(x.intern_atom(true, name).ok()?.reply().ok()?.atom);
    let reply = x.get_property(false, window, atom(b"_NET_WM_NAME")?, atom(b"UTF8_STRING")?, 0, 1024).ok()?.reply().ok()?;
    Some(String::from_utf8_lossy(&reply.value).into_owned())
}

fn focused_window(x: &RustConnection, screen: usize) -> Option<(Window, Vec<String>)> {
    let root = x.setup().roots.get(screen)?.root;
    let active = x.intern_atom(true, b"_NET_ACTIVE_WINDOW").ok()?.reply().ok()?.atom;
    let named = window_property(x, root, active).and_then(|w| Some((w, classes(x, w)?)));
    if named.is_some() {
        return named;
    }
    // No window manager that says so: start at the focus and go up to the window with a name.
    let mut window = x.get_input_focus().ok()?.reply().ok()?.focus;
    for _ in 0..16 {
        if window <= 1 || window == root {
            break;
        }
        if let Some(found) = classes(x, window) {
            return Some((window, found));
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
