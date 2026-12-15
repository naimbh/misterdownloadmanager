//! A box of addresses, one a line, in the Calm design (View → Interface → Calm): Torrent
//! settings → Banned peers… and Own trackers…, Add torrent → Excluded names…, and a torrent's
//! Add trackers…, Edit tracker… and Add peers… (#39, #1959, #2696, #2738). The same window, box, check and answers as the classic
//! one ([`TrackerBox::show`]); only the drawing is Calm's: a header with its icon in an accent
//! tile, the line above the box, the box in a soft frame, the hint (or why OK can't take the
//! lines, in red) under it, and OK and Cancel at the bottom right.

use egui::{Id, Rect, Ui, pos2, vec2};

use super::TrackerBox;
use crate::app::calm::{Pal, font, pal};
use crate::calm_form::soft_frame;
use crate::calm_sheet::{self as sheet, Btn};
use crate::calm_win;
use crate::dialogs::{Outcome, window};
use crate::winui;

/// The window's width, and its height with a hint of two lines.
const W: f32 = 500.0;
const H: f32 = 352.0;
/// The box's height.
const BOX_H: f32 = 150.0;

const IC_BAN: &str = r#"<circle cx="12" cy="12" r="8.5"/><path d="m6 6 12 12"/>"#;
/// A tracker: a mast sending out its waves.
const IC_TRACKER: &str = r#"<path d="M12 12v9"/><circle cx="12" cy="10" r="2"/><path d="M7.8 14.2a6 6 0 0 1 0-8.4M16.2 5.8a6 6 0 0 1 0 8.4"/><path d="M5 17a10 10 0 0 1 0-14M19 3a10 10 0 0 1 0 14"/>"#;
/// Peers: two people.
const IC_PEERS: &str = r#"<circle cx="9" cy="8" r="3.5"/><path d="M2.5 20a6.5 6.5 0 0 1 13 0"/><path d="M16 4.6a3.5 3.5 0 0 1 0 6.8M18.5 14.2A6.5 6.5 0 0 1 21.5 20"/>"#;
/// File names left out: a file with a minus.
const IC_EXCLUDED: &str = r#"<path d="M14 2.5H6.5a2 2 0 0 0-2 2v15a2 2 0 0 0 2 2h11a2 2 0 0 0 2-2V8z"/><path d="M14 2.5V8h5.5M9 14.5h6"/>"#;

/// The header's icon for the window `window_id`.
fn tile(window_id: &str) -> sheet::Tile<'static> {
    match window_id {
        "banned-peers" => sheet::Tile::Icon("ban", IC_BAN),
        "add-peers" => sheet::Tile::Icon("peers", IC_PEERS),
        "excluded-names" => sheet::Tile::Icon("excluded", IC_EXCLUDED),
        _ => sheet::Tile::Icon("tracker", IC_TRACKER),
    }
}

/// Whether the window `title` (as the system has it) had its title bar merged by the Calm
/// layout (macOS), kept in the context; set with `on`.
fn merged(ctx: &egui::Context, title: &str, on: Option<bool>) -> bool {
    let key = Id::unique(("calm-merged", title.to_owned()));
    match on {
        Some(v) => {
            ctx.data_mut(|d| d.insert_temp(key, v));
            v
        }
        None => ctx.data(|d| d.get_temp::<bool>(key)).unwrap_or(false),
    }
}

impl TrackerBox {
    /// [`TrackerBox::show`] as the interface has it: the Calm window, or the classic one (its
    /// title bar given back where a Calm one had merged it).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn show_as_chosen(
        &mut self,
        ctx: &egui::Context,
        window_id: &str,
        title: &str,
        prompt: &str,
        hint: &str,
        field_id: &str,
        allow_empty: bool,
    ) -> Outcome<Vec<String>> {
        if crate::dialogs::calm() && !crate::app::phone::active(ctx) {
            return self.calm_show(ctx, window_id, title, prompt, hint, field_id, allow_empty);
        }
        let os = crate::i18n::os_text(title).to_string();
        let mut was = merged(ctx, &os, None);
        if was {
            calm_win::leave(&os, &mut was);
            merged(ctx, &os, Some(false));
        }
        self.show(ctx, window_id, title, prompt, hint, field_id, allow_empty)
    }

    /// The Calm window: `title` its title (in the interface language), `prompt` above the box,
    /// `hint` under it; OK takes the lines once each can be (an empty box too with
    /// `allow_empty`).
    #[allow(clippy::too_many_arguments)]
    fn calm_show(
        &mut self,
        ctx: &egui::Context,
        window_id: &str,
        title: &str,
        prompt: &str,
        hint: &str,
        field_id: &str,
        allow_empty: bool,
    ) -> Outcome<Vec<String>> {
        let p = pal();
        let grow = format!("{window_id}-calm");
        let size = [W, H + crate::dialogs::grow_extra(ctx, &grow)];
        window(ctx, window_id, title, size, false, p.bg, |ui, o| {
            self.calm_body(
                ui,
                o,
                &p,
                size,
                &grow,
                title,
                prompt,
                hint,
                field_id,
                allow_empty,
            )
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn calm_body(
        &mut self,
        ui: &mut Ui,
        o: egui::Pos2,
        p: &Pal,
        size: [f32; 2],
        grow: &str,
        title: &str,
        prompt: &str,
        hint: &str,
        field_id: &str,
        allow_empty: bool,
    ) -> Outcome<Vec<String>> {
        let os = crate::i18n::os_text(title).to_string();
        let mut was = merged(ui.ctx(), &os, None);
        let full = calm_win::page(
            ui,
            p,
            &os,
            o,
            size,
            &mut was,
            // `grow` is the window's id and "-calm".
            tile(grow.strip_suffix("-calm").unwrap_or(grow)),
            title,
            // Under the title, as Torrent settings' (whose window opened it).
            &[(crate::i18n::t("Torrents"), p.ink2)],
            grow,
        );
        merged(ui.ctx(), &os, Some(was));
        let (x0, x1) = (full.left() + sheet::PAD, full.right() - sheet::PAD);
        let top = full.top() + sheet::HEAD_H + 6.0;
        // The line above the box, whole on hover where it is cut.
        sheet::line(ui, p, x0, top + 9.0, prompt, 13.0, p.ink, x1 - x0);
        // The box: the addresses, one a line, scrolled past its height.
        let rc = Rect::from_min_size(pos2(x0, top + 24.0), vec2(x1 - x0, BOX_H));
        let id = Id::unique(("calm-lines", field_id));
        let focused = ui.ctx().memory(|m| m.has_focus(id));
        soft_frame(ui.painter(), p, rc, focused);
        let inner = rc.shrink2(vec2(11.0, 8.0));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(inner)
                .id_salt((field_id, "calm")),
        );
        child.set_clip_rect(rc.shrink(1.0));
        child.style_mut().spacing.scroll = egui::style::ScrollStyle::floating();
        let before = self.text.clone();
        let resp = egui::ScrollArea::vertical()
            .id_salt((field_id, "calm-scroll"))
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.add_sized(
                    vec2(inner.width(), inner.height()),
                    egui::TextEdit::multiline(&mut self.text)
                        .id(id)
                        .frame(egui::Frame::NONE)
                        .margin(egui::Margin::ZERO)
                        .font(font(13.0))
                        .text_color(p.ink)
                        .desired_width(inner.width()),
                )
            })
            .inner;
        winui::name(&resp, prompt);
        if !std::mem::replace(&mut self.focused, true) {
            resp.request_focus();
        }
        if self.text != before {
            self.error = None;
        }
        // Under the box: the hint, or why OK can't take the lines (in red, with its mark).
        let (line, ink) = match &self.error {
            Some(e) => (e.clone(), p.bad),
            None => (hint.to_owned(), p.ink3),
        };
        let mut x = x0;
        let note_top = rc.bottom() + 10.0;
        if self.error.is_some() {
            x = calm_win::fail_mark(ui.painter(), p, x0, note_top + 9.0);
        }
        let g = ui.painter().layout(line, font(12.5), ink, x1 - x);
        let note_h = g.size().y;
        ui.painter().galley(pos2(x, note_top), g, ink);
        // Two lines planned: a longer translation makes the window taller.
        crate::dialogs::grow_px(ui.ctx(), grow, note_h - 2.0 * 17.0);
        let btop = sheet::footer(ui, p, full);
        let (b, _) = sheet::buttons_right(
            ui,
            p,
            x1,
            btop,
            &[
                (crate::i18n::t("OK"), Btn::Primary, true),
                (crate::i18n::t("Cancel"), Btn::Ghost, true),
            ],
            grow,
        );
        // Enter is a new line in the box: only OK takes them.
        if b[1].clicked() || winui::escape_pressed(ui) {
            Outcome::Closed
        } else if b[0].clicked() {
            match self.addresses(allow_empty) {
                Ok(list) => Outcome::Done(list),
                Err(e) => {
                    self.error = Some(e);
                    Outcome::Open
                }
            }
        } else {
            Outcome::Open
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Calm box laid out (Banned peers and the others' icons) in a narrow and a normal
    /// window, light and dark, with the hint and with an error under the box, without a panic.
    #[test]
    fn the_calm_banned_peers_lays_out() {
        let ctx = egui::Context::default();
        crate::theme::language_fonts(&ctx);
        for dark in [false, true] {
            crate::app::calm::test_dark(Some(dark));
            for size in [egui::vec2(320.0, 300.0), egui::vec2(1200.0, 800.0)] {
                for (window, error) in [
                    ("banned-peers", None),
                    ("own-trackers", Some("Not an address: 1.2.3".to_owned())),
                    ("add-peers", None),
                    ("excluded-names", Some("Not an address: 1.2.3".to_owned())),
                ] {
                    let mut b = TrackerBox::banned("10.0.0.1\n2001:db8::1\n".repeat(20));
                    b.error = error;
                    for k in 0..3 {
                        let mut out = ctx.run_ui(
                            egui::RawInput {
                                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
                                time: Some(f64::from(k) * 0.1),
                                ..Default::default()
                            },
                            |ui| {
                                let out = b.calm_body(
                                    ui,
                                    egui::Pos2::ZERO,
                                    &pal(),
                                    [W, H],
                                    &format!("{window}-calm"),
                                    "Banned peers",
                                    "Addresses torrents never connect to, one a line:",
                                    "Ban this peer in a torrent's Peers tab adds one.",
                                    "torrent-banned-peers",
                                    true,
                                );
                                assert!(matches!(out, Outcome::Open));
                            },
                        );
                        out.textures_delta.clear();
                    }
                }
            }
        }
        crate::app::calm::test_dark(None);
    }
}
