//! The keys while typing, as Photoshop's Type tool takes them: text, line
//! breaks, deleting, moving and selecting by grapheme, word, line, and text,
//! the clipboard, and Undo and Redo of what's typed. A chord typing doesn't
//! use goes to the host.

use koharu_scene::Direction;
use ui_events::keyboard::{Code, Key, KeyState, KeyboardEvent, NamedKey};

use super::Typing;
use crate::{Effect, tools::command};

/// What a key does to a typing session.
pub(crate) enum Keyed {
    /// Typing took it, answering these.
    Taken(Vec<Effect>),
    /// Ctrl+Enter, or Enter on the number pad: keep what's typed and stop.
    Commit,
    /// Escape: drop what's typed and stop.
    Cancel,
    /// Not typing's: the host's.
    Pass,
}

impl Typing {
    /// What `event` does to the session. A release is the host's, as typing
    /// acts on presses and their repeats.
    pub fn key(&mut self, event: &KeyboardEvent) -> anyhow::Result<Keyed> {
        if event.state != KeyState::Down {
            return Ok(Keyed::Pass);
        }
        // A key held as typing starts, such as Show Original's, types nothing.
        if event.repeat && !self.pressed {
            return Ok(Keyed::Taken(Vec::new()));
        }
        self.pressed = true;
        let modifiers = event.modifiers;
        let (shift, word) = (modifiers.shift(), command(modifiers));
        // AltGr, which Windows reports as Ctrl and Alt together, types.
        let chord = (word && !modifiers.alt()) || modifiers.meta();
        let vertical = self.base.direction == Direction::Vertical;
        let taken = Keyed::Taken(Vec::new());
        Ok(match &event.key {
            Key::Named(NamedKey::Escape) => Keyed::Cancel,
            Key::Named(NamedKey::Enter) if word || event.code == Code::NumpadEnter => Keyed::Commit,
            Key::Named(NamedKey::Enter) => {
                self.insert("\n")?;
                taken
            }
            Key::Named(NamedKey::Backspace) => {
                self.delete(false, word)?;
                taken
            }
            Key::Named(NamedKey::Delete) => {
                self.delete(true, word)?;
                taken
            }
            // Alt and an arrow are the type bar's, as Photoshop's tracking
            // and leading keys are.
            Key::Named(
                NamedKey::ArrowLeft
                | NamedKey::ArrowRight
                | NamedKey::ArrowUp
                | NamedKey::ArrowDown,
            ) if modifiers.alt() && !chord => Keyed::Pass,
            // Along a column the caret runs down; across, columns run right
            // to left.
            Key::Named(arrow @ (NamedKey::ArrowLeft | NamedKey::ArrowRight)) => {
                let right = *arrow == NamedKey::ArrowRight;
                match vertical {
                    true => self.line(!right, shift),
                    false => self.step(right, word, shift),
                }
                taken
            }
            Key::Named(arrow @ (NamedKey::ArrowUp | NamedKey::ArrowDown)) => {
                let down = *arrow == NamedKey::ArrowDown;
                match vertical {
                    true => self.step(down, word, shift),
                    false => self.line(down, shift),
                }
                taken
            }
            Key::Named(edge @ (NamedKey::Home | NamedKey::End)) => {
                self.edge(*edge == NamedKey::End, word, shift);
                taken
            }
            // With Shift, only Redo is typing's, so the type bar's keys, such
            // as Ctrl+Shift+C to centre, reach the host.
            Key::Character(text) if chord && shift => match letter(text, event.code) {
                Some('z') => {
                    self.undo(true)?;
                    taken
                }
                _ => Keyed::Pass,
            },
            Key::Character(text) if chord => match letter(text, event.code) {
                Some('a') => {
                    self.select_all();
                    taken
                }
                Some('c') => Keyed::Taken(self.copied()),
                Some('x') => {
                    let copied = self.copied();
                    // A caret has nothing to cut; `delete` there would take
                    // the grapheme before it.
                    if !copied.is_empty() {
                        self.delete(false, false)?;
                    }
                    Keyed::Taken(copied)
                }
                Some('v') => Keyed::Taken(vec![Effect::Paste]),
                // Undo and Redo take the text typed back and on, not the
                // project's history, which would change the text under it.
                Some('z') => {
                    self.undo(false)?;
                    taken
                }
                Some('y') => {
                    self.undo(true)?;
                    taken
                }
                _ => Keyed::Pass,
            },
            // Alt alone opens a menu by its letter, except on macOS, where
            // Option types the layout's other characters, such as … and ç.
            Key::Character(_) if modifiers.alt() && !word && !cfg!(target_os = "macos") => {
                Keyed::Pass
            }
            Key::Character(text) => {
                self.insert(text)?;
                taken
            }
            // Tab types a tab, which goes to the next tab stop, as
            // Photoshop's does.
            Key::Named(NamedKey::Tab) if !chord => {
                self.insert("\t")?;
                taken
            }
            // The input method's own presses, which compose through its
            // events, and keys that type nothing.
            Key::Named(
                NamedKey::Process
                | NamedKey::Unidentified
                | NamedKey::Dead
                | NamedKey::Compose
                | NamedKey::Tab,
            ) => taken,
            Key::Named(_) => Keyed::Pass,
        })
    }

    /// The selection for the host's clipboard; nothing when none.
    fn copied(&self) -> Vec<Effect> {
        let text = self.selected_text();
        match text.is_empty() {
            true => Vec::new(),
            false => vec![Effect::Copy(text)],
        }
    }
}

/// The letter of a chord typing takes, `text` typed by the key at `code`:
/// the one it types, or, on a layout whose key types no Latin letter, such as
/// Russian, the one it types on a US layout, as Windows takes a shortcut by
/// its virtual key there. AZERTY's and QWERTZ's Z stays the key that types Z.
fn letter(text: &str, code: Code) -> Option<char> {
    if text.is_ascii() {
        return text
            .chars()
            .next()
            .map(|letter| letter.to_ascii_lowercase());
    }
    Some(match code {
        Code::KeyA => 'a',
        Code::KeyC => 'c',
        Code::KeyV => 'v',
        Code::KeyX => 'x',
        Code::KeyY => 'y',
        Code::KeyZ => 'z',
        _ => return None,
    })
}
