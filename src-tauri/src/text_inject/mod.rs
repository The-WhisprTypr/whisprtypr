pub mod keyboard;
#[cfg(target_os = "linux")]
mod terminal;

use enigo::{Enigo, Keyboard, Settings};

/// What was on the clipboard before a paste.
#[derive(Clone)]
enum Clip {
    Text(String),
    Image(arboard::ImageData<'static>),
}

/// The clipboard change that still has to be undone after a paste.
struct PendingRestore {
    pasted: String,
    previous: Clip,
}

pub struct TextInjector {
    /// Created on first use: on macOS this fails until the user grants Accessibility access,
    /// which must not stop the app from starting.
    enigo: Option<Enigo>,
    clipboard: Option<arboard::Clipboard>,
    pending: Option<PendingRestore>,
    /// Number of pastes so far.
    pastes: u64,
}

#[cfg(target_os = "macos")]
unsafe impl Send for TextInjector {}
#[cfg(target_os = "macos")]
unsafe impl Sync for TextInjector {}

impl TextInjector {
    pub fn new() -> Self {
        let mut injector = Self {
            enigo: None,
            clipboard: None,
            pending: None,
            pastes: 0,
        };
        // On macOS this is what makes the system ask for Accessibility access.
        if let Err(e) = injector.enigo() {
            log::warn!("{}", e);
        }
        injector
    }

    fn enigo(&mut self) -> Result<&mut Enigo, String> {
        if self.enigo.is_none() {
            let enigo = Enigo::new(&Settings::default()).map_err(|e| {
                if cfg!(target_os = "macos") {
                    format!(
                        "Whisprtypr needs permission to type. Turn it on in System Settings > \
                         Privacy & Security > Accessibility. ({})",
                        e
                    )
                } else {
                    format!("Could not control the keyboard: {}", e)
                }
            })?;
            self.enigo = Some(enigo);
        }
        Ok(self.enigo.as_mut().expect("just created"))
    }

    fn clipboard(&mut self) -> Option<&mut arboard::Clipboard> {
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        self.clipboard.as_mut()
    }

    /// Put text on the clipboard and leave it there.
    pub fn copy_text(&mut self, text: &str) -> Result<(), String> {
        self.pending = None;
        self.clipboard()
            .ok_or_else(|| "The clipboard is not available".to_string())?
            .set_text(text)
            .map_err(|e| format!("Could not copy the text: {}", e))
    }

    /// Paste text at the cursor. Returns a number to call `restore_clipboard` with once the
    /// target application has had time to read the clipboard.
    pub fn inject_text(&mut self, text: &str) -> Result<Option<u64>, String> {
        if text.is_empty() {
            return Ok(None);
        }
        // Check this before touching the clipboard, so a missing permission changes nothing.
        self.enigo()?;

        let pending = self.pending.take();
        if let Some(clipboard) = self.clipboard() {
            let current = clipboard.get_text().ok();
            let previous = match pending {
                // Still our own text from a moment ago: keep what the user really had.
                Some(p) if current.as_deref() == Some(p.pasted.as_str()) => Some(p.previous),
                _ => current
                    .map(Clip::Text)
                    .or_else(|| clipboard.get_image().ok().map(|i| Clip::Image(i.to_owned_img()))),
            };

            if set_passing_text(clipboard, text).is_ok() {
                self.pending = previous.map(|previous| PendingRestore {
                    pasted: text.to_string(),
                    previous,
                });
                self.pastes += 1;
                self.paste(text)?;
                return Ok(self.pending.is_some().then_some(self.pastes));
            }
        }

        self.enigo()?
            .text(text)
            .map_err(|e| format!("Failed to inject text: {}", e))?;

        Ok(None)
    }

    #[cfg(target_os = "linux")]
    fn paste(&mut self, text: &str) -> Result<(), String> {
        use arboard::{LinuxClipboardKind, SetExtLinux as _};
        // Most terminals take what is selected, some the clipboard. Both hold the text now.
        if terminal::has_focus()
            && self.clipboard().is_some_and(|c| {
                c.set().clipboard(LinuxClipboardKind::Primary).exclude_from_history().text(text).is_ok()
            })
        {
            return keyboard::paste_selection(self.enigo()?);
        }
        keyboard::paste(self.enigo()?)
    }

    #[cfg(not(target_os = "linux"))]
    fn paste(&mut self, _text: &str) -> Result<(), String> {
        keyboard::paste(self.enigo()?)
    }

    /// Give the user their clipboard back, unless something else was copied in the meantime or a
    /// later paste still needs it.
    pub fn restore_clipboard(&mut self, paste: u64) {
        if paste != self.pastes {
            return;
        }
        let Some(pending) = self.pending.take() else {
            return;
        };
        let Some(clipboard) = self.clipboard() else {
            return;
        };
        if clipboard.get_text().ok().as_deref() != Some(pending.pasted.as_str()) {
            return;
        }
        let result = match pending.previous {
            Clip::Text(text) => clipboard.set_text(text),
            Clip::Image(image) => clipboard.set_image(image),
        };
        if let Err(e) = result {
            log::warn!("Could not restore the clipboard: {}", e);
        }
    }

    pub fn execute_shortcut(&mut self, shortcut: &str) -> Result<(), String> {
        keyboard::shortcut(self.enigo()?, shortcut)
    }
}

/// Put text on the clipboard for a paste, without leaving it in the clipboard history.
fn set_passing_text(clipboard: &mut arboard::Clipboard, text: &str) -> Result<(), arboard::Error> {
    #[cfg(target_os = "linux")]
    use arboard::SetExtLinux as _;
    #[cfg(target_os = "macos")]
    use arboard::SetExtApple as _;
    #[cfg(windows)]
    use arboard::SetExtWindows as _;

    let set = clipboard.set();
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let set = set.exclude_from_history();
    #[cfg(windows)]
    let set = set.exclude_from_history().exclude_from_cloud();
    set.text(text)
}
