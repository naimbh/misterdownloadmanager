//! The start check's windows in the Calm design (View → Interface → Calm): what MDM found
//! missing at its start (Helpers' folder, with Check again, Open folder, Help) and the notices
//! that something was kept in another folder (moved.rs). Each is an [`Offer`] and keeps its
//! text, its buttons (the first the default, which Enter presses) and "Don't show this again";
//! only the drawing is Calm's: the message box's header with an icon in its tile, the text, a
//! Calm check box, and the buttons at the bottom right, the default one in the accent.

use crate::dialogs::calm_msg::{self, Ask, Icon, Look};
use crate::dialogs::{Nth, Offer, Outcome};
use crate::winui;

/// The box's width: room for four buttons.
const W: f32 = 500.0;

/// `offer` as the interface has it: the Calm box, or the classic window (its title bar given
/// back where a Calm one had merged it). As [`Offer::show`]: `Done(k)` for button `k`.
pub(crate) fn show(offer: &mut Offer, ctx: &egui::Context) -> Outcome<usize> {
    if crate::dialogs::calm() && !crate::app::phone::active(ctx) {
        return calm(offer, ctx);
    }
    calm_msg::leave(offer.title, Nth::FIRST);
    offer.show(ctx)
}

/// The header's icon: a problem found at the start, or a folder for what went elsewhere.
fn icon(id: &str) -> Icon {
    if id.starts_with("start-check") {
        Icon::Warn
    } else if id.starts_with("moved") {
        Icon::Folder
    } else {
        Icon::Info
    }
}

fn calm(offer: &mut Offer, ctx: &egui::Context) -> Outcome<usize> {
    let id = offer.id.clone();
    calm_msg::show(
        ctx,
        &id,
        offer.title,
        None,
        Ask::Question(Nth::FIRST),
        icon(&id),
        W,
        |b| draw(b, offer),
    )
}

/// The box's text, "Don't show this again" and buttons: `Done(k)` for button `k` (Enter the
/// first), `Closed` for Escape.
fn draw(b: &mut calm_msg::Body, offer: &mut Offer) -> Outcome<usize> {
    b.text(&offer.text);
    if let Some(ticked) = offer.dont_show.as_mut() {
        b.gap(12.0);
        b.check(ticked, crate::i18n::t("Don't show this again"), 0);
    }
    // Left to right: the last button first, the first (the default) at the right.
    let n = offer.buttons.len();
    let labels: Vec<(&str, Look)> = offer
        .buttons
        .iter()
        .enumerate()
        .rev()
        .map(|(k, label)| {
            (
                crate::i18n::t(label),
                if k == 0 { Look::Primary } else { Look::Ghost },
            )
        })
        .collect();
    let pressed = b.buttons(&labels);
    if let Some(i) = pressed.iter().position(|p| *p) {
        Outcome::Done(n - 1 - i)
    } else if n > 0 && winui::enter_pressed(b.ui) {
        Outcome::Done(0)
    } else if winui::escape_pressed(b.ui) {
        Outcome::Closed
    } else {
        Outcome::Open
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Calm boxes laid out in a narrow and a normal window, light and dark, without a panic:
    /// the start check's (four buttons, "Don't show this again") and a notice's.
    #[test]
    fn the_calm_start_check_lays_out() {
        let lack = crate::selfcheck::Lack {
            cause: "not-writable",
            detail: "sample".into(),
        };
        let e = crate::startcheck::explain("helpers", &lack, Some(std::path::Path::new("/tmp/x")))
            .expect("words for the helpers' folder");
        let ctx = egui::Context::default();
        crate::theme::language_fonts(&ctx);
        for dark in [false, true] {
            crate::app::calm::test_dark(Some(dark));
            for size in [egui::vec2(320.0, 300.0), egui::vec2(1200.0, 800.0)] {
                let mut check = Offer {
                    id: "start-check-helpers".into(),
                    title: e.title,
                    text: format!("{}\n\nMDM checked again: it is still so.", e.text),
                    buttons: vec!["Check again", "Open folder", "Help", "Not now"],
                    dont_show: Some(true),
                };
                let mut notice = Offer {
                    id: "moved-helpers".into(),
                    title: "Helpers' folder",
                    text: "MDM keeps its helpers in another folder.".into(),
                    buttons: vec!["OK", "Open folder"],
                    dont_show: None,
                };
                for k in 0..3 {
                    let mut out = ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                            time: Some(f64::from(k) * 0.1),
                            ..Default::default()
                        },
                        |ui| {
                            for (k, offer) in [&mut check, &mut notice].into_iter().enumerate() {
                                let out = calm_msg::page(
                                    ui,
                                    egui::pos2(0.0, 0.0),
                                    [W, 260.0],
                                    offer.title,
                                    egui::Id::unique(("start-check-test", k)),
                                    offer.title,
                                    icon(&offer.id),
                                    &mut |b| draw(b, offer),
                                );
                                assert!(matches!(out, Outcome::Open));
                            }
                        },
                    );
                    out.textures_delta.clear();
                }
            }
        }
        crate::app::calm::test_dark(None);
    }
}
