//! Local candidates only. Don't change a translation to get a better score if
//! the same words fit. All candidates use the actual project typography.
use anyhow::Result;
use koharu_renderer::Renderer;
use koharu_scene::{Direction, Fit, Frame, LayerId, Orientation, PathFit, Project, Role, Text};
use serde_json::{Value, json};

pub(super) struct Fitted {
    pub text: Text,
    pub scale: f32,
}

impl Fitted {
    // Only the properties tried below. Content goes through set_text so spans
    // and ruby are preserved exactly as in the trial layout.
    pub fn patch(&self, old: &Text) -> Option<Value> {
        let t = &self.text;
        let mut patch = json!({});
        if t.frame != old.frame {
            patch["frame"] = json!(t.frame);
        }
        if t.direction != old.direction {
            patch["direction"] = json!(t.direction);
        }
        let chars = &t.style.chars;
        if chars.orientation != old.style.chars.orientation {
            patch["style"]["chars"]["orientation"] = json!(chars.orientation);
        }
        if chars.tracking != old.style.chars.tracking {
            patch["style"]["chars"]["tracking"] = json!(chars.tracking);
        }
        (patch != json!({})).then_some(json!({"translation":patch}))
    }
}

pub(super) struct Trial<'a> {
    pub renderer: &'a Renderer,
    pub project: &'a Project,
    pub id: LayerId,
}

impl Trial<'_> {
    pub fn fit(&self, text: &Text, sound: bool) -> Result<Option<Fitted>> {
        let mut best: Option<Fitted> = None;
        let mut test = |t: &Text| -> Result<()> {
            if let Some((scale, issues)) = self.renderer.check_text(self.project, self.id, t)?
                && issues.is_empty()
                && scale >= 0.8
                && best.as_ref().is_none_or(|b| scale > b.scale)
                && self.renderer.ink_fits(self.project, self.id, t, true)?
            {
                best = Some(Fitted {
                    text: t.clone(),
                    scale,
                });
            }
            Ok(())
        };
        test(text)?;
        let mut t = text.clone();
        match &mut t.frame {
            Frame::Box { fit, .. } if *fit != Fit::Grow => *fit = Fit::Shrink,
            Frame::Path { fit, .. } => *fit = PathFit::Shrink,
            _ => return Ok(best),
        }
        if t.frame != text.frame {
            test(&t)?;
        }
        if let Frame::Path { inset, .. } = &mut t.frame
            && *inset > 0.25
        {
            *inset = 0.25;
            test(&t)?;
        }
        if sound
            && t.direction == Direction::Horizontal
            && t.bounds().is_some_and(|r| r.height() > 1.5 * r.width())
            && !t.content.text().contains(char::is_whitespace)
            && t.style.chars.orientation.is_none()
        {
            t.direction = Direction::Vertical;
            t.style.chars.orientation = Some(Orientation::Upright);
            test(&t)?;
            if t.style.chars.tracking.is_none() {
                t.style.chars.tracking = Some(-70.);
                test(&t)?;
            }
        }
        Ok(best)
    }
}

/// Strong repeated sound spellings are sometimes tagged as dialogue by OCR.
/// Ordinary words like "knock" require an actual SFX label.
pub(super) fn effects(source: &str, role: Role, text: &Text) -> &'static [&'static str] {
    if text.language.language.as_str() != "ru" {
        return &[];
    }
    let source = source.trim().to_ascii_uppercase();
    if let Some(rs) = source.strip_prefix('B').and_then(|s| s.strip_suffix("ING"))
        && rs.len() >= 2
        && rs.bytes().all(|c| c == b'R')
    {
        // Vary duration, not the sound, between consecutive balloons.
        return &["ТРРР", "ТРР"];
    }
    if let Some(us) = source.strip_prefix("SL").and_then(|s| s.strip_suffix("RP"))
        && us.len() >= 3
        && us.bytes().all(|c| c == b'U')
    {
        return &["ХЛЮП"];
    }
    if role != Role::Sfx {
        return &[];
    }
    match source.as_str() {
        "KNOCK" => &["ТУК"],
        "CLINK" => &["ЗВЯК"],
        "CHOMP" => &["ХРУМ"],
        "SNIFF" => &["ШМЫГ"],
        "SLURP" | "SHLUURP" => &["ХЛЮП"],
        _ => &[],
    }
}
