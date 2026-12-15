//! "Why MDM can't connect" (#2545) in the Calm design (View → Interface → Calm): the same
//! window, cause, steps and buttons (Unblock and Firewall settings on Windows where they help,
//! OK the default); only the drawing is Calm's: the message box's header with a warning in its
//! tile, the cause in the first ink, its steps under it, how Unblock went in a quieter line,
//! and the buttons at the bottom right.

use super::{ID, TITLE};
use crate::dialogs::Outcome;
use crate::dialogs::calm_msg::{self, Ask, Icon, Look};
use crate::winui;

/// The box's width.
const W: f32 = 480.0;

/// What the notice says and offers: its cause, its steps, how Unblock went (and whether it
/// failed), whether Unblock is on its way, and which buttons it has.
pub(super) struct Said<'a> {
    pub headline: &'a str,
    pub steps: &'a str,
    pub status: Option<(&'a str, bool)>,
    pub busy: bool,
    pub unblock: bool,
    pub firewall: bool,
}

/// The notice. As the classic window answers: the window's outcome and the button pressed (0
/// OK, 1 Unblock, 2 Firewall settings); Unblock does nothing while it is on its way.
pub(super) fn notice(ctx: &egui::Context, said: &Said) -> (Outcome<()>, Option<u8>) {
    let out = calm_msg::show(
        ctx,
        ID,
        TITLE,
        None,
        Ask::Question(crate::dialogs::Nth::FIRST),
        Icon::Warn,
        W,
        |b| draw(b, said),
    );
    match out {
        Outcome::Done(k) => (Outcome::Open, Some(k)),
        Outcome::Open => (Outcome::Open, None),
        Outcome::Closed => (Outcome::Closed, None),
    }
}

/// The cause, its steps and Unblock's line, then the buttons (OK, the default, at the right):
/// `Done` with the button pressed (Enter and Escape are OK).
fn draw(b: &mut calm_msg::Body, said: &Said) -> Outcome<u8> {
    let ink = b.p.ink;
    b.text_in(said.headline, ink);
    b.gap(8.0);
    b.text(said.steps);
    if let Some((status, failed)) = said.status {
        b.gap(10.0);
        let ink = if failed { b.p.bad } else { b.p.ink3 };
        b.text_in(status, ink);
    }
    // Left to right, OK at the right.
    let mut shown: Vec<(u8, &str, Look)> = Vec::new();
    if said.unblock {
        shown.push((1, crate::i18n::t("Unblock"), Look::Ghost));
    }
    if said.firewall {
        shown.push((2, crate::i18n::t("Firewall settings"), Look::Ghost));
    }
    shown.push((0, crate::i18n::t("OK"), Look::Primary));
    let labels: Vec<(&str, Look)> = shown.iter().map(|(_, l, k)| (*l, *k)).collect();
    let mut pressed = None;
    for ((what, _, _), hit) in shown.iter().zip(b.buttons(&labels)) {
        if hit && !(said.busy && *what == 1) {
            pressed = Some(*what);
        }
    }
    if winui::enter_pressed(b.ui) || winui::escape_pressed(b.ui) {
        pressed = Some(0);
    }
    pressed.map_or(Outcome::Open, Outcome::Done)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Calm notice laid out in a narrow and a normal window, light and dark, with every
    /// button and a failed Unblock's line, without a panic.
    #[test]
    fn the_calm_notice_lays_out() {
        let n = super::super::shown_for_test();
        let ctx = egui::Context::default();
        crate::theme::language_fonts(&ctx);
        for dark in [false, true] {
            crate::app::calm::test_dark(Some(dark));
            for size in [egui::vec2(320.0, 300.0), egui::vec2(1200.0, 800.0)] {
                for k in 0..3 {
                    let mut out = ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                            time: Some(f64::from(k) * 0.1),
                            ..Default::default()
                        },
                        |ui| {
                            let said = Said {
                                headline: &n.headline,
                                steps: &n.steps,
                                status: Some(("The rule wasn't changed (cancelled).", true)),
                                busy: false,
                                unblock: true,
                                firewall: true,
                            };
                            let out = calm_msg::page(
                                ui,
                                egui::pos2(0.0, 0.0),
                                [W, 300.0],
                                TITLE,
                                egui::Id::unique("netcheck-test"),
                                TITLE,
                                Icon::Warn,
                                &mut |b| draw(b, &said),
                            );
                            assert!(matches!(out, Outcome::Open));
                        },
                    );
                    out.textures_delta.clear();
                }
            }
        }
        crate::app::calm::test_dark(None);
    }
}
