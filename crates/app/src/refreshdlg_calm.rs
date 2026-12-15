//! Refresh download address in the Calm design (View → Interface → Calm): the file's tile, name
//! and size in the header, what to do in a paragraph, what is going on in a soft box under it
//! (waiting, checking the caught link with a turning ring, or why it was refused, in red), and
//! Open page, Properties..., Paste link and Cancel at the bottom. The same waiting, checks and
//! answers as the classic window (`RefreshDialog`).

use egui::{CornerRadius, Rect, Ui, pos2, vec2};

use super::{Action, RefreshDialog};
use crate::app::calm::{Pal, ic, paint_icon, pal};
use crate::calm_sheet::{self as sheet, Btn};
use crate::calm_win;
use crate::dialogs::Outcome;

/// The window's width, and its height before the paragraphs grow it.
const W: f32 = 480.0;
const BASE_H: f32 = 250.0;

/// What the status box says, and how.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Waiting,
    Checking,
    Refused,
}

impl RefreshDialog {
    /// The window's title, as the classic window has it (English; translated where it is shown).
    const TITLE: &'static str = "Refresh download address";

    pub(super) fn calm_show(&mut self, ctx: &egui::Context) -> Action {
        let id = Self::viewport_id(self.id);
        let key = format!("{id}-calm");
        let size = [W, BASE_H + crate::dialogs::grow_extra(ctx, &key)];
        let p = pal();
        let mut open_props = false;
        let outcome = crate::dialogs::window(ctx, &id, Self::TITLE, size, false, p.bg, |ui, o| {
            self.paste_keys(ui);
            let (out, props, need) = self.calm_body(ui, o, size, &p);
            crate::dialogs::grow_px(ui.ctx(), &key, need - BASE_H);
            open_props = props;
            out
        });
        match outcome {
            Outcome::Open => Action::Open,
            Outcome::Closed | Outcome::Done(()) => {
                self.mark_gone();
                if open_props {
                    Action::Properties
                } else {
                    Action::Cancelled
                }
            }
        }
    }

    /// The classic window again after the Calm one: its title bar back, once.
    pub(super) fn leave_calm(&mut self) {
        calm_win::leave(crate::i18n::t(Self::TITLE), &mut self.merged);
    }

    /// What is going on now: its words and its state.
    fn calm_state(&self) -> (String, State) {
        if let Some(c) = &self.checking {
            let host = crate::i18n::ltr(c.url.host_str().unwrap_or("?"));
            (
                crate::i18n::fmt(
                    crate::i18n::t("Checking the new address ({host})..."),
                    &[("host", &host)],
                ),
                State::Checking,
            )
        } else if let Some(err) = &self.error {
            (err.clone(), State::Refused)
        } else {
            (
                crate::i18n::t("Waiting for a new address from the browser or clipboard...")
                    .to_owned(),
                State::Waiting,
            )
        }
    }

    /// The page in `size` at `o`: whether it closes, whether Properties... closed it, and the
    /// height it needs.
    fn calm_body(
        &mut self,
        ui: &mut Ui,
        o: egui::Pos2,
        size: [f32; 2],
        p: &Pal,
    ) -> (Outcome<()>, bool, f32) {
        let title = crate::i18n::t(Self::TITLE);
        let name = crate::i18n::isolate(&self.file_name);
        let shown_size = self.size.map(crate::dialogs::dialog_size);
        let mut meta = vec![(title, p.ink2)];
        if let Some(s) = &shown_size {
            meta.push(("  ·  ", p.ink3));
            meta.push((s.as_str(), p.ink3));
        }
        let full = calm_win::page(
            ui,
            p,
            title,
            o,
            size,
            &mut self.merged,
            sheet::Tile::File(&self.file_name),
            &name,
            &meta,
            "refresh-address",
        );
        let (x0, x1) = (full.left() + sheet::PAD, full.right() - sheet::PAD);
        let mut y = full.top() + sheet::HEAD_H + 8.0;
        y += calm_win::paragraph(
            ui,
            x0,
            y,
            x1,
            crate::i18n::t(
                "Open the page you downloaded it from and click the download again, or copy the new link.",
            ),
            13.0,
            p.ink2,
        );
        y += 14.0;

        // What is going on, in a soft box: a turning ring while a link is checked, a red mark
        // when one was refused, a link's sign while waiting.
        let (said, state) = self.calm_state();
        let text_x = x0 + 12.0 + 26.0;
        let measure = {
            let mut job = egui::text::LayoutJob::default();
            let mut f = egui::TextFormat::simple(crate::app::calm::font(13.0), p.ink);
            f.line_height = Some(19.0);
            job.append(&said, 0.0, f);
            job.wrap.max_width = (x1 - 12.0 - text_x).max(4.0);
            ui.painter().layout_job(job).size().y
        };
        let box_h = (measure + 22.0).max(42.0);
        let rc = Rect::from_min_max(pos2(x0, y), pos2(x1, y + box_h));
        let painter = ui.painter().clone();
        let fill = match state {
            State::Refused => crate::app::calm::alpha(p.bad, if p.dark { 0.12 } else { 0.07 }),
            State::Checking => p.soft,
            State::Waiting => p.line,
        };
        painter.rect_filled(rc, CornerRadius::same(10), fill);
        let mark_cy = rc.top() + 21.0;
        match state {
            State::Checking => sheet::spinner(ui, p, pos2(x0 + 12.0 + 8.0, mark_cy), 7.0),
            State::Refused => {
                calm_win::fail_mark(&painter, p, x0 + 12.0 + 1.0, mark_cy);
            }
            State::Waiting => paint_icon(
                ui,
                &painter,
                "refresh-link",
                ic::LINK,
                p.ink3,
                Rect::from_center_size(pos2(x0 + 12.0 + 8.0, mark_cy), vec2(16.0, 16.0)),
                1.8,
            ),
        }
        let ink = match state {
            State::Refused => p.bad,
            State::Checking => p.ink,
            State::Waiting => p.ink2,
        };
        calm_win::paragraph(ui, text_x, rc.top() + 11.5, x1 - 12.0, &said, 13.0, ink);
        y = rc.bottom();
        let need = (y - full.top() + 18.0 + sheet::FOOT_H).ceil();

        // Open page (when it is known) and Properties... at the left; Paste link and Cancel at
        // the right.
        let top = sheet::footer(ui, p, full);
        let (b, left_end) = sheet::buttons_right(
            ui,
            p,
            x1,
            top,
            &[
                (crate::i18n::t("Paste link"), Btn::Primary, true),
                (crate::i18n::t("Cancel"), Btn::Ghost, true),
            ],
            "refresh-address-calm",
        );
        if b[0].clicked() && self.clip_ask.is_none() {
            self.clip_ask = Some(crate::clipboard::Prefill::ask());
        }
        let mut x = x0;
        let mut open_props = false;
        let page_l = crate::i18n::t("Open page");
        let props_l = crate::i18n::t("Properties...");
        let mut left: Vec<(&str, bool)> = Vec::new();
        if self.page.is_some() {
            left.push((page_l, true));
        }
        left.push((props_l, false));
        for (label, page) in left {
            let w = sheet::button_w(ui, label).min((left_end - x).max(40.0));
            let rc = Rect::from_min_size(pos2(x, top), vec2(w, sheet::BTN_H));
            if sheet::button(
                ui,
                p,
                rc,
                label,
                Btn::Normal,
                true,
                egui::Id::unique(("refresh-address-calm-left", page)),
            )
            .clicked()
            {
                if page {
                    self.pending_open_page = self.page.clone();
                } else {
                    open_props = true;
                }
            }
            x = rc.right() + 8.0;
        }
        let cancel = b[1].clicked();
        let out = if open_props || cancel || crate::winui::escape_pressed(ui) {
            Outcome::Closed
        } else {
            Outcome::Open
        };
        (out, open_props, need)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Category, Item};
    use std::path::PathBuf;
    use url::Url;

    fn dialog(page: bool) -> RefreshDialog {
        let mut item = Item::new(
            7,
            Url::parse("https://dl.example.com/old/a-rather-long-name-for-a-pack.zip").unwrap(),
            PathBuf::from("a-rather-long-name-for-a-pack.zip"),
            Category::Compressed,
        );
        item.size = Some(10 * 1024 * 1024);
        RefreshDialog::new(&item, page.then(|| "https://example.com/dl".into()))
    }

    /// The page lays out without panicking, narrow and at its own width, light and dark,
    /// waiting and with a refusal; it stays open until asked.
    #[test]
    fn the_calm_page_lays_out_narrow_and_wide_light_and_dark() {
        for dark in [false, true] {
            let p = crate::app::calm::pal_for(dark);
            for width in [300.0, W] {
                for (page, error) in [(true, false), (false, true)] {
                    let mut dlg = dialog(page);
                    if error {
                        dlg.note_error("Different file: size is 9 MB, expected 10 MB.".into());
                    }
                    let ctx = egui::Context::default();
                    let mut need = 0.0;
                    for frame in 0..2 {
                        let input = egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(
                                egui::Pos2::ZERO,
                                vec2(width, BASE_H),
                            )),
                            time: Some(frame as f64 * 0.1),
                            ..Default::default()
                        };
                        let mut out = ctx.run_ui(input, |ui| {
                            let (o, _, h) =
                                dlg.calm_body(ui, egui::Pos2::ZERO, [width, BASE_H], &p);
                            assert!(matches!(o, Outcome::Open));
                            need = h;
                        });
                        out.textures_delta.clear();
                    }
                    assert!(need > sheet::HEAD_H + sheet::FOOT_H, "{need}");
                }
            }
        }
    }

    /// Escape closes it as Cancel does.
    #[test]
    fn escape_closes_the_calm_page() {
        let p = crate::app::calm::pal_for(false);
        let mut dlg = dialog(true);
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(W, BASE_H))),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let mut closed = false;
        let mut out = ctx.run_ui(input, |ui| {
            let (o, props, _) = dlg.calm_body(ui, egui::Pos2::ZERO, [W, BASE_H], &p);
            closed = matches!(o, Outcome::Closed) && !props;
        });
        out.textures_delta.clear();
        assert!(closed);
    }
}
