//! Text a reader sees, in Story order. Use the same retained layout and ink
//! bounds as the canvas without decoding a scan or drawing a frame.

use std::collections::HashMap;

use anyhow::Result;
use koharu_scene::{Content as SceneContent, LayerId, PageId, Project, Role, Text};
use kurbo::Rect;
use serde::Serialize;
use specta::Type;

use super::Renderer;
use crate::{frame::Content, text};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum PreflightIssue {
    MissingTranslation,
    UnchangedTranslation,
    Overflow,
    MinimumSize,
    MissingGlyphs,
    FontFallback,
    OutsidePage,
    LayoutFailed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum PreflightSeverity {
    Warning,
    Info,
}

/// One finding, numbered as Story numbers the text, including texts without findings.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Type)]
pub struct Finding {
    pub page: PageId,
    pub layer: LayerId,
    pub number: usize,
    pub issue: PreflightIssue,
    pub severity: PreflightSeverity,
    pub role: Option<Role>,
    /// Fitted size relative to the set size, when layout succeeded.
    pub scale: Option<f32>,
}

/// One per open project. Keep the report, not a chapter of text layouts.
#[derive(Default)]
pub struct PreflightCache {
    previous: Option<Project>,
    fonts: usize,
    pages: HashMap<PageId, Vec<Finding>>,
}

impl PreflightCache {
    pub fn scan(
        &mut self,
        renderer: &Renderer,
        project: Project,
        selected: Option<&[PageId]>,
    ) -> anyhow::Result<Vec<Finding>> {
        for page in selected.into_iter().flatten() {
            project.page(*page)?;
        }
        // A snapshot shares untouched pages. Comparing by value as well
        // covers shared tree nodes copied on write, undo and missed events.
        let fonts = crate::fonts::generation();
        if let Some(old) = &self.previous {
            if self.fonts != fonts || old.id() != project.id() || old.meta() != project.meta() {
                self.pages.clear();
            } else {
                self.pages.retain(|id, findings| {
                    old.page(*id)
                        .ok()
                        .zip(project.page(*id).ok())
                        .is_some_and(|(a, b)| std::ptr::eq(a, b) || a == b)
                        && !findings
                            .iter()
                            .any(|f| f.issue == PreflightIssue::LayoutFailed)
                });
            }
        }
        self.fonts = fonts;
        let renderer = renderer.passing();
        let mut report = Vec::new();
        let project = self.previous.insert(project);
        for page in project
            .pages()
            .filter(|page| selected.is_none_or(|ids| ids.contains(&page.id)))
        {
            let findings = match self.pages.entry(page.id) {
                std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::hash_map::Entry::Vacant(entry) => {
                    entry.insert(renderer.preflight(project, page.id)?)
                }
            };
            report.extend_from_slice(findings);
        }
        Ok(report)
    }
}

impl Renderer {
    pub fn preflight(&self, project: &Project, page: PageId) -> Result<Vec<Finding>> {
        use PreflightIssue::*;
        use PreflightSeverity::{Info, Warning};
        let mut findings = Vec::new();
        for (index, id) in project.story(page)?.into_iter().enumerate() {
            let layer = project.layer(id)?;
            let role = match &layer.content {
                SceneContent::Block(block) => Some(block.role),
                _ => None,
            };
            let mut report = |issue, severity, scale| {
                findings.push(Finding {
                    page,
                    layer: id,
                    number: index + 1,
                    issue,
                    severity,
                    role,
                    scale,
                })
            };
            let text = match &layer.content {
                SceneContent::Block(block) => {
                    let Some(text) = block
                        .translation
                        .as_ref()
                        .filter(|t| !t.content.text().trim().is_empty())
                    else {
                        if layer
                            .attributes
                            .get("koharu")
                            .and_then(|a| a.get("unchanged"))
                            .and_then(|v| v.as_bool())
                            == Some(true)
                        {
                            // An unchanged mark can be intentional. Never downgrade a
                            // missing translation, a number, or text in another script.
                            let source = block.source.content.text();
                            let severity = if !source.trim().is_empty()
                                && !source.chars().any(char::is_alphanumeric)
                            {
                                Info
                            } else {
                                Warning
                            };
                            report(UnchangedTranslation, severity, None);
                        } else {
                            report(MissingTranslation, Warning, None);
                        }
                        continue;
                    };
                    text
                }
                SceneContent::Text(text) => text.as_ref(),
                _ => continue,
            };
            match self.check_text(project, id, text) {
                Ok(Some((scale, issues))) => {
                    for issue in issues {
                        report(issue, Warning, Some(scale));
                    }
                }
                Ok(None) => (),
                Err(error) => {
                    tracing::warn!(%id, %error, "preflight couldn't lay out text");
                    report(LayoutFailed, Warning, None);
                }
            }
        }
        Ok(findings)
    }

    /// Conservative local glyph bounds, including strokes. For a replacement
    /// reserve some breathing room; the existing text only has to stay inside.
    pub fn ink_fits(
        &self,
        project: &Project,
        id: LayerId,
        text: &Text,
        margin: bool,
    ) -> Result<bool> {
        Ok(
            matches!(self.text(project, id, text)?, Some(Content::Text(layout)) if layout.clears_frame(&text.frame, margin)),
        )
    }

    /// Check a proposed text in its layer's place, before committing an edit.
    pub fn check_text(
        &self,
        project: &Project,
        id: LayerId,
        text: &Text,
    ) -> Result<Option<(f32, Vec<PreflightIssue>)>> {
        use PreflightIssue::*;
        let Some(Content::Text(layout)) = self.text(project, id, text)? else {
            return Ok(None);
        };
        let size = project.parent(id)?.0.size;
        let area = Rect::new(0., 0., f64::from(size.width), f64::from(size.height));
        let resolved = &layout.resolved;
        let mut issues = Vec::new();
        if resolved.overflowed {
            issues.push(Overflow);
        } else if layout.minimum_size {
            issues.push(MinimumSize);
        }
        if !resolved.uncovered.is_empty() {
            issues.push(MissingGlyphs);
        }
        if layout
            .runs
            .iter()
            .any(|run| run.font.fallback && !run.glyphs.is_empty())
        {
            issues.push(FontFallback);
        }
        if text::bounds(&layout, text.transform).is_some_and(|ink| ink.intersect(area) != ink) {
            issues.push(OutsidePage);
        }
        Ok(Some((resolved.scale, issues)))
    }
}
