//! The crash report window in the Calm design (View → Interface → Calm, as the app had it when it
//! crashed). The same report, note, automatic and manual sending, attachment, restart and
//! buttons as the classic window; what is sent, and where, doesn't change ([`ReportWindow::act`]
//! does it for both). Only the drawing is Calm's: a header with a warning in an accent tile, the
//! report's file under the title, the note in a soft box, the report in a soft card with Copy
//! report and Open folder beside its label, what goes on behind it in a quiet line, and the
//! sending buttons at the bottom right (the main one in the accent), Restart at the left.

use egui::{Id, Pos2, Rect, Ui, pos2, vec2};

use super::{
    Frame, Mode, Pressed, ReportWindow, auto_line, behind, follow, manual_label, restart_label,
    see_label,
};
use crate::app::calm::{Pal, font, pal, text_width};
use crate::calm_form::soft_frame;
use crate::calm_sheet::{self as sheet, Btn};
use crate::calm_win;

/// The window's client size.
pub(super) const CLIENT: [f32; 2] = [680.0, 640.0];
/// The note's box.
const NOTE_H: f32 = 64.0;

const IC_WARN: &str = r#"<path d="M10.3 4.2 2.6 17.5A2 2 0 0 0 4.3 20.5h15.4a2 2 0 0 0 1.7-3L13.7 4.2a2 2 0 0 0-3.4 0z"/><path d="M12 9.5v4.5"/><circle cx="12" cy="17.2" r=".6" fill="currentColor"/>"#;

/// A paragraph at (`x`, `y`) wrapped to `w`: its height.
fn paragraph(ui: &Ui, x: f32, y: f32, w: f32, text: &str, size: f32, ink: egui::Color32) -> f32 {
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font(size), ink, w.max(4.0));
    for s in &mut job.sections {
        s.format.line_height = Some((size * 1.45).round());
    }
    let g = ui.painter().layout_job(job);
    let h = g.size().y;
    ui.painter().galley(pos2(x, y), g, ink);
    h
}

/// A box of text that scrolls in `rc`: `text` read-only (it can be selected and copied), in a
/// fixed-width font; or editable (`edit`), in the interface's font.
fn text_box(ui: &mut Ui, p: &Pal, rc: Rect, text: TextIn, id: Id) -> egui::Response {
    let inner = rc.shrink2(vec2(12.0, 9.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).id_salt(id));
    child.set_clip_rect(rc.shrink(1.0));
    child.style_mut().spacing.scroll = egui::style::ScrollStyle::floating();
    egui::ScrollArea::vertical()
        .id_salt(id.with("scroll"))
        .auto_shrink([false, false])
        .show(&mut child, |ui| match text {
            TextIn::Read(s) => {
                let mut s = s;
                ui.add_sized(
                    vec2(inner.width(), inner.height()),
                    egui::TextEdit::multiline(&mut s)
                        .id(id)
                        .frame(egui::Frame::NONE)
                        .margin(egui::Margin::ZERO)
                        .font(egui::FontId::monospace(11.5))
                        .text_color(p.ink2)
                        .desired_width(inner.width()),
                )
            }
            TextIn::Edit(s, open) => ui.add_sized(
                vec2(inner.width(), inner.height()),
                egui::TextEdit::multiline(s)
                    .id(id)
                    .frame(egui::Frame::NONE)
                    .margin(egui::Margin::ZERO)
                    .font(font(13.0))
                    .text_color(if open { p.ink } else { p.ink3 })
                    .interactive(open)
                    .desired_width(inner.width()),
            ),
        })
        .inner
}

/// What a [`text_box`] shows.
enum TextIn<'a> {
    Read(&'a str),
    /// The text, and whether it can be changed.
    Edit(&'a mut String, bool),
}

impl ReportWindow {
    pub(super) fn calm_body(&mut self, ui: &mut Ui, o: Pos2) {
        let p = pal();
        let Frame {
            alive,
            made,
            fetching,
            no_symbols,
            unpublished,
            searching,
            found,
            sending,
            sent,
            mode,
            auto_payload,
            delivered,
        } = self.frame();

        // The header: the heading, and the report's file (or that it is being read) under it.
        let os = crate::i18n::os_text(crate::i18n::t("Mister Download Manager crash report"))
            .to_string();
        let file = made
            .as_ref()
            .and_then(|m| m.path.file_name())
            .map(|f| crate::i18n::ltr(&f.to_string_lossy()));
        // i18n: crash report window: shown while the crash dump is being read
        let reading = crate::i18n::t("Reading the crash data…");
        let meta = match &file {
            Some(f) => [(f.as_str(), p.ink2)],
            None => [(reading, p.ink3)],
        };
        let heading = self.heading(alive);
        let full = calm_win::page(
            ui,
            &p,
            &os,
            o,
            CLIENT,
            &mut self.calm_merged,
            sheet::Tile::Icon("crash-warn", IC_WARN),
            heading,
            &meta,
            "crash-report",
        );
        let (x0, x1) = (full.left() + sheet::PAD, full.right() - sheet::PAD);
        let w = x1 - x0;
        let mut y = full.top() + sheet::HEAD_H + 2.0;

        // What the report is, and what sending does.
        let intro = match mode {
            Mode::Browser => crate::i18n::t(
                "A report was saved. Sending it to the developers on GitHub helps them fix this; you can read everything it holds below first. Nothing is sent by itself: Send opens the report form in your browser, filled in, for you to check and submit.",
            ),
            Mode::Offer => crate::i18n::t(
                "A report was saved. Sending it to the developers helps them fix this; you can read everything it holds below first.",
            ),
            Mode::Auto => crate::i18n::t(
                "A report was saved. It goes to the developers by itself when you close this window, with your note if you write one. Nothing personal is sent.",
            ),
        };
        y += paragraph(ui, x0, y, w, intro, 13.0, p.ink2);

        // What the user was doing: sent with an automatic report, kept as it went.
        y += 14.0;
        let label = crate::i18n::t("What were you doing when it happened? (optional)");
        sheet::label(ui, &p, x0, y + 8.0, label, w);
        y += 20.0;
        let note_open = !(mode == Mode::Auto && (sending || delivered));
        let note_rc = Rect::from_min_size(pos2(x0, y), vec2(w, NOTE_H));
        let note_id = Id::unique("crash-what-calm");
        let focused = ui.ctx().memory(|m| m.has_focus(note_id));
        soft_frame(ui.painter(), &p, note_rc, focused && note_open);
        let resp = text_box(
            ui,
            &p,
            note_rc,
            TextIn::Edit(&mut self.what, note_open),
            note_id,
        );
        crate::winui::name(&resp, label);
        y = note_rc.bottom();
        let under_note = match mode {
            Mode::Browser => None,
            Mode::Offer => Some(crate::i18n::t(
                "Send automatically sends where in MDM's code this happened and which MDM and system it ran on, and your note privately. Nothing personal.",
            )),
            Mode::Auto => Some(crate::i18n::t(
                "Your note stays private: only MDM's developer reads it, it is never posted on GitHub.",
            )),
        };
        if let Some(s) = under_note {
            y += 7.0;
            y += paragraph(ui, x0, y, w, s, 12.0, p.ink3);
        }

        // The report's row: its label, then See what's sent, Copy report and Open folder.
        y += 14.0;
        let row_cy = y + 13.0;
        let showing_sent = self.show_sent && auto_payload.is_some();
        let mut right = x1;
        let button = |ui: &mut Ui, right: &mut f32, label: &str, enabled: bool, id: &str| {
            let bw = sheet::button_w(ui, label);
            let rc = Rect::from_min_size(pos2(*right - bw, row_cy - 13.0), vec2(bw, 26.0));
            *right = rc.left() - 4.0;
            sheet::button(ui, &p, rc, label, Btn::Ghost, enabled, Id::unique(id)).clicked()
        };
        let folder = button(
            ui,
            &mut right,
            crate::i18n::t("Open folder"),
            true,
            "crash-calm-folder",
        );
        let copy = button(
            ui,
            &mut right,
            crate::i18n::t("Copy report"),
            made.is_some(),
            "crash-calm-copy",
        );
        if mode != Mode::Browser && auto_payload.is_some() {
            let link = crate::i18n::t(see_label(showing_sent));
            let lx = right - 8.0 - calm_win::link_w(ui, link);
            if calm_win::link(ui, &p, lx, row_cy, link, Id::unique("crash-calm-see")) {
                self.show_sent = !showing_sent;
            }
            right = lx;
        }
        let report_label = if showing_sent {
            crate::i18n::t("What is sent automatically, exactly")
        } else {
            crate::i18n::t("The report")
        };
        sheet::label(ui, &p, x0, row_cy, report_label, right - 10.0 - x0);
        y += 32.0;

        // From the foot up: the attachment's box, the line of what goes on, then the report.
        let mut bottom = full.bottom() - sheet::FOOT_H - 12.0;
        let dump = (mode != Mode::Auto)
            .then(|| made.as_ref().and_then(|m| m.dump.as_ref()))
            .flatten()
            .filter(|d| d.exists());
        let attach_y = dump.is_some().then(|| {
            bottom -= 26.0;
            bottom + 6.0
        });
        let status_cy = bottom - 10.0;
        bottom -= 28.0;
        let box_rc = Rect::from_min_max(pos2(x0, y), pos2(x1, bottom.max(y + 60.0)));
        calm_win::list_box(ui.painter(), &p, box_rc);
        match (&made, &auto_payload) {
            (_, Some(sent_now)) if showing_sent => {
                let text = sent_now.pretty();
                text_box(
                    ui,
                    &p,
                    box_rc,
                    TextIn::Read(&text),
                    Id::unique("crash-sent-calm"),
                );
            }
            (Some(m), _) => {
                text_box(
                    ui,
                    &p,
                    box_rc,
                    TextIn::Read(&m.text),
                    Id::unique("crash-report-calm"),
                );
            }
            (None, _) => {
                let c = box_rc.center() - vec2(0.0, 12.0);
                sheet::spinner(ui, &p, c, 11.0);
                let tw = text_width(ui.painter(), reading, 13.0);
                sheet::line(ui, &p, c.x - tw / 2.0, c.y + 30.0, reading, 13.0, p.ink3, w);
            }
        }

        // What goes on behind it: the symbols, the issue, or the automatic report's way.
        if let Some(s) = self.told.clone() {
            sheet::line(ui, &p, x0, status_cy, &s, 12.5, p.ink2, w);
        } else if fetching.is_none() && mode == Mode::Auto {
            let (s, issue) = auto_line(sending, sent.as_ref());
            let link = issue.map(|n| (n, crate::i18n::t(follow())));
            let room = link.map_or(w, |(_, l)| w - 10.0 - calm_win::link_w(ui, l));
            let tw = sheet::line(ui, &p, x0, status_cy, &s, 12.5, p.ink2, room);
            if let Some((n, l)) = link
                && calm_win::link(
                    ui,
                    &p,
                    x0 + tw + 8.0,
                    status_cy,
                    l,
                    Id::unique("crash-calm-issue"),
                )
            {
                crate::launch::open(mdm_crash::auto::issue_url(n));
            }
        } else if let Some(s) = behind(
            fetching,
            found.as_ref(),
            searching,
            no_symbols.is_some(),
            unpublished,
        ) {
            sheet::line(ui, &p, x0, status_cy, &s, 12.5, p.ink2, w);
        }
        // The crash data never goes automatically: attached only on the browser's way.
        if let Some(ay) = attach_y {
            sheet::check_row(
                ui,
                &p,
                pos2(x0, ay),
                &mut self.attach,
                crate::i18n::t(
                    "Also attach the crash data (.dmp): it may hold addresses, cookies and passwords",
                ),
                true,
                x1,
                Id::unique("crash-calm-attach"),
            );
        }

        // The foot: the sending buttons and Close at the right, Restart at the left.
        let top = sheet::footer(ui, &p, full);
        let frozen = self.frozen(alive);
        let offer = mode == Mode::Offer;
        let manual = crate::i18n::t(manual_label(mode, found.is_some()));
        // From the right: the default way of sending (in the accent), the other one, Close.
        let mut items = Vec::with_capacity(3);
        if offer {
            items.push((
                crate::i18n::t("Send automatically"),
                Btn::Primary,
                auto_payload.is_some() && !sending,
            ));
        }
        items.push((
            manual,
            if mode == Mode::Browser {
                Btn::Primary
            } else {
                Btn::Normal
            },
            made.is_some(),
        ));
        items.push((crate::i18n::t("Close"), Btn::Ghost, true));
        let (b, left) = sheet::buttons_right(ui, &p, x1, top, &items, "crash-calm");
        let first = usize::from(offer);
        let auto_send = offer && b[0].clicked();
        let send = b[first].clicked();
        let close = b[first + 1].clicked();
        // Once the report is read: a freeze or a crash inside OpenGL's driver is noted then, so
        // the start this asks for draws another way (see the classic window).
        let restart = (!alive || frozen) && {
            let label = crate::i18n::t(restart_label(frozen));
            let bw = sheet::button_w(ui, label).min(left - x0).max(40.0);
            let rc = Rect::from_min_size(pos2(x0, top), vec2(bw, sheet::BTN_H));
            sheet::button(
                ui,
                &p,
                rc,
                label,
                Btn::Normal,
                made.is_some(),
                Id::unique("crash-calm-restart"),
            )
            .clicked()
        };

        self.act(
            ui,
            made,
            found.as_ref(),
            auto_payload,
            frozen,
            Pressed {
                auto_send,
                send,
                copy,
                folder,
                restart,
                close,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// The window as it opens for a crash: the report read or not yet, the issue found or not.
    fn window(made: bool, found: bool, kind: mdm_crash::protocol::Kind) -> ReportWindow {
        let dir = std::env::temp_dir();
        let shared = super::super::Shared {
            made: made.then(|| mdm_crash::report::Made {
                kind,
                text: "MDM crashed\n".repeat(80),
                signature: "mdm::list::paint".into(),
                path: dir.join("mdm-crash-sample.txt"),
                dump: None,
                analysis: None,
                notes: Default::default(),
            }),
            searching: !found,
            found: found.then(|| mdm_crash::github::Found {
                number: 1234,
                title: "A crash in the list".into(),
                html_url: "https://example.org/1234".into(),
                state: "open".into(),
            }),
            ..Default::default()
        };
        let (_tx, events) = std::sync::mpsc::channel();
        ReportWindow {
            job: super::super::Job {
                dump: None,
                kind,
                notes: Default::default(),
                data: dir,
                parent: std::process::id(),
                id: "sample".into(),
                consent: None,
                after_close: Arc::default(),
            },
            shared: Arc::new(Mutex::new(shared)),
            events,
            what: "Opening the list".into(),
            attach: false,
            recovered: false,
            consent: None,
            show_sent: false,
            kept: false,
            refused: false,
            told: None,
            icon: None,
            caption_set: false,
            #[cfg(windows)]
            caption_dwm: false,
            fitted: false,
            calm: true,
            calm_merged: false,
        }
    }

    /// The Calm window laid out with the report read and not yet, a crash and a freeze, in a
    /// narrow and a normal window, light and dark, without a panic.
    #[test]
    fn the_calm_crash_report_lays_out() {
        use mdm_crash::protocol::Kind;
        let ctx = egui::Context::default();
        crate::theme::language_fonts(&ctx);
        for dark in [false, true] {
            crate::app::calm::test_dark(Some(dark));
            for size in [vec2(320.0, 300.0), vec2(1200.0, 800.0)] {
                for (made, found, kind) in [
                    (false, false, Kind::Crash),
                    (true, true, Kind::Crash),
                    (true, false, Kind::Freeze),
                ] {
                    let mut w = window(made, found, kind);
                    for k in 0..3 {
                        let mut out = ctx.run_ui(
                            egui::RawInput {
                                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                                time: Some(f64::from(k) * 0.1),
                                ..Default::default()
                            },
                            |ui| w.calm_body(ui, Pos2::ZERO),
                        );
                        out.textures_delta.clear();
                    }
                }
            }
        }
        crate::app::calm::test_dark(None);
    }
}
