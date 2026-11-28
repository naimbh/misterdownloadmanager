//! New download in the Calm design (View → Interface → Calm): Download File Info and Enter new
//! address to download drawn as Calm sheets, each still its own window. The same fields as the
//! classic windows, bound to the same state and giving the same answers: only the drawing is
//! their own.

use std::path::{Path, PathBuf};

use egui::{Color32, Id, Pos2, Rect, Ui, pos2, vec2};

use super::{AddUrl, FILE_INFO, FileInfo, NewUrl, Outcome, Start, display_path, resolve_path};
use super::{dialog_size, window, window_nth};
use crate::app::calm::{Pal, ic, pal, text_mid, tip, type_color};
use crate::calm_sheet::{
    self as sheet, CTL_H, Choice, FOOT_H, Header, IC_CHEVRON, IC_FOLDER, IC_PLUS, Kind, ROW_H,
    Sheet,
};
use crate::model::Category;
use crate::winui;

/// Download File Info's width.
const W: f32 = 500.0;
/// Enter new address's width.
const ADD_W: f32 = 460.0;
/// The Remember row's height (the switch's words and the folder under them).
const REMEMBER_H: f32 = 46.0;
/// A row of a switch alone.
const SWITCH_H: f32 = 34.0;
/// The Server row.
const SERVER_H: f32 = 30.0;

/// A category's icon in the lists: the Calm sidebar's, in its colour.
pub(super) fn category_icon(p: &Pal, c: Category) -> (&'static str, &'static str, Color32) {
    match c {
        Category::Video => ("cat-video", ic::VIDEO, type_color(p, c)),
        Category::Music => ("cat-music", ic::MUSIC, type_color(p, c)),
        Category::Documents => ("cat-docs", ic::DOCS, type_color(p, c)),
        Category::Compressed => ("cat-zip", ic::ZIP, type_color(p, c)),
        Category::Programs => ("cat-apps", ic::APPS, type_color(p, c)),
        Category::Torrents => ("cat-magnet", ic::MAGNET, p.accent_text),
        Category::General | Category::Custom(_) => ("cat-folder", ic::FOLDER, p.ink2),
    }
}

/// The rows' column: after the widest label.
fn value_x(ui: &Ui, s: &Sheet, labels: &[&str]) -> f32 {
    s.left() + sheet::label_width(ui, labels, 82.0)
}

impl FileInfo {
    /// The client height the Calm window needs.
    fn calm_height(&self) -> f32 {
        let through = if self.through.is_some() {
            SWITCH_H
        } else {
            0.0
        };
        Sheet::head_room() + 4.0 + 4.0 * ROW_H + REMEMBER_H + through + SERVER_H + 6.0 + FOOT_H
    }

    /// The window in the Calm design: what the classic one answers, from the same state.
    /// `open_zip` is set when Preview is pressed.
    pub(super) fn calm_window(
        &mut self,
        ctx: &egui::Context,
        zip_state: &Option<Result<(), String>>,
        open_zip: &mut bool,
    ) -> Outcome<Start> {
        let nth = self.nth;
        let size = [W, self.calm_height()];
        let p = pal();
        window_nth(
            ctx,
            FILE_INFO,
            "Download File Info",
            size,
            true,
            p.bg,
            nth,
            |ui, o| self.calm_body(ui, o, size, &p, zip_state, open_zip),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn calm_body(
        &mut self,
        ui: &mut Ui,
        o: Pos2,
        size: [f32; 2],
        p: &Pal,
        zip_state: &Option<Result<(), String>>,
        open_zip: &mut bool,
    ) -> Outcome<Start> {
        let nth = self.nth;
        let own = |base: &str| nth.id(base);
        let title = crate::i18n::os_text(&nth.title("Download File Info"));
        let s = Sheet::of(ui, &title, o, size);
        // A list open as the frame began: Escape and Enter are its own.
        let was_open = sheet::list_open(ui.ctx());

        // ---- the header: the file, its size and where it comes from ----------------------
        let name = Path::new(&self.save_as)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let (size_text, size_ink) = match &self.info {
            None => ("…".to_owned(), p.ink3),
            Some(Ok(pi)) => (
                pi.size
                    .map_or(crate::i18n::t("unknown").to_owned(), dialog_size),
                p.ink2,
            ),
            Some(Err(_)) => (crate::i18n::t("Error").to_owned(), p.bad),
        };
        let host = self.url.host_str().unwrap_or_default().to_owned();
        let dot = if host.is_empty() { "" } else { "  ·  " };
        let shown_name = if name.is_empty() {
            host.as_str()
        } else {
            &name
        };
        let mut y = s.header(
            ui,
            p,
            Header::File(shown_name),
            shown_name,
            &[(&size_text, size_ink), (dot, p.ink3), (&host, p.ink3)],
        );

        // ---- the rows ----------------------------------------------------------------------
        let l_url = crate::i18n::t("URL");
        // i18n: noun: label before the list of categories
        let l_cat = crate::i18n::t("Category");
        let l_save = crate::i18n::t("Save As");
        // i18n: noun: label before a free-text box describing the file
        let l_desc = crate::i18n::t("Description");
        // i18n: label before where a download's server is (its country and round trip)
        let l_server = crate::i18n::t("Server");
        let x = value_x(ui, &s, &[l_url, l_cat, l_save, l_desc, l_server]);
        let right = s.right();
        let lw = x - s.left() - 8.0;

        // URL: an edited address is the one downloaded.
        let cy = y + ROW_H / 2.0;
        sheet::label(ui, p, s.left(), cy, l_url, lw);
        let url_rc = Rect::from_min_max(pos2(x, cy - CTL_H / 2.0), pos2(right, cy + CTL_H / 2.0));
        let url_box = sheet::field(
            ui,
            p,
            url_rc,
            Id::unique(("calm-fi-url", nth.0)),
            &mut self.url_text,
            "",
            true,
            self.url_bad,
            false,
            0.0,
        );
        if url_box.changed() {
            self.url_edited(ui.ctx());
        }
        y += ROW_H;

        // Category, and "+" for a new one (the app's category window).
        let cy = y + ROW_H / 2.0;
        sheet::label(ui, p, s.left(), cy, l_cat, lw);
        let all = Category::all();
        let choices: Vec<Choice> = all
            .iter()
            .map(|c| Choice {
                label: c.shown(),
                icon: Some(category_icon(p, *c)),
            })
            .collect();
        let at = all.iter().position(|c| *c == self.category);
        let plus = Rect::from_min_size(pos2(right - CTL_H, cy - CTL_H / 2.0), vec2(CTL_H, CTL_H));
        let cat_rc = Rect::from_min_max(
            pos2(x, cy - CTL_H / 2.0),
            pos2((x + 240.0).min(plus.left() - 8.0), cy + CTL_H / 2.0),
        );
        let cat_id = Id::unique(("calm-fi-category", nth.0));
        if winui::take_open_for_shot("category") && !sheet::is_open(ui.ctx(), cat_id) {
            sheet::toggle(ui.ctx(), cat_id);
        }
        if let Some(i) = sheet::select(ui, p, cat_rc, cat_id, &choices, at, true, l_cat)
            && let Some(c) = all.get(i)
        {
            self.set_category(*c);
        }
        let plus_rc = Rect::from_min_size(
            pos2(cat_rc.right() + 6.0, cy - CTL_H / 2.0),
            vec2(CTL_H, CTL_H),
        );
        if sheet::icon_button(
            ui,
            p,
            plus_rc,
            Id::unique(("calm-fi-add-category", nth.0)),
            "sheet-plus",
            IC_PLUS,
            crate::i18n::t("Add category"),
            true,
        )
        .clicked()
        {
            self.new_category = true;
        }
        y += ROW_H;

        // Save As: its name is what one changes here; the folders saved to before in its
        // list; Browse opens the system's Save dialog.
        let cy = y + ROW_H / 2.0;
        sheet::label(ui, p, s.left(), cy, l_save, lw);
        let browse_rc =
            Rect::from_min_size(pos2(right - CTL_H, cy - CTL_H / 2.0), vec2(CTL_H, CTL_H));
        let save_rc = Rect::from_min_max(
            pos2(x, cy - CTL_H / 2.0),
            pos2(browse_rc.left() - 6.0, cy + CTL_H / 2.0),
        );
        let save = sheet::field(
            ui,
            p,
            save_rc,
            Id::unique(("calm-fi-save-as", nth.0)),
            &mut self.save_as,
            "",
            true,
            false,
            false,
            24.0,
        );
        if !self.focused {
            save.request_focus();
            self.focused = true;
        }
        if save.changed() {
            self.typed();
        }
        let hist_id = Id::unique(("calm-fi-folders", nth.0));
        let arrow =
            Rect::from_center_size(pos2(save_rc.right() - 15.0, cy), vec2(24.0, CTL_H - 6.0));
        // i18n: Calm Download File Info: tooltip of the arrow in Save As that lists the folders downloads were saved to before
        let folders_t = crate::i18n::t("Folders saved to before");
        if sheet::icon_button(
            ui,
            p,
            arrow,
            hist_id.with("arrow"),
            "sheet-chevron",
            IC_CHEVRON,
            folders_t,
            true,
        )
        .clicked()
            || winui::combo_keys(ui, &save)
        {
            sheet::toggle(ui.ctx(), hist_id);
        }
        // Up / Down step through the folders saved to before (the file name stays).
        let dir = Path::new(&self.save_as).parent().map(Path::to_path_buf);
        let at = self
            .folders
            .iter()
            .position(|f| dir.as_deref() == Some(resolve_path(f).as_path()));
        if !sheet::is_open(ui.ctx(), hist_id)
            && let Some(i) = winui::history_keys(ui, &save, self.folders.len(), at)
        {
            let folder = resolve_path(&self.folders[i]);
            self.set_folder(&folder);
            self.edited = true;
        }
        if sheet::is_open(ui.ctx(), hist_id) {
            let shown: Vec<Choice> = self
                .folders
                .iter()
                .map(|f| Choice {
                    label: display_path(Path::new(f)),
                    icon: Some(("cat-folder", ic::FOLDER, p.ink2)),
                })
                .collect();
            if let Some(i) = sheet::list(
                ui,
                p,
                save_rc,
                hist_id,
                &shown,
                at,
                crate::i18n::t("No folders yet"),
                arrow,
            ) {
                let folder = PathBuf::from(&self.folders[i]);
                self.set_folder(&folder);
            }
        }
        if sheet::icon_button(
            ui,
            p,
            browse_rc,
            Id::unique(("calm-fi-browse", nth.0)),
            "sheet-folder",
            IC_FOLDER,
            crate::i18n::t("Browse"),
            true,
        )
        .clicked()
        {
            let dest = self.dest();
            let dir = dest.parent().map(Path::to_path_buf).unwrap_or_default();
            let name = dest
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let title = crate::i18n::t("Save As").to_owned();
            let replaces = self.picked_replaces.clone();
            winui::start_pick(ui.ctx(), &own("file-info-save-as"), move || {
                let picked = winui::save_dialog(&title, &dir, &name).save_file()?;
                let saved = winui::saved_name(&name, &picked);
                replaces.store(
                    winui::replaces_picked(&picked, &saved),
                    std::sync::atomic::Ordering::Relaxed,
                );
                Some(saved)
            });
        }
        if let Some(path) = winui::picked(ui.ctx(), &own("file-info-save-as")) {
            let replace = self
                .picked_replaces
                .load(std::sync::atomic::Ordering::Relaxed);
            self.set_saved(&path, replace);
        }
        y += ROW_H;

        // "Remember this path for … category", the category's folder under it.
        let caption = crate::i18n::fmt(
            crate::i18n::t("Remember this path for \"{category}\" category"),
            &[("category", &self.folder_category().shown())],
        );
        let sw = Rect::from_min_size(pos2(x, y + 7.0), vec2(32.0, 19.0));
        sheet::switch(
            ui,
            p,
            sw,
            Id::unique(("calm-fi-remember", nth.0)),
            &mut self.remember,
            true,
            &caption,
        );
        let tx = sw.right() + 10.0;
        let painter = ui.painter().clone();
        text_mid(
            &painter,
            tx,
            sw.center().y,
            &[(caption.as_str(), 12.5, p.ink)],
            right - tx,
            false,
        );
        let folder = display_path(&self.folder_of(self.category));
        let fw = text_mid(
            &painter,
            tx,
            sw.center().y + 18.0,
            &[(folder.as_str(), 11.5, p.ink3)],
            right - tx,
            false,
        );
        let folder_rc = Rect::from_min_size(pos2(tx, sw.center().y + 10.0), vec2(fw, 16.0));
        let folder_resp = ui.interact(
            folder_rc,
            Id::unique(("calm-fi-folder", nth.0)),
            egui::Sense::click(),
        );
        winui::name(&folder_resp, crate::i18n::t("Category folder"));
        if folder_resp.hovered() {
            tip(ui, p, folder_rc, &folder);
        }
        if folder_resp.clicked() {
            ui.ctx().copy_text(folder.clone());
        }
        y += REMEMBER_H;

        // Description.
        let cy = y + ROW_H / 2.0;
        sheet::label(ui, p, s.left(), cy, l_desc, lw);
        let desc_rc = Rect::from_min_max(pos2(x, cy - CTL_H / 2.0), pos2(right, cy + CTL_H / 2.0));
        sheet::field(
            ui,
            p,
            desc_rc,
            Id::unique(("calm-fi-description", nth.0)),
            &mut self.description,
            "",
            true,
            false,
            false,
            0.0,
        );
        y += ROW_H;

        // Through a debrid account (#44): on, the service unlocks the link; off, the address
        // is downloaded directly. Either way it is looked up again.
        if let Some(through) = self.through.clone() {
            let mut on = !self.direct;
            let caption = crate::i18n::fmt(
                crate::i18n::t("Download through {service}"),
                &[("service", &through)],
            );
            let sw = Rect::from_min_size(pos2(x, y + 7.5), vec2(32.0, 19.0));
            if sheet::switch(
                ui,
                p,
                sw,
                Id::unique(("calm-fi-through", nth.0)),
                &mut on,
                true,
                &caption,
            ) {
                self.direct = !on;
                self.look_again(ui.ctx());
            }
            text_mid(
                &painter,
                sw.right() + 10.0,
                sw.center().y,
                &[(caption.as_str(), 12.5, p.ink)],
                right - sw.right() - 10.0,
                false,
            );
            y += SWITCH_H;
        }

        // Where the server is (#140), as the look saw it; why the look failed, in words.
        let cy = y + SERVER_H / 2.0;
        sheet::label(ui, p, s.left(), cy, l_server, lw);
        match &self.info {
            None => crate::whereis::line(ui, x, cy + 5.0, right, None, &own(FILE_INFO)),
            Some(Ok(pi)) => {
                if let Some(server) = &pi.server {
                    let seen = crate::whereis::Seen::from(server);
                    crate::whereis::line(ui, x, cy + 5.0, right, Some(&seen), &own(FILE_INFO));
                } else {
                    // i18n: Calm Download File Info, where the server is: nothing was asked of it (the browser had the answer)
                    let t = crate::i18n::t("asked by the browser");
                    text_mid(&painter, x, cy, &[(t, 12.5, p.ink3)], right - x, false);
                }
            }
            Some(Err(reason)) => {
                let text = reason.text().to_owned();
                let w = text_mid(
                    &painter,
                    x,
                    cy,
                    &[(text.as_str(), 12.5, p.bad)],
                    right - x,
                    false,
                );
                let rc = Rect::from_min_size(pos2(x, cy - 9.0), vec2(w, 18.0));
                let resp = ui.interact(
                    rc,
                    Id::unique(("calm-fi-failed", nth.0)),
                    egui::Sense::click(),
                );
                if resp.hovered() {
                    tip(ui, p, rc, &text);
                }
                if resp.clicked() {
                    ui.ctx().copy_text(text);
                }
            }
        }

        // ---- the foot: Preview (a ZIP), Cancel, Download Later, Start Download ------------
        // Held back while the address or the file's name can't be downloaded to (an empty
        // Save As, or a folder, made it the profile folder).
        let name_bad = {
            let typed = self.save_as.trim();
            let dest = self.dest();
            let folder = || {
                self.dest_dir
                    .get(
                        &dest,
                        std::time::Duration::from_secs(1),
                        std::time::Duration::from_millis(50),
                        Some(ui.ctx()),
                        |d| d.is_dir(),
                    )
                    .unwrap_or(false)
            };
            typed.is_empty()
                || typed.ends_with(['\\', '/'])
                || dest.file_name().is_none()
                || folder()
        };
        let blocked = if self.url_bad {
            Some(crate::i18n::t("Invalid address"))
        } else if name_bad {
            Some(crate::i18n::t("Type the file's name in Save As"))
        } else {
            None
        };
        let by = s.foot_y();
        let start_t = crate::i18n::t("Start Download");
        let later_t = crate::i18n::t("Download Later");
        let cancel_t = crate::i18n::t("Cancel");
        let start_rc = Rect::from_min_size(
            pos2(right - sheet::button_w(ui, start_t), by),
            vec2(sheet::button_w(ui, start_t), CTL_H),
        );
        let later_rc = Rect::from_min_size(
            pos2(start_rc.left() - 8.0 - sheet::button_w(ui, later_t), by),
            vec2(sheet::button_w(ui, later_t), CTL_H),
        );
        let cancel_w = sheet::button_w(ui, cancel_t);
        let cancel_rc = Rect::from_min_size(
            pos2(later_rc.left() - 4.0 - cancel_w, by),
            vec2(cancel_w, CTL_H),
        );
        let start = sheet::button(
            ui,
            p,
            start_rc,
            Id::unique(("calm-fi-start", nth.0)),
            start_t,
            Kind::Primary,
            blocked.is_none(),
            blocked,
        );
        let later = sheet::button(
            ui,
            p,
            later_rc,
            Id::unique(("calm-fi-later", nth.0)),
            later_t,
            Kind::Normal,
            blocked.is_none(),
            blocked,
        );
        let cancel = sheet::button(
            ui,
            p,
            cancel_rc,
            Id::unique(("calm-fi-cancel", nth.0)),
            cancel_t,
            Kind::Ghost,
            true,
            None,
        );
        // A ZIP on a server that sends parts: its files to pick (#1775, Zip preview).
        if let Some(state) = zip_state {
            // i18n: verb: Download File Info's button; for a ZIP, it lists the files inside it to pick those to download (#1775)
            let preview_t = crate::i18n::t("Preview");
            let pw = sheet::button_w(ui, preview_t);
            let prc = Rect::from_min_size(pos2(s.left(), by), vec2(pw, CTL_H));
            let why = match state {
                Ok(()) => None,
                Err(why) => Some(why.as_str()),
            };
            let preview = sheet::button(
                ui,
                p,
                prc,
                Id::unique(("calm-fi-preview", nth.0)),
                preview_t,
                Kind::Normal,
                state.is_ok(),
                why,
            );
            if state.is_ok() && preview.hovered() {
                tip(
                    ui,
                    p,
                    prc,
                    crate::i18n::t("List the files inside the ZIP and pick those to download"),
                );
            }
            if preview.clicked() && state.is_ok() {
                *open_zip = true;
            }
            // The files picked in Zip preview: their number beside Preview, where they go on
            // hover.
            if let Some(c) = &self.zip_pick {
                let n = crate::i18n::tn(c.files.len() as u64, "{n} file", "{n} files");
                let nx = prc.right() + 10.0;
                let w = text_mid(
                    &painter,
                    nx,
                    prc.center().y,
                    &[(n.as_str(), 12.0, p.ink3)],
                    (cancel_rc.left() - 8.0 - nx).max(10.0),
                    false,
                );
                let whole = crate::i18n::fmt(
                    crate::i18n::t(
                        "Start downloads only the {files} picked in the ZIP ({size}), into {folder}",
                    ),
                    &[
                        ("files", &n),
                        ("size", &crate::model::size(c.size)),
                        (
                            "folder",
                            &crate::i18n::isolate(&display_path(&self.zip_folder())),
                        ),
                    ],
                );
                let rc = Rect::from_min_size(pos2(nx, prc.center().y - 9.0), vec2(w, 18.0));
                let resp = ui.interact(
                    rc,
                    Id::unique(("calm-fi-zip-pick", nth.0)),
                    egui::Sense::hover(),
                );
                if resp.hovered() {
                    tip(ui, p, rc, &whole);
                }
            }
        }

        // Escape closes an open list first, then the dialog.
        let open = was_open || sheet::list_open(ui.ctx());
        if cancel.clicked() || (!open && winui::escape_pressed(ui)) {
            Outcome::Closed
        } else if blocked.is_some() {
            Outcome::Open
        } else if start.clicked() || (!open && winui::enter_pressed(ui)) {
            Outcome::Done(Start::Now)
        } else if later.clicked() {
            Outcome::Done(Start::Later)
        } else {
            Outcome::Open
        }
    }
}

impl AddUrl {
    fn calm_height(&self) -> f32 {
        Sheet::head_room() + 4.0 + ROW_H + SWITCH_H + 2.0 * ROW_H + 6.0 + FOOT_H
    }

    /// Enter new address to download in the Calm design: the same answers as the classic one.
    pub(super) fn calm_show(&mut self, ctx: &egui::Context) -> Outcome<NewUrl> {
        let size = [ADD_W, self.calm_height()];
        let p = pal();
        window(
            ctx,
            "add-url",
            "Enter new address to download",
            size,
            false,
            p.bg,
            |ui, o| self.calm_body(ui, o, size, &p),
        )
    }

    fn calm_body(&mut self, ui: &mut Ui, o: Pos2, size: [f32; 2], p: &Pal) -> Outcome<NewUrl> {
        let title = crate::i18n::os_text(crate::i18n::t("Enter new address to download"));
        let s = Sheet::of(ui, &title, o, size);
        let was_open = sheet::list_open(ui.ctx());
        // The header: what the window asks for; an error about the address in its place.
        let heading = crate::i18n::t("Enter new address to download");
        let meta = match &self.error {
            Some(e) => (e.as_str(), p.bad),
            None => (
                // i18n: Calm Enter new address to download: the line under the window's heading
                crate::i18n::t("A web or FTP address, or a magnet link"),
                p.ink3,
            ),
        };
        let mut y = s.header(
            ui,
            p,
            Header::Glyph("sheet-link", ic::LINK),
            heading,
            &[meta],
        );

        // i18n: noun: the web address (URL)
        let l_addr = crate::i18n::t("Address");
        // i18n: noun: the user name and password section
        let l_login = crate::i18n::t("Login");
        let l_pass = crate::i18n::t("Password");
        let x = value_x(ui, &s, &[l_addr, l_login, l_pass]);
        let right = s.right();
        let lw = x - s.left() - 8.0;

        // The address, the addresses entered before in its list.
        let cy = y + ROW_H / 2.0;
        sheet::label(ui, p, s.left(), cy, l_addr, lw);
        let addr_rc = Rect::from_min_max(pos2(x, cy - CTL_H / 2.0), pos2(right, cy + CTL_H / 2.0));
        let addr_id = Id::unique("calm-add-url-address");
        let addr = sheet::field(
            ui,
            p,
            addr_rc,
            addr_id,
            &mut self.address,
            "https://",
            true,
            self.error.is_some(),
            false,
            24.0,
        );
        if addr.changed() {
            self.error = None;
        }
        if ui.memory(|m| m.focused().is_none()) {
            addr.request_focus();
        }
        let hist_id = Id::unique("calm-add-url-history");
        let arrow =
            Rect::from_center_size(pos2(addr_rc.right() - 15.0, cy), vec2(24.0, CTL_H - 6.0));
        // i18n: Calm Enter new address to download: tooltip of the arrow that lists the addresses entered before
        let before_t = crate::i18n::t("Addresses entered before");
        if sheet::icon_button(
            ui,
            p,
            arrow,
            hist_id.with("arrow"),
            "sheet-chevron",
            IC_CHEVRON,
            before_t,
            true,
        )
        .clicked()
            || winui::combo_keys(ui, &addr)
        {
            sheet::toggle(ui.ctx(), hist_id);
        }
        let at = self.history.iter().position(|h| *h == self.address.trim());
        if !sheet::is_open(ui.ctx(), hist_id)
            && let Some(i) = winui::history_keys(ui, &addr, self.history.len(), at)
        {
            self.address = self.history[i].clone();
            self.error = None;
        }
        if sheet::is_open(ui.ctx(), hist_id) {
            let shown: Vec<Choice> = self.history.iter().cloned().map(Choice::plain).collect();
            if let Some(i) = sheet::list(
                ui,
                p,
                addr_rc,
                hist_id,
                &shown,
                at,
                crate::i18n::t("No addresses yet"),
                arrow,
            ) {
                self.address = self.history[i].clone();
                self.error = None;
                addr.request_focus();
            }
        }
        y += ROW_H;

        // Use authorization, and the login under it.
        let auth_t = crate::i18n::t("Use authorization");
        let sw = Rect::from_min_size(pos2(x, y + 7.5), vec2(32.0, 19.0));
        sheet::switch(
            ui,
            p,
            sw,
            Id::unique("calm-add-url-auth"),
            &mut self.auth,
            true,
            auth_t,
        );
        text_mid(
            ui.painter(),
            sw.right() + 10.0,
            sw.center().y,
            &[(auth_t, 12.5, p.ink)],
            right - sw.right() - 10.0,
            false,
        );
        y += SWITCH_H;
        for (label, masked) in [(l_login, false), (l_pass, true)] {
            let cy = y + ROW_H / 2.0;
            let ink = if self.auth {
                p.ink3
            } else {
                p.ink3.gamma_multiply(0.6)
            };
            text_mid(ui.painter(), s.left(), cy, &[(label, 12.5, ink)], lw, false);
            let rc = Rect::from_min_max(pos2(x, cy - CTL_H / 2.0), pos2(right, cy + CTL_H / 2.0));
            let v = if masked {
                &mut self.password
            } else {
                &mut self.login
            };
            sheet::field(
                ui,
                p,
                rc,
                Id::unique(("calm-add-url-login", masked)),
                v,
                "",
                self.auth,
                false,
                masked,
                0.0,
            );
            y += ROW_H;
        }

        // The foot: Cancel, OK.
        let by = s.foot_y();
        let ok_t = crate::i18n::t("OK");
        let cancel_t = crate::i18n::t("Cancel");
        let ok_rc = Rect::from_min_size(
            pos2(right - sheet::button_w(ui, ok_t), by),
            vec2(sheet::button_w(ui, ok_t), CTL_H),
        );
        let cancel_rc = Rect::from_min_size(
            pos2(ok_rc.left() - 8.0 - sheet::button_w(ui, cancel_t), by),
            vec2(sheet::button_w(ui, cancel_t), CTL_H),
        );
        let ok = sheet::button(
            ui,
            p,
            ok_rc,
            Id::unique("calm-add-url-ok"),
            ok_t,
            Kind::Primary,
            true,
            None,
        )
        .clicked();
        let cancel = sheet::button(
            ui,
            p,
            cancel_rc,
            Id::unique("calm-add-url-cancel"),
            cancel_t,
            Kind::Ghost,
            true,
            None,
        )
        .clicked();
        let open = was_open || sheet::list_open(ui.ctx());
        if cancel || (!open && winui::escape_pressed(ui)) {
            return Outcome::Closed;
        }
        if ok || (!open && winui::enter_pressed(ui)) {
            match crate::model::parse_address(&self.address) {
                Ok(url) if mdm_engine::supported(&url) || url.scheme() == "magnet" => {
                    return Outcome::Done(NewUrl {
                        url,
                        login: self.typed_login(),
                    });
                }
                _ => self.error = Some(crate::i18n::t("Invalid address").into()),
            }
        }
        Outcome::Open
    }
}
