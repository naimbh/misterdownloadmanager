//! A notice with buttons of its own ([`Offer`]: "Saved to another folder", "Helpers' folder",
//! "Portable copy") in the Calm design (View → Interface → Calm): a folder's tile (a warning's
//! for what the start check found) and the title,
//! the text, "Don't show this again" when it is offered, and its buttons at the bottom right, the
//! first one (which Enter presses) in the accent and rightmost. The same answers as the classic
//! window: `Done(k)` for button `k`, `Closed` for Escape or its ×.

use egui::Id;

use super::calm_msg::{self, Ask, Icon, Look, W};
use super::{Nth, Offer, Outcome};
use crate::calm_form::medium_w;

/// The header's icon: a warning for what the start check found, a folder for the rest (a file
/// saved elsewhere, the helpers' folder, a portable copy).
fn icon(id: &str) -> Icon {
    if id.starts_with("start-check") {
        Icon::Warn
    } else {
        Icon::Folder
    }
}

impl Offer {
    pub(super) fn calm(&mut self, ctx: &egui::Context) -> Outcome<usize> {
        // As wide as its buttons need (a long "Use this folder from now on" beside three
        // others), from the frame before.
        let wide = Id::unique(("calm-offer-w", self.id.as_str()));
        let width = ctx.data(|d| d.get_temp::<f32>(wide)).unwrap_or(W);
        let (text, buttons) = (self.text.as_str(), &self.buttons);
        let dont_show = &mut self.dont_show;
        calm_msg::show(
            ctx,
            &self.id,
            self.title,
            None,
            Ask::Question(Nth::FIRST),
            icon(&self.id),
            width,
            |b| {
                b.text(text);
                if let Some(ticked) = dont_show.as_mut() {
                    b.gap(12.0);
                    b.check(ticked, crate::i18n::t("Don't show this again"), 0);
                }
                // The first button rightmost: the others before it, in their order.
                let mut order: Vec<usize> = (1..buttons.len()).collect();
                if !buttons.is_empty() {
                    order.push(0);
                }
                let items: Vec<(&str, Look)> = order
                    .iter()
                    .map(|&k| {
                        (
                            crate::i18n::t(buttons[k]),
                            if k == 0 { Look::Primary } else { Look::Ghost },
                        )
                    })
                    .collect();
                let need = {
                    let painter = b.ui.painter();
                    let row: f32 = items
                        .iter()
                        .map(|(l, _)| (medium_w(painter, l, 13.0) + 32.0).max(84.0).ceil() + 8.0)
                        .sum();
                    (row + 40.0).max(W).ceil()
                };
                if need != width {
                    b.ui.ctx().data_mut(|d| d.insert_temp(wide, need));
                    b.ui.ctx().request_repaint();
                }
                let pressed = b.buttons(&items);
                let hit = pressed.iter().position(|p| *p).map(|i| order[i]);
                if let Some(k) = hit {
                    Outcome::Done(k)
                } else if !buttons.is_empty() && crate::winui::enter_pressed(b.ui) {
                    Outcome::Done(0)
                } else if crate::winui::escape_pressed(b.ui) {
                    Outcome::Closed
                } else {
                    Outcome::Open
                }
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer(dont_show: Option<bool>) -> Offer {
        Offer {
            id: "calm-offer-test".into(),
            title: "Saved to another folder",
            text: "MDM can't save into /Volumes/Gone/Downloads, so pack.zip is downloading to \
                   /Users/someone/Downloads instead."
                .into(),
            buttons: vec![
                "OK",
                "Use this folder from now on",
                "Change...",
                "Open folder",
            ],
            dont_show,
        }
    }

    /// Draws `offer` in its own window as a desktop's would, `width` wide, a frame or two.
    fn frames(offer: &mut Offer, width: f32, events: Vec<egui::Event>) -> Outcome<usize> {
        egui::Context::set_immediate_viewport_renderer(move |ctx, viewport| {
            let input = egui::RawInput {
                viewport_id: viewport.ids.this,
                viewports: std::iter::once((viewport.ids.this, egui::ViewportInfo::default()))
                    .collect(),
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 240.0),
                )),
                events: events.clone(),
                ..Default::default()
            };
            let mut ui_cb = viewport.viewport_ui_cb;
            let mut out = ctx.run_ui(input, |ui| ui_cb(ui));
            out.textures_delta.clear();
        });
        let ctx = egui::Context::default();
        ctx.set_embed_viewports(false);
        let mut got = Outcome::Open;
        for _ in 0..2 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                got = offer.calm(ui.ctx());
            });
            out.textures_delta.clear();
            if !matches!(got, Outcome::Open) {
                break;
            }
        }
        got
    }

    /// It lays out narrow and at its own width, light and dark, with and without "Don't show
    /// this again", and stays open until asked.
    #[test]
    fn the_calm_notice_lays_out_narrow_and_wide_light_and_dark() {
        for dark in [false, true] {
            crate::app::calm::test_dark(Some(dark));
            for width in [300.0, 600.0] {
                for dont in [None, Some(false)] {
                    let mut o = offer(dont);
                    assert!(matches!(frames(&mut o, width, Vec::new()), Outcome::Open));
                }
            }
        }
        crate::app::calm::test_dark(None);
    }

    /// Enter presses the first button; Escape closes it.
    #[test]
    fn enter_answers_the_first_button_and_escape_closes() {
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let mut o = offer(None);
        assert!(matches!(
            frames(&mut o, 600.0, vec![key(egui::Key::Enter)]),
            Outcome::Done(0)
        ));
        let mut o = offer(None);
        assert!(matches!(
            frames(&mut o, 600.0, vec![key(egui::Key::Escape)]),
            Outcome::Closed
        ));
    }
}
