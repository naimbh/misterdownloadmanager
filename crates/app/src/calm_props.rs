//! File Properties in the Calm design (View → Interface → Calm): a download's details as a Calm
//! sheet in its own window. The same values and fields as the classic window, bound to the same
//! state, with the same buttons' actions; only the drawing is its own.

use std::path::Path;

use egui::{Color32, Id, Pos2, Rect, Ui, pos2, vec2};

use super::{Properties, file_type};
use crate::app::calm::{Pal, pal, text_mid, tip};
use crate::calm_sheet::{self as sheet, CTL_H, FOOT_H, Header, Kind, ROW_H, Sheet};
use crate::dialogs::{Outcome, window};
use crate::model::{Item, Status};
use crate::winui;

/// The window's width.
const W: f32 = 540.0;
/// A line of facts (Type, Status, Size...).
const KV_H: f32 = 25.0;
/// A switch's row.
const SWITCH_H: f32 = 34.0;
/// A line of the last try's note.
const NOTE_H: f32 = 19.0;
/// The room a hairline between the groups takes.
const SEP_H: f32 = 13.0;

impl Properties {
    /// The client height for `item`.
    fn calm_height(&self, item: &Item) -> f32 {
        let complete = item.status == Status::Complete;
        let through = if self.route.service(&item.url).is_some() {
            SWITCH_H
        } else {
            0.0
        };
        let notes = if complete && self.error.is_none() {
            0.0
        } else {
            SEP_H + 2.0 * NOTE_H
        };
        Sheet::head_room()
            + 4.0
            + 4.0 * KV_H
            + SEP_H
            + 3.0 * ROW_H
            + SEP_H
            + KV_H
            + 3.0 * ROW_H
            + through
            + notes
            + 4.0
            + FOOT_H
    }

    /// The window in the Calm design: `Done(())` on OK (the address checked as the classic
    /// one checks it), `Closed` on Cancel, the close box or Escape.
    pub(super) fn calm_window(&mut self, ctx: &egui::Context, item: &Item) -> Outcome<()> {
        let size = [W, self.calm_height(item)];
        let p = pal();
        window(
            ctx,
            &format!("properties-{}", self.id),
            "File Properties",
            size,
            false,
            p.bg,
            |ui, o| self.calm_body(ui, o, size, &p, item),
        )
    }

    fn calm_body(
        &mut self,
        ui: &mut Ui,
        o: Pos2,
        size: [f32; 2],
        p: &Pal,
        item: &Item,
    ) -> Outcome<()> {
        let title = crate::i18n::os_text(crate::i18n::t("File Properties"));
        let s = Sheet::of(ui, &title, o, size);
        let id = self.id;
        let complete = item.status == Status::Complete;
        let running = item.live.is_some();
        // Referer and the login change while the download isn't finished or running.
        let editable = !complete && !running;
        // A running video's stream changes (the next one, a new address): followed.
        if self.stream || item.video.is_some() && running {
            let now = item.file_address();
            self.stream = *now != item.url;
            if self.stream {
                now.as_str().clone_into(&mut self.address);
            }
        }
        let ext = Path::new(&item.file_name)
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        // Complete with a warning (#2064): the warning whole.
        let status = item
            .checksum_warning_text(false)
            .unwrap_or_else(|| item.status_text());
        let warned = item.checksum_warning_text(false).is_some();
        let short = item
            .size
            .map(crate::dialogs::dialog_size)
            .unwrap_or_default();
        let status_ink = if warned {
            p.warn
        } else if item.error.is_some() {
            p.bad
        } else {
            p.ink2
        };
        let dot = if short.is_empty() { "" } else { "  ·  " };
        let mut y = s.header(
            ui,
            p,
            Header::File(&item.file_name),
            &item.file_name,
            &[(&status, status_ink), (dot, p.ink3), (&short, p.ink3)],
        );
        let painter = ui.painter().clone();

        // The labels, in this language: the column starts after the widest.
        let l_type = crate::i18n::t("Type:").trim_end_matches(':').to_owned();
        let l_status = crate::i18n::t("Status:").trim_end_matches(':').to_owned();
        let l_size = crate::i18n::t("Size:").trim_end_matches(':').to_owned();
        let l_server = crate::i18n::t("Server:").trim_end_matches(':').to_owned();
        let l_save = crate::i18n::t("Save To:").trim_end_matches(':').to_owned();
        let l_addr = crate::i18n::t("Address:").trim_end_matches(':').to_owned();
        let l_desc = crate::i18n::t("Description:")
            .trim_end_matches(':')
            .to_owned();
        // i18n: Calm File Properties: label before the web page the file was obtained from
        let l_page = crate::i18n::t("Web page");
        let l_ref = crate::i18n::t("Referer:").trim_end_matches(':').to_owned();
        let l_login = crate::i18n::t("Login");
        let l_pass = crate::i18n::t("Password");
        let labels = [
            l_type.as_str(),
            &l_status,
            &l_size,
            &l_server,
            &l_save,
            &l_addr,
            &l_desc,
            l_page,
            &l_ref,
            l_login,
            l_pass,
        ];
        let x = s.left() + sheet::label_width(ui, &labels, 96.0);
        let right = s.right();
        let lw = x - s.left() - 8.0;

        // ---- the facts ---------------------------------------------------------------------
        let size_text = item.size.map_or_else(String::new, |b| {
            crate::i18n::fmt(
                crate::i18n::t("{size} ({bytes} Bytes)"),
                &[
                    ("size", &crate::dialogs::dialog_size(b)),
                    ("bytes", &crate::i18n::integer(b)),
                ],
            )
        });
        let facts = [
            (l_type.as_str(), file_type(&item.file_name, &ext), p.ink),
            (l_status.as_str(), status.clone(), status_ink),
            (l_size.as_str(), size_text, p.ink),
        ];
        for (n, (label, value, ink)) in facts.iter().enumerate() {
            let cy = y + KV_H / 2.0;
            sheet::label(ui, p, s.left(), cy, label, lw);
            fact(
                ui,
                p,
                x,
                cy,
                right,
                value,
                *ink,
                Id::unique(("calm-props-fact", id, n)),
            );
            y += KV_H;
        }
        // Where its server was (#140): as the last run saw it, or the running one sees it.
        let cy = y + KV_H / 2.0;
        sheet::label(ui, p, s.left(), cy, &l_server, lw);
        let seen = item
            .snap
            .as_ref()
            .and_then(|s| s.server.as_ref())
            .map(crate::whereis::Seen::from)
            .or_else(|| item.server.clone());
        let helpers = item.video.is_some() || item.gallery.is_some();
        if item.torrent.is_some() || helpers && seen.is_none() {
            let t = crate::i18n::t("not one server (peers, or a helper's)");
            text_mid(&painter, x, cy, &[(t, 13.0, p.ink2)], right - x, false);
        } else if seen.is_some() {
            crate::whereis::line(
                ui,
                x,
                cy + 5.0,
                right,
                seen.as_ref(),
                &format!("props-{id}"),
            );
        } else {
            let t = crate::i18n::t("known once it has run");
            text_mid(&painter, x, cy, &[(t, 13.0, p.ink3)], right - x, false);
        }
        y += KV_H;
        y = separator(&painter, p, &s, y);

        // ---- where it is, its address and description ---------------------------------------
        // Moving: a finished file is moved; one that hasn't started gets a new destination; one
        // stopped part-way takes its part file and resume state along (#1739).
        let cy = y + ROW_H / 2.0;
        sheet::label(ui, p, s.left(), cy, &l_save, lw);
        // i18n: verb: move the file to another folder
        let move_t = crate::i18n::t("Move");
        let move_w = sheet::button_w(ui, move_t);
        let move_rc =
            Rect::from_min_size(pos2(right - move_w, cy - CTL_H / 2.0), vec2(move_w, CTL_H));
        let dest = match &self.move_to {
            Some(dir) => dir.join(&item.file_name),
            None => item.dest.clone(),
        };
        sheet::readonly(
            ui,
            p,
            Rect::from_min_max(
                pos2(x, cy - CTL_H / 2.0),
                pos2(move_rc.left() - 8.0, cy + CTL_H / 2.0),
            ),
            Id::unique(("calm-props-dest", id)),
            &dest.display().to_string(),
            0.0,
        );
        let refused = item.move_refused();
        let movable = refused.is_none();
        let pick = sheet::button(
            ui,
            p,
            move_rc,
            Id::unique(("calm-props-move", id)),
            move_t,
            Kind::Normal,
            movable,
            refused.map(crate::i18n::t),
        )
        .clicked();
        if pick && movable {
            let title = crate::i18n::t("Move to folder").to_owned();
            let from = item.dest.parent().unwrap_or(Path::new(".")).to_path_buf();
            winui::start_pick(ui.ctx(), &format!("move-to-{id}"), move || {
                crate::winui::file_dialog(&title)
                    .set_directory(from)
                    .pick_folder()
            });
        }
        if let Some(dir) = winui::picked(ui.ctx(), &format!("move-to-{id}")) {
            self.move_to = Some(dir);
        }
        y += ROW_H;

        // The address can be replaced (Refresh download address) while the download isn't
        // finished or running, and is a file's own.
        let cy = y + ROW_H / 2.0;
        sheet::label(ui, p, s.left(), cy, &l_addr, lw);
        let addr_rc = Rect::from_min_max(pos2(x, cy - CTL_H / 2.0), pos2(right, cy + CTL_H / 2.0));
        if self.address_editable(item) {
            let edit = sheet::field(
                ui,
                p,
                addr_rc,
                Id::unique(("calm-props-address", id)),
                &mut self.address,
                "",
                true,
                self.error.is_some(),
                false,
                0.0,
            );
            if edit.changed() {
                self.error = None;
            }
        } else {
            sheet::readonly(
                ui,
                p,
                addr_rc,
                Id::unique(("calm-props-address-ro", id)),
                &self.address,
                0.0,
            );
        }
        y += ROW_H;

        let cy = y + ROW_H / 2.0;
        sheet::label(ui, p, s.left(), cy, &l_desc, lw);
        sheet::field(
            ui,
            p,
            Rect::from_min_max(pos2(x, cy - CTL_H / 2.0), pos2(right, cy + CTL_H / 2.0)),
            Id::unique(("calm-props-description", id)),
            &mut self.description,
            "",
            true,
            false,
            false,
            0.0,
        );
        y += ROW_H;
        y = separator(&painter, p, &s, y);

        // ---- where it came from, and how it signs in ------------------------------------------
        // A video's page, a file's referer (#795).
        let cy = y + KV_H / 2.0;
        sheet::label(ui, p, s.left(), cy, l_page, lw);
        let page = item.web_page().unwrap_or(crate::i18n::t("Unknown"));
        let page_resp = fact(
            ui,
            p,
            x,
            cy,
            right,
            page,
            p.ink,
            Id::unique(("calm-props-page", id)),
        );
        if page_resp {
            tip(
                ui,
                p,
                Rect::from_min_size(pos2(x, cy - 9.0), vec2(right - x, 18.0)),
                crate::i18n::t("The web page from which this file was obtained:")
                    .trim_end_matches(':'),
            );
        }
        y += KV_H;

        let cy = y + ROW_H / 2.0;
        sheet::label(ui, p, s.left(), cy, &l_ref, lw);
        sheet::field(
            ui,
            p,
            Rect::from_min_max(pos2(x, cy - CTL_H / 2.0), pos2(right, cy + CTL_H / 2.0)),
            Id::unique(("calm-props-referer", id)),
            &mut self.referer,
            "",
            editable,
            false,
            false,
            0.0,
        );
        y += ROW_H;
        for (label, masked) in [(l_login, false), (l_pass, true)] {
            let cy = y + ROW_H / 2.0;
            sheet::label(ui, p, s.left(), cy, label, lw);
            let v = if masked {
                &mut self.password
            } else {
                &mut self.login
            };
            sheet::field(
                ui,
                p,
                Rect::from_min_max(pos2(x, cy - CTL_H / 2.0), pos2(right, cy + CTL_H / 2.0)),
                Id::unique(("calm-props-login", id, masked)),
                v,
                "",
                editable,
                false,
                masked,
                0.0,
            );
            y += ROW_H;
        }
        // Through a debrid account (#44): off, downloaded directly. It changes while the
        // download isn't running or finished.
        if let Some(service) = self.route.service(&item.url) {
            let mut on = !self.direct;
            let caption =
                crate::i18n::fmt(crate::i18n::t("Through {service}"), &[("service", service)]);
            let sw = Rect::from_min_size(pos2(x, y + 7.5), vec2(32.0, 19.0));
            sheet::switch(
                ui,
                p,
                sw,
                Id::unique(("calm-props-through", id)),
                &mut on,
                editable,
                &caption,
            );
            self.direct = !on;
            text_mid(
                &painter,
                sw.right() + 10.0,
                sw.center().y,
                &[(
                    caption.as_str(),
                    12.5,
                    if editable { p.ink } else { p.ink3 },
                )],
                right - sw.right() - 10.0,
                false,
            );
            y += SWITCH_H;
        }

        // ---- the last try ----------------------------------------------------------------------
        if !complete || self.error.is_some() {
            y = separator(&painter, p, &s, y);
            if !complete {
                let last = item.last_try.clone().unwrap_or_default();
                let last_try =
                    crate::i18n::fmt(crate::i18n::t("Last try  {last}"), &[("last", &last)]);
                text_mid(
                    &painter,
                    s.left(),
                    y + NOTE_H / 2.0,
                    &[(last_try.as_str(), 12.0, p.ink3)],
                    right - s.left(),
                    false,
                );
            }
            y += NOTE_H;
            // The window's own error (a bad address) takes the Result line's place.
            let (line, ink, whole) = match &self.error {
                Some(e) => (e.clone(), p.bad, e.clone()),
                None => {
                    let result = item.error.clone().unwrap_or_else(|| item.status_text());
                    (
                        crate::i18n::fmt(
                            crate::i18n::t("Result: {result}"),
                            &[("result", &result)],
                        ),
                        if item.error.is_some() { p.bad } else { p.ink3 },
                        result,
                    )
                }
            };
            let w = text_mid(
                &painter,
                s.left(),
                y + NOTE_H / 2.0,
                &[(line.as_str(), 12.0, ink)],
                right - s.left(),
                false,
            );
            let rc = Rect::from_min_size(pos2(s.left(), y + 1.0), vec2(w, NOTE_H - 2.0));
            let resp = ui.interact(
                rc,
                Id::unique(("calm-props-result", id)),
                egui::Sense::click(),
            );
            if resp.hovered() {
                tip(ui, p, rc, &whole);
            }
            if resp.clicked() {
                ui.ctx().copy_text(whole);
            }
        }

        // ---- the foot: Connection..., Files... | Open, Cancel, OK ------------------------------
        let by = s.foot_y();
        let mut lx = s.left();
        // Its own User-Agent, headers, proxy and number of connections (#1778): changed while
        // it isn't running, for its next start.
        if Self::request_editable(item) {
            let label = crate::i18n::t("Connection...");
            let w = sheet::button_w(ui, label);
            let pressed = sheet::button(
                ui,
                p,
                Rect::from_min_size(pos2(lx, by), vec2(w, CTL_H)),
                Id::unique(("calm-props-connection", id)),
                label,
                Kind::Normal,
                !running,
                Some(crate::i18n::t(
                    "Pause the download to change how it connects",
                )),
            )
            .clicked();
            if pressed && !running && self.request.is_none() {
                self.request_wanted = true;
            }
            lx += w + 8.0;
        }
        if item.torrent.is_some() {
            // i18n: File Properties button that opens the selected torrent's file list
            let label = crate::i18n::t("Files...");
            let w = sheet::button_w(ui, label);
            if sheet::button(
                ui,
                p,
                Rect::from_min_size(pos2(lx, by), vec2(w, CTL_H)),
                Id::unique(("calm-props-files", id)),
                label,
                Kind::Normal,
                true,
                None,
            )
            .clicked()
            {
                self.files_requested = true;
            }
        }
        let ok_t = crate::i18n::t("OK");
        let cancel_t = crate::i18n::t("Cancel");
        // i18n: verb: opens the file
        let open_t = crate::i18n::t("Open");
        let ok_w = sheet::button_w(ui, ok_t);
        let ok_rc = Rect::from_min_size(pos2(right - ok_w, by), vec2(ok_w, CTL_H));
        let cancel_w = sheet::button_w(ui, cancel_t);
        let cancel_rc = Rect::from_min_size(
            pos2(ok_rc.left() - 8.0 - cancel_w, by),
            vec2(cancel_w, CTL_H),
        );
        let open_w = sheet::button_w(ui, open_t);
        let open_rc = Rect::from_min_size(
            pos2(cancel_rc.left() - 4.0 - open_w, by),
            vec2(open_w, CTL_H),
        );
        let open = sheet::button(
            ui,
            p,
            open_rc,
            Id::unique(("calm-props-open", id)),
            open_t,
            Kind::Normal,
            complete,
            Some(crate::i18n::t("The download isn't complete yet")),
        )
        .clicked();
        if open && complete {
            crate::dialogs::open_download(&item.dest, item.moved_away);
        }
        let cancel = sheet::button(
            ui,
            p,
            cancel_rc,
            Id::unique(("calm-props-cancel", id)),
            cancel_t,
            Kind::Ghost,
            true,
            None,
        )
        .clicked();
        let ok = sheet::button(
            ui,
            p,
            ok_rc,
            Id::unique(("calm-props-ok", id)),
            ok_t,
            Kind::Primary,
            true,
            None,
        )
        .clicked();
        if cancel || winui::escape_pressed(ui) {
            Outcome::Closed
        } else if ok || winui::enter_pressed(ui) {
            if self.address_ok(item) {
                Outcome::Done(())
            } else {
                self.error =
                    Some(crate::i18n::t("The address must be an http(s) or ftp(s) address").into());
                Outcome::Open
            }
        } else {
            Outcome::Open
        }
    }
}

/// A fact's value at `x`, its middle at `cy`, cut before `right`: whole on hover when cut, and
/// copied on a click. Returns whether it is hovered (and not cut: the caller may say more).
#[allow(clippy::too_many_arguments)]
fn fact(ui: &Ui, p: &Pal, x: f32, cy: f32, right: f32, value: &str, ink: Color32, id: Id) -> bool {
    let painter = ui.painter();
    let w = text_mid(painter, x, cy, &[(value, 13.0, ink)], right - x, false);
    let cut = crate::app::calm::text_width(painter, value, 13.0) > right - x + 0.5;
    let rc = Rect::from_min_size(pos2(x, cy - 9.0), vec2(w.max(1.0), 18.0));
    let resp = ui.interact(rc, id, egui::Sense::click());
    if resp.clicked() {
        ui.ctx().copy_text(value.to_owned());
    }
    if resp.hovered() && cut {
        tip(ui, p, rc, value);
        return false;
    }
    resp.hovered()
}

/// A hairline between groups of rows; returns where the next group starts.
fn separator(painter: &egui::Painter, p: &Pal, s: &Sheet, y: f32) -> f32 {
    let ly = (y + SEP_H / 2.0).round() + 0.5;
    painter.hline(s.left()..=s.right(), ly, egui::Stroke::new(1.0, p.line2));
    y + SEP_H
}
