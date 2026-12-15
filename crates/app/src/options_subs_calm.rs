//! Windows Options opens, in the Calm design (View → Interface → Calm): Import settings' review
//! (each change with its check box, a list's entries under it, Select all, Select none, Apply
//! and Cancel), Remote → Send to devices... (the devices this MDM sends to, those found on the
//! network, the address and code that pair one) and Remote → aria2 RPC... (on or off, the port,
//! the local network and web pages, the secret and the address). Each keeps the classic window's
//! draft, keys and answers; only the drawing is Calm's.

use egui::{CornerRadius, Id, Pos2, Rect, Sense, Ui, pos2, vec2};

use super::*;
use crate::app::calm::{Pal, ic, paint_icon, pal};
use crate::calm_sheet::{self as sheet, Btn, ListState, Tick};
use crate::calm_win;
use crate::settingsio::{FIRST_GROUP, OTHER_GROUP, Review, Risk};

const IC_IMPORT: &str = r#"<path d="M12 3.5v11"/><path d="m7.5 10 4.5 4.5 4.5-4.5"/><path d="M4.5 16.5v2a2 2 0 0 0 2 2h11a2 2 0 0 0 2-2v-2"/>"#;
const IC_DEVICES: &str = r#"<rect x="2.5" y="4.5" width="13" height="10" rx="1.5"/><path d="M1.5 18.5h15"/><rect x="17.5" y="8.5" width="5" height="11" rx="1.2"/>"#;

/// The windows' sizes.
const REVIEW: [f32; 2] = [720.0, 600.0];
const SEND_TO: [f32; 2] = [500.0, 640.0];
const ARIA2: [f32; 2] = [500.0, 560.0];
/// A list's row, and its column titles' row.
const ROW: f32 = 30.0;
const HEAD: f32 = 28.0;

/// What the Calm windows keep between frames.
#[derive(Default)]
pub(super) struct Subs {
    /// Import settings: the first group's list and the other's.
    review: [ListState; 2],
    /// Send to devices: the paired devices' list and the found ones'.
    peers: ListState,
    found: ListState,
    /// Each window's title bar merged into its page (macOS).
    merged: [bool; 3],
}

impl Subs {
    pub(super) fn leave_review(&mut self) {
        calm_win::leave(crate::i18n::t("Import settings"), &mut self.merged[0]);
    }

    pub(super) fn leave_send_to(&mut self) {
        calm_win::leave(crate::i18n::t("Send to devices"), &mut self.merged[1]);
    }

    pub(super) fn leave_aria2(&mut self) {
        calm_win::leave(crate::i18n::t("aria2 RPC"), &mut self.merged[2]);
    }
}

/// The settingsio tick as a Calm box's.
fn tick_of(t: crate::settingsio::Tick) -> Tick {
    match t {
        crate::settingsio::Tick::On => Tick::On,
        crate::settingsio::Tick::Part => Tick::Some,
        crate::settingsio::Tick::Off => Tick::Off,
    }
}

/// A check box with its caption that may stand for part of a group (`tick`), the caption
/// clickable too, at `at` (the box's top left), cut before `right`; whether it was clicked.
#[allow(clippy::too_many_arguments)]
fn tri_row(
    ui: &mut Ui,
    p: &Pal,
    at: Pos2,
    tick: Tick,
    label: &str,
    right: f32,
    bold: bool,
    id: Id,
) -> bool {
    let painter = ui.painter().clone();
    let g = if bold {
        crate::app::calm::line_galley_w(
            &painter,
            &[(label, 13.0, p.ink, crate::app::calm::Weight::Medium)],
            right - at.x - 26.0,
        )
    } else {
        crate::app::calm::line_galley(&painter, &[(label, 13.0, p.ink)], right - at.x - 26.0)
    };
    let whole = Rect::from_min_size(at - vec2(3.0, 3.0), vec2(26.0 + g.size().x, 22.0));
    let resp = ui.interact(whole, id, Sense::click());
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, true, tick == Tick::On, label)
    });
    let rc = Rect::from_min_size(at, vec2(16.0, 16.0));
    sheet::paint_box(ui, p, rc, tick, true, resp.hovered(), resp.has_focus());
    painter.galley(
        pos2(at.x + 25.0, (rc.center().y - g.size().y / 2.0).round()),
        g,
        p.ink,
    );
    resp.clicked()
}

/// A list's column titles in their row `rc` (a soft band at the top of the list's box): at each
/// of `xs`, cut before the next.
fn column_titles(ui: &Ui, p: &Pal, rc: Rect, titles: &[&str], xs: &[f32]) {
    ui.painter().rect_filled(
        rc,
        CornerRadius {
            nw: 12,
            ne: 12,
            sw: 0,
            se: 0,
        },
        p.line,
    );
    for (i, t) in titles.iter().enumerate() {
        let next = xs.get(i + 1).copied().unwrap_or(rc.right() - 10.0);
        sheet::line(
            ui,
            p,
            xs[i],
            rc.center().y,
            t,
            11.5,
            p.ink3,
            next - xs[i] - 8.0,
        );
    }
}

/// Where a list's columns start in `rc`, at `shares` of its width.
fn columns(rc: Rect, shares: &[f32]) -> Vec<f32> {
    let inner = rc.width() - 24.0;
    let mut x = rc.left() + 12.0;
    shares
        .iter()
        .map(|s| {
            let at = x;
            x += inner * s;
            at
        })
        .collect()
}

// ---- Import settings -----------------------------------------------------------------------

impl OptionsDialog {
    pub(super) fn review_calm(
        &mut self,
        ctx: &egui::Context,
        review: &mut Review,
        open: &mut Vec<bool>,
    ) -> Outcome<()> {
        open.resize(review.changes.len(), true);
        let p = pal();
        let subs = &mut self.subs_calm;
        window(
            ctx,
            "opt-settings-review",
            "Import settings",
            REVIEW,
            false,
            p.bg,
            |ui, o| review_body(ui, o, REVIEW, &p, review, open, subs),
        )
    }
}

/// One change's row or one of its list's entries.
#[derive(Clone, Copy)]
enum Line {
    Change(usize),
    Item(usize, usize),
}

/// The rows a group shows: each change, and its list's entries while it is open.
fn lines_of(review: &Review, group: std::ops::Range<usize>, open: &[bool]) -> Vec<Line> {
    let mut lines = Vec::new();
    for c in group {
        lines.push(Line::Change(c));
        if open[c] {
            lines.extend((0..review.changes[c].items.len()).map(|i| Line::Item(c, i)));
        }
    }
    lines
}

/// Import settings' page in `size` at `o`.
fn review_body(
    ui: &mut Ui,
    o: Pos2,
    size: [f32; 2],
    p: &Pal,
    review: &mut Review,
    open: &mut [bool],
    subs: &mut Subs,
) -> Outcome<()> {
    let [top, rest] = review.groups();
    let applied = review.applied();
    let runs = review
        .changes
        .iter()
        .any(|c| c.risk == Some(Risk::Runs) && c.applies());
    let title = crate::i18n::t("Import settings");
    let full = calm_win::page(
        ui,
        p,
        title,
        o,
        size,
        &mut subs.merged[0],
        sheet::Tile::Icon("import", IC_IMPORT),
        title,
        &[(crate::i18n::t("Options"), p.ink2)],
        "opt-settings-review",
    );
    let (x0, x1) = (full.left() + sheet::PAD, full.right() - sheet::PAD);
    let mut y = full.top() + sheet::HEAD_H + 4.0;
    let head = crate::i18n::tn(
        applied as u64,
        "This import changes {n} setting. Check it, then choose Apply.",
        "This import changes {n} settings. Check them, then choose Apply.",
    );
    y += calm_win::paragraph(ui, x0, y, x1, &head, 13.0, p.ink);
    if runs {
        y += 4.0;
        y += calm_win::paragraph(
            ui,
            x0,
            y,
            x1,
            crate::i18n::t(
                "A setting that runs a program is not ticked: tick it only if you trust where the file comes from.",
            ),
            12.5,
            p.warn,
        );
    }
    if review.newer {
        y += 4.0;
        y += calm_win::paragraph(
            ui,
            x0,
            y,
            x1,
            crate::i18n::t(
                "They come from a newer Mister Download Manager: what this version doesn't know is kept for when it is updated.",
            ),
            12.5,
            p.ink3,
        );
    }
    y += 12.0;

    // The two lists to the footer: the changes that decide most under their heading, then the
    // others under theirs; the first takes all it needs when both fit, else leaves the other
    // room for its heading and three rows.
    let bottom = full.bottom() - sheet::FOOT_H - 12.0;
    let heading_h = 28.0;
    let shown = |g: &std::ops::Range<usize>| lines_of(review, g.clone(), open).len();
    let (top_rows, rest_rows) = (shown(&top), shown(&rest));
    let box_h = |rows: usize| HEAD + ROW * rows.max(1) as f32 + 2.0;
    let mut top_h = 0.0;
    if !top.is_empty() {
        let room = bottom - y - heading_h;
        let others = if rest.is_empty() {
            0.0
        } else if box_h(top_rows) + 12.0 + heading_h + box_h(rest_rows) <= room {
            12.0 + heading_h + box_h(rest_rows)
        } else {
            12.0 + heading_h + box_h(rest_rows.min(3))
        };
        top_h = box_h(top_rows).min(room - others).max(HEAD + ROW + 2.0);
    }
    let cols = [
        crate::i18n::t("Setting"),
        crate::i18n::t("Now"),
        crate::i18n::t("New"),
        crate::i18n::t("Note"),
    ];
    let groups = [
        (top, crate::i18n::t(FIRST_GROUP), top_h, 0usize),
        (rest, crate::i18n::t(OTHER_GROUP), 0.0, 1usize),
    ];
    for (group, caption, h, k) in groups {
        if group.is_empty() {
            continue;
        }
        let tick = tick_of(review.tick(group.clone()));
        if tri_row(
            ui,
            p,
            pos2(x0, y + 5.0),
            tick,
            caption,
            x1,
            true,
            Id::unique(("opt-review-calm-group", k)),
        ) {
            review.set(group.clone(), tick != Tick::On);
        }
        y += heading_h;
        let h = if k == 0 {
            h
        } else {
            (bottom - y).max(HEAD + ROW + 2.0)
        };
        let rc = Rect::from_min_max(pos2(x0, y), pos2(x1, y + h));
        let name = if k == 0 {
            crate::i18n::t("Changes to check first")
        } else {
            crate::i18n::t("Changes")
        };
        review_list(
            ui,
            p,
            rc,
            &cols,
            review,
            group,
            open,
            &mut subs.review[k],
            name,
            k,
        );
        y = rc.bottom() + 12.0;
    }

    // Select all and Select none at the left; Apply (how many of the changes it makes) and
    // Cancel at the right.
    let top_y = sheet::footer(ui, p, full);
    let ticked = review.ticked();
    let apply_label = crate::i18n::fmt(
        crate::i18n::t("Apply {n} of {total}"),
        &[
            ("n", &crate::i18n::integer(ticked as u64)),
            ("total", &crate::i18n::integer(applied as u64)),
        ],
    );
    let (b, _) = sheet::buttons_right(
        ui,
        p,
        x1,
        top_y,
        &[
            (apply_label.as_str(), Btn::Primary, ticked > 0),
            (crate::i18n::t("Cancel"), Btn::Ghost, true),
        ],
        "opt-review-calm",
    );
    let everything = 0..review.changes.len();
    let all_l = crate::i18n::t("Select all");
    let none_l = crate::i18n::t("Select none");
    let all_rc = Rect::from_min_size(
        pos2(x0, top_y),
        vec2(sheet::button_w(ui, all_l), sheet::BTN_H),
    );
    let none_rc = Rect::from_min_size(
        pos2(all_rc.right() + 8.0, top_y),
        vec2(sheet::button_w(ui, none_l), sheet::BTN_H),
    );
    let all = sheet::button(
        ui,
        p,
        all_rc,
        all_l,
        Btn::Normal,
        review.tick(everything.clone()) != crate::settingsio::Tick::On,
        Id::unique("opt-review-calm-all"),
    )
    .clicked();
    let none = sheet::button(
        ui,
        p,
        none_rc,
        none_l,
        Btn::Normal,
        ticked > 0,
        Id::unique("opt-review-calm-none"),
    )
    .clicked();
    if all || none {
        review.set(everything, all);
    }
    let ticked = review.ticked();
    if b[0].clicked() && ticked > 0 {
        Outcome::Done(())
    } else if b[1].clicked() || winui::escape_pressed(ui) {
        Outcome::Closed
    } else {
        Outcome::Open
    }
}

/// One group of the review as a Calm list in `rc`: each change with its check box, a list's
/// entries under it (its arrow shows or hides them), each with its own; a value this version
/// can't read has its box greyed. Space or a double-click ticks the selected row (a
/// double-click opens or closes a list), Right and Left open and close a list.
#[allow(clippy::too_many_arguments)]
fn review_list(
    ui: &mut Ui,
    p: &Pal,
    rc: Rect,
    cols: &[&str; 4],
    review: &mut Review,
    group: std::ops::Range<usize>,
    open: &mut [bool],
    st: &mut ListState,
    name: &str,
    k: usize,
) {
    calm_win::list_box(ui.painter(), p, rc);
    let head = Rect::from_min_size(rc.min, vec2(rc.width(), HEAD));
    let xs = columns(rc, &[0.31, 0.21, 0.21, 0.27]);
    column_titles(ui, p, head, cols, &xs);
    let lines = lines_of(review, group, open);
    // Each row's cells, its depth, its tick (None: it can't be applied), and whether it is a
    // list that opens (and is open).
    type Row = ([String; 4], f32, Option<Tick>, Option<bool>);
    let rows: Vec<Row> = lines
        .iter()
        .map(|line| match *line {
            Line::Change(c) => {
                let ch = &review.changes[c];
                (
                    [ch.label(), ch.now.clone(), ch.new.clone(), ch.note()],
                    0.0,
                    ch.applies().then(|| tick_of(ch.tick())),
                    (!ch.items.is_empty()).then_some(open[c]),
                )
            }
            Line::Item(c, i) => {
                let it = &review.changes[c].items[i];
                let iso = crate::i18n::isolate;
                (
                    [
                        iso(&it.name),
                        iso(&it.now_text()),
                        iso(&it.new_text()),
                        String::new(),
                    ],
                    1.0,
                    Some(if it.on { Tick::On } else { Tick::Off }),
                    None,
                )
            }
        })
        .collect();
    let body = Rect::from_min_max(
        pos2(rc.left() + 4.0, head.bottom() + 1.0),
        pos2(rc.right() - 4.0, rc.bottom() - 2.0),
    );
    let (mut toggle, mut flip) = (None, None);
    let id = format!("opt-review-calm-{k}");
    let ev = sheet::list(
        ui,
        p,
        body,
        rows.len(),
        ROW,
        st,
        &id,
        name,
        |ui, i, r, _selected| {
            let (cells, depth, tick, list) = &rows[i];
            let which = match lines[i] {
                Line::Change(c) => (c, usize::MAX),
                Line::Item(c, n) => (c, n),
            };
            let cy = r.center().y;
            let x = xs[0] - 4.0 + 18.0 * depth;
            if let Some(open) = list {
                let arrow = Rect::from_center_size(pos2(x + 7.0, cy), vec2(18.0, 20.0));
                let resp = ui.interact(
                    arrow,
                    Id::unique(("opt-review-calm-arrow", k, which)),
                    Sense::click(),
                );
                if resp.clicked() {
                    flip = Some(i);
                }
                paint_icon(
                    ui,
                    ui.painter(),
                    if *open { "chevron-down" } else { "chevron" },
                    if *open {
                        sheet::CHEVRON_DOWN
                    } else {
                        sheet::CHEVRON
                    },
                    if resp.hovered() { p.ink } else { p.ink3 },
                    Rect::from_center_size(arrow.center(), vec2(13.0, 13.0)),
                    2.0,
                );
            }
            let boxr = Rect::from_min_size(pos2(x + 17.0, cy - 8.0), vec2(16.0, 16.0));
            match tick {
                Some(t) => {
                    if sheet::check_box(
                        ui,
                        p,
                        boxr,
                        *t,
                        true,
                        Id::unique(("opt-review-calm-box", k, which)),
                        &cells[0],
                    )
                    .clicked()
                    {
                        toggle = Some(i);
                    }
                }
                None => sheet::paint_box(ui, p, boxr, Tick::Off, false, false, false),
            }
            for (c, cell) in cells.iter().enumerate() {
                let from = if c == 0 { boxr.right() + 9.0 } else { xs[c] };
                let next = xs.get(c + 1).copied().unwrap_or(r.right() - 6.0);
                let (size, ink) = match c {
                    0 => (12.5, p.ink),
                    2 => (12.5, p.accent_text),
                    3 => (12.0, p.warn),
                    _ => (12.5, p.ink2),
                };
                sheet::line(ui, p, from, cy, cell, size, ink, next - from - 8.0);
            }
        },
    );
    if let Some(i) = ev.space {
        toggle = Some(i);
    }
    if let Some(i) = ev.double_clicked {
        if rows[i].3.is_some() {
            flip = Some(i);
        } else {
            toggle = Some(i);
        }
    }
    if let Some(i) = ev.right.filter(|i| rows[*i].3 == Some(false)) {
        flip = Some(i);
    }
    if let Some(i) = ev.left.filter(|i| rows[*i].3 == Some(true)) {
        flip = Some(i);
    }
    if let Some(i) = flip
        && let Line::Change(c) = lines[i]
    {
        open[c] = !open[c];
    }
    match toggle.map(|i| lines[i]) {
        Some(Line::Change(c)) if review.changes[c].applies() => {
            let on = review.changes[c].tick() != crate::settingsio::Tick::On;
            review.changes[c].set(on);
        }
        Some(Line::Item(c, i)) => {
            let item = &mut review.changes[c].items[i];
            item.on = !item.on;
        }
        _ => {}
    }
}

// ---- Send to devices -------------------------------------------------------------------------

/// What Send to devices' page asks.
#[derive(Debug, PartialEq, Eq)]
enum SendAsk {
    /// Remove (unpair) the paired device at this place in the list.
    Remove(usize),
    /// Pair with the device whose address and code are typed.
    Pair,
}

impl OptionsDialog {
    pub(super) fn send_to_calm(
        &mut self,
        ctx: &egui::Context,
        remote: &mdm_remote::Remote,
        edit: &mut SendToEdit,
    ) -> bool {
        let peers = remote.peers();
        let found = remote.found();
        let peer_rows: Vec<(String, String)> = peers
            .iter()
            .map(|d| {
                let host = d
                    .url
                    .trim_start_matches("https://")
                    .trim_end_matches('/')
                    .to_owned();
                (d.name.clone(), host)
            })
            .collect();
        let found_rows: Vec<(String, String)> = found
            .iter()
            .map(|f| {
                let host = f
                    .urls
                    .first()
                    .map(|u| u.trim_start_matches("https://").trim_end_matches('/'))
                    .unwrap_or_default()
                    .to_owned();
                (f.name.clone(), host)
            })
            .collect();
        let p = pal();
        let subs = &mut self.subs_calm;
        let mut asked = None;
        let out: Outcome<()> = window(
            ctx,
            "opt-send-to",
            "Send to devices",
            SEND_TO,
            false,
            p.bg,
            |ui, o| {
                let (out, ask) =
                    send_to_body(ui, o, SEND_TO, &p, edit, &peer_rows, &found_rows, subs);
                asked = ask;
                out
            },
        );
        match asked {
            Some(SendAsk::Remove(i)) => {
                if let Some(d) = peers.get(i) {
                    remote.forget_peer(&d.id);
                }
            }
            Some(SendAsk::Pair) => {
                edit.said = None;
                edit.pairing = Some(remote.pair_with(&edit.address, &edit.code, None));
            }
            None => {}
        }
        matches!(out, Outcome::Open)
    }
}

/// A list of devices (name, address) in `rc` with its column titles, or a line in its place
/// when it is empty; its events.
#[allow(clippy::too_many_arguments)]
fn device_list(
    ui: &mut Ui,
    p: &Pal,
    rc: Rect,
    rows: &[(String, String)],
    st: &mut ListState,
    id: &str,
    name: &str,
    empty: &str,
) -> sheet::ListEvents {
    calm_win::list_box(ui.painter(), p, rc);
    let head = Rect::from_min_size(rc.min, vec2(rc.width(), HEAD));
    let xs = columns(rc, &[0.5, 0.5]);
    column_titles(
        ui,
        p,
        head,
        &[crate::i18n::t("Device"), crate::i18n::t("Address")],
        &xs,
    );
    let body = Rect::from_min_max(
        pos2(rc.left() + 4.0, head.bottom() + 1.0),
        pos2(rc.right() - 4.0, rc.bottom() - 2.0),
    );
    if rows.is_empty() {
        ui.painter().text(
            body.center(),
            egui::Align2::CENTER_CENTER,
            empty,
            crate::app::calm::font(12.5),
            p.ink3,
        );
        return sheet::ListEvents::default();
    }
    sheet::list(ui, p, body, rows.len(), ROW, st, id, name, |ui, i, r, _| {
        let (dev, host) = &rows[i];
        let cy = r.center().y;
        let host = crate::i18n::ltr(host);
        sheet::line(ui, p, xs[0], cy, dev, 12.5, p.ink, xs[1] - xs[0] - 8.0);
        sheet::line(
            ui,
            p,
            xs[1],
            cy,
            &host,
            12.5,
            p.ink2,
            r.right() - 8.0 - xs[1],
        );
    })
}

/// Send to devices' page in `size` at `o`: whether it closes, and what it asks.
#[allow(clippy::too_many_arguments)]
fn send_to_body(
    ui: &mut Ui,
    o: Pos2,
    size: [f32; 2],
    p: &Pal,
    edit: &mut SendToEdit,
    peers: &[(String, String)],
    found: &[(String, String)],
    subs: &mut Subs,
) -> (Outcome<()>, Option<SendAsk>) {
    let title = crate::i18n::t("Send to devices");
    let full = calm_win::page(
        ui,
        p,
        title,
        o,
        size,
        &mut subs.merged[1],
        sheet::Tile::Icon("devices", IC_DEVICES),
        title,
        &[(crate::i18n::t("Remote"), p.ink2)],
        "opt-send-to",
    );
    let (x0, x1) = (full.left() + sheet::PAD, full.right() - sheet::PAD);
    let mut y = full.top() + sheet::HEAD_H + 4.0;
    y += calm_win::paragraph(
        ui,
        x0,
        y,
        x1,
        crate::i18n::t(
            "Send downloads to a phone or another computer with MDM on this network. On it, turn on Remote and click Pair a device, then type its code here.",
        ),
        13.0,
        p.ink2,
    );
    y += 14.0;
    let mut ask = None;

    // The devices this MDM sends to, and Remove (or Delete) under them.
    let sends_l = crate::i18n::t("Devices this MDM sends to:");
    sheet::line(ui, p, x0, y + 8.0, sends_l, 13.0, p.ink, x1 - x0);
    y += 22.0;
    let rc = Rect::from_min_max(pos2(x0, y), pos2(x1, y + HEAD + 3.0 * ROW + 4.0));
    let ev = device_list(
        ui,
        p,
        rc,
        peers,
        &mut subs.peers,
        "opt-send-to-peers",
        sends_l,
        crate::i18n::t("No devices paired yet"),
    );
    let sel = subs.peers.selected.filter(|i| *i < peers.len());
    let del_key = ev.focused && sel.is_some() && winui::take_key(ui, egui::Key::Delete);
    y = rc.bottom() + 8.0;
    let remove_l = crate::i18n::t("Remove");
    let remove = sheet::button(
        ui,
        p,
        Rect::from_min_size(
            pos2(x0, y),
            vec2(sheet::button_w(ui, remove_l), sheet::BTN_H),
        ),
        remove_l,
        Btn::Normal,
        sel.is_some(),
        Id::unique("opt-send-to-calm-remove"),
    )
    .clicked()
        || del_key;
    if remove && let Some(i) = sel {
        ask = Some(SendAsk::Remove(i));
        subs.peers.selected = None;
    }
    y += sheet::BTN_H + 16.0;

    // The network's MDMs: found, never trusted for it (a click fills the address).
    let found_l = crate::i18n::t("Found on this network:");
    sheet::line(ui, p, x0, y + 8.0, found_l, 13.0, p.ink, x1 - x0);
    y += 22.0;
    let rc = Rect::from_min_max(pos2(x0, y), pos2(x1, y + HEAD + 2.0 * ROW + 4.0));
    let before = subs.found.selected;
    device_list(
        ui,
        p,
        rc,
        found,
        &mut subs.found,
        "opt-send-to-found",
        found_l,
        "",
    );
    if subs.found.selected != before
        && let Some((_, host)) = subs.found.selected.and_then(|i| found.get(i))
    {
        edit.address = host.clone();
    }
    y = rc.bottom() + 16.0;

    // The address and the code, and Pair.
    let busy = edit.pairing.is_some();
    let addr_l = crate::i18n::t("Address:");
    let code_l = crate::i18n::t("Code:");
    let lw = sheet::label_w(ui, &[addr_l, code_l]);
    sheet::label(ui, p, x0, y + 15.0, addr_l, lw - 8.0);
    sheet::input(
        ui,
        p,
        Rect::from_min_max(pos2(x0 + lw, y), pos2(x1, y + 30.0)),
        &mut edit.address,
        !busy,
        false,
        false,
        None,
        Id::unique("opt-send-to-calm-address"),
        addr_l,
    );
    y += 38.0;
    sheet::label(ui, p, x0, y + 15.0, code_l, lw - 8.0);
    sheet::input(
        ui,
        p,
        Rect::from_min_size(pos2(x0 + lw, y), vec2(130.0, 30.0)),
        &mut edit.code,
        !busy,
        false,
        false,
        None,
        Id::unique("opt-send-to-calm-code"),
        code_l,
    );
    let digits = edit.code.chars().filter(char::is_ascii_digit).count();
    let ready = !busy && digits == 8 && !edit.address.trim().is_empty();
    let pair_l = crate::i18n::t("Pair");
    let pair = sheet::button(
        ui,
        p,
        Rect::from_min_size(
            pos2(x0 + lw + 138.0, y + 1.0),
            vec2(sheet::button_w(ui, pair_l).max(76.0), sheet::BTN_H),
        ),
        pair_l,
        Btn::Primary,
        ready,
        Id::unique("opt-send-to-calm-pair"),
    )
    .clicked()
        || (ready && winui::enter_pressed(ui));
    if pair {
        ask = Some(SendAsk::Pair);
    }
    y += 40.0;
    let line = match (&edit.said, busy) {
        (_, true) => Some((crate::i18n::t("Pairing...").to_owned(), false)),
        (Some(said), _) => Some(said.clone()),
        _ => None,
    };
    if let Some((line, bad)) = line {
        let ink = if bad { p.bad } else { p.ink2 };
        let mut x = x0;
        if bad {
            x = calm_win::fail_mark(ui.painter(), p, x0, y + 9.0);
        }
        calm_win::paragraph(ui, x, y, x1, &line, 12.5, ink);
    }

    let top = sheet::footer(ui, p, full);
    let (b, _) = sheet::buttons_right(
        ui,
        p,
        x1,
        top,
        &[(crate::i18n::t("Close"), Btn::Normal, true)],
        "opt-send-to-calm",
    );
    let out = if b[0].clicked() || winui::escape_pressed(ui) {
        Outcome::Closed
    } else {
        Outcome::Open
    };
    (out, ask)
}

// ---- aria2 RPC -------------------------------------------------------------------------------

impl OptionsDialog {
    pub(super) fn aria2_calm(&mut self, ctx: &egui::Context) -> bool {
        let p = pal();
        let out: Outcome<()> = window(
            ctx,
            "opt-aria2",
            "aria2 RPC",
            ARIA2,
            false,
            p.bg,
            |ui, o| self.aria2_body(ui, o, ARIA2, &p),
        );
        matches!(out, Outcome::Open)
    }

    /// aria2 RPC's page in `size` at `o`.
    fn aria2_body(&mut self, ui: &mut Ui, o: Pos2, size: [f32; 2], p: &Pal) -> Outcome<()> {
        let title = crate::i18n::t("aria2 RPC");
        let full = calm_win::page(
            ui,
            p,
            title,
            o,
            size,
            &mut self.subs_calm.merged[2],
            sheet::Tile::Icon("aria2", ic::BOLT),
            title,
            &[(crate::i18n::t("Remote"), p.ink2)],
            "opt-aria2",
        );
        let (x0, x1) = (full.left() + sheet::PAD, full.right() - sheet::PAD);
        let mut y = full.top() + sheet::HEAD_H + 4.0;
        y += calm_win::paragraph(
            ui,
            x0,
            y,
            x1,
            crate::i18n::t(
                "Programs made for aria2 (AriaNg, browser add-ons that send downloads to aria2, scripts) can send their downloads to MDM. Give them the address and the secret below.",
            ),
            13.0,
            p.ink2,
        );
        y += 16.0;
        sheet::check_row(
            ui,
            p,
            pos2(x0, y),
            &mut self.s.aria2_on,
            crate::i18n::t("Answer aria2 RPC calls"),
            true,
            x1,
            Id::unique("opt-aria2-calm-on"),
        );
        let on = self.s.aria2_on;
        // Turned on without a secret yet: one is made at once, to copy before OK.
        if on && self.s.aria2_token.trim().is_empty() {
            self.s.aria2_token = crate::app::aria2::new_secret();
        }
        y += 34.0;
        let port_l = crate::i18n::t("Port:");
        let secret_l = crate::i18n::t("Secret:");
        let addr_l = crate::i18n::t("Address:");
        let lw = sheet::label_w(ui, &[port_l, secret_l, addr_l]);
        let label_ink = |ui: &Ui, y: f32, t: &str| {
            sheet::line(
                ui,
                p,
                x0,
                y + 15.0,
                t,
                12.5,
                if on { p.ink3 } else { alpha_ink(p) },
                lw - 8.0,
            );
        };
        label_ink(ui, y, port_l);
        let port_rc = Rect::from_min_size(pos2(x0 + lw, y), vec2(100.0, 30.0));
        calm_win::number(
            ui,
            p,
            port_rc,
            &mut self.aria2_port,
            1024,
            65535,
            on,
            Id::unique("opt-aria2-calm-port"),
            port_l,
        );
        let step = calm_win::arrows(ui, p, port_rc, Id::unique("opt-aria2-calm-step"), on);
        if step != 0 {
            let n = self.aria2_port.trim().parse::<i64>().unwrap_or(6800) + i64::from(step);
            self.aria2_port = n.clamp(1024, 65535).to_string();
        }
        y += 42.0;
        sheet::check_row(
            ui,
            p,
            pos2(x0 + 25.0, y),
            &mut self.s.aria2_network,
            crate::i18n::t("Also from the local network (Remote's Listen on)"),
            on,
            x1,
            Id::unique("opt-aria2-calm-network"),
        );
        y += 28.0;
        sheet::check_row(
            ui,
            p,
            pos2(x0 + 25.0, y),
            &mut self.s.aria2_pages,
            crate::i18n::t("Let web pages use it (AriaNg in a browser tab)"),
            on,
            x1,
            Id::unique("opt-aria2-calm-pages"),
        );
        y += 36.0;
        label_ink(ui, y, secret_l);
        sheet::input(
            ui,
            p,
            Rect::from_min_max(pos2(x0 + lw, y), pos2(x1, y + 30.0)),
            &mut self.s.aria2_token,
            on,
            false,
            false,
            None,
            Id::unique("opt-aria2-calm-secret"),
            secret_l,
        );
        y += 38.0;
        let secret = self.aria2_secret();
        let typed = self.s.aria2_token.trim().to_owned();
        let copy_l = crate::i18n::t("Copy secret");
        let new_l = crate::i18n::t("New secret");
        let copy_rc = Rect::from_min_size(
            pos2(x0 + lw, y),
            vec2(sheet::button_w(ui, copy_l), sheet::BTN_H),
        );
        if sheet::button(
            ui,
            p,
            copy_rc,
            copy_l,
            Btn::Normal,
            on && !secret.is_empty(),
            Id::unique("opt-aria2-calm-copy"),
        )
        .clicked()
            && !secret.is_empty()
        {
            crate::copy_text(ui.ctx(), secret.clone());
        }
        if sheet::button(
            ui,
            p,
            Rect::from_min_size(
                pos2(copy_rc.right() + 8.0, y),
                vec2(sheet::button_w(ui, new_l), sheet::BTN_H),
            ),
            new_l,
            Btn::Normal,
            on,
            Id::unique("opt-aria2-calm-new"),
        )
        .clicked()
        {
            self.s.aria2_token = crate::app::aria2::new_secret();
        }
        y += sheet::BTN_H + 14.0;
        // The address programs are given: read-only, selectable to copy.
        label_ink(ui, y, addr_l);
        let mut address =
            crate::i18n::ltr(&format!("http://127.0.0.1:{}/jsonrpc", self.aria2_port()));
        sheet::input(
            ui,
            p,
            Rect::from_min_max(pos2(x0 + lw, y), pos2(x1, y + 30.0)),
            &mut address,
            true,
            false,
            false,
            None,
            Id::unique("opt-aria2-calm-address"),
            addr_l,
        );
        y += 44.0;
        let short = on && !typed.is_empty() && typed != secret;
        let (line, ok) = if short {
            (
                crate::i18n::fmt(
                    crate::i18n::t(
                        "A secret needs at least {n} characters and no spaces: the one before stays.",
                    ),
                    &[("n", &crate::app::aria2::MIN_SECRET.to_string())],
                ),
                false,
            )
        } else {
            self.aria2_state_line()
        };
        let mut x = x0;
        if !ok {
            x = calm_win::fail_mark(ui.painter(), p, x0, y + 9.0);
        }
        y += calm_win::paragraph(ui, x, y, x1, &line, 13.0, if ok { p.ink } else { p.bad });
        y += 10.0;
        calm_win::paragraph(
            ui,
            x0,
            y,
            x1,
            crate::i18n::t(
                "Every call needs the secret. Programs can add, pause and remove downloads and see the list; they never run anything on this computer.",
            ),
            12.5,
            p.ink3,
        );
        let top = sheet::footer(ui, p, full);
        let (b, _) = sheet::buttons_right(
            ui,
            p,
            x1,
            top,
            &[(crate::i18n::t("Close"), Btn::Normal, true)],
            "opt-aria2-calm",
        );
        if b[0].clicked() || winui::escape_pressed(ui) {
            Outcome::Closed
        } else {
            Outcome::Open
        }
    }
}

/// A label's ink while what it names is off.
fn alpha_ink(p: &Pal) -> egui::Color32 {
    crate::app::calm::alpha(p.ink3, 0.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `draw` in a frame `width` × `height` (twice: a window sized from its first frame).
    fn frames(width: f32, height: f32, mut draw: impl FnMut(&mut Ui)) {
        let ctx = egui::Context::default();
        for frame in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, height))),
                time: Some(frame as f64 * 0.1),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, &mut draw);
            out.textures_delta.clear();
        }
    }

    fn review() -> Review {
        let text = r#"{ "mdm_settings": 1, "settings": {
            "max_connections": 16,
            "temp_dir": "/missing/temp",
            "speed_limit_kb": 750,
            "category_dirs": [["Music", "/missing/music"], ["Video", "/home/v"]],
            "torrent_extra_trackers": ["udp://tracker.example.test:1337/announce"]
        } }"#;
        let here = crate::settingsio::Here {
            exists: |p| !p.to_string_lossy().contains("missing"),
            theme: |id| id == "classic",
        };
        crate::settingsio::review(
            &Settings::default(),
            &crate::settingsio::read(text).expect("read"),
            &here,
        )
    }

    /// Import settings lays out narrow and at its size, light and dark, its lists open and
    /// shut; Select none and Select all tick as the classic window does.
    #[test]
    fn the_calm_review_lays_out_narrow_and_wide_light_and_dark() {
        for dark in [false, true] {
            let p = crate::app::calm::pal_for(dark);
            for width in [420.0, REVIEW[0]] {
                for shut in [false, true] {
                    let mut r = review();
                    assert!(r.applied() > 0);
                    let mut open = vec![!shut; r.changes.len()];
                    let mut subs = Subs::default();
                    frames(width, REVIEW[1], |ui| {
                        let out = review_body(
                            ui,
                            Pos2::ZERO,
                            [width, REVIEW[1]],
                            &p,
                            &mut r,
                            &mut open,
                            &mut subs,
                        );
                        assert!(matches!(out, Outcome::Open));
                    });
                    let all = 0..r.changes.len();
                    r.set(all.clone(), false);
                    assert_eq!(r.ticked(), 0);
                    r.set(all, true);
                    assert!(r.ticked() > 0);
                }
            }
        }
    }

    /// Send to devices lays out narrow and at its size, light and dark, with devices and
    /// without, and with a failed pairing's line.
    #[test]
    fn the_calm_send_to_lays_out_narrow_and_wide_light_and_dark() {
        let peers = vec![("Pixel 9".to_owned(), "192.168.1.20:8463".to_owned())];
        let found = vec![(
            "Office laptop with a rather long name".to_owned(),
            "192.168.1.31:8463".to_owned(),
        )];
        for dark in [false, true] {
            let p = crate::app::calm::pal_for(dark);
            for width in [340.0, SEND_TO[0]] {
                for listed in [false, true] {
                    let mut edit = SendToEdit {
                        said: Some(("Wrong code. Tries left: 2".into(), true)),
                        ..Default::default()
                    };
                    let mut subs = Subs::default();
                    let (pr, fr): (&[_], &[_]) = if listed { (&peers, &found) } else { (&[], &[]) };
                    frames(width, SEND_TO[1], |ui| {
                        let (out, ask) = send_to_body(
                            ui,
                            Pos2::ZERO,
                            [width, SEND_TO[1]],
                            &p,
                            &mut edit,
                            pr,
                            fr,
                            &mut subs,
                        );
                        assert!(matches!(out, Outcome::Open));
                        assert_eq!(ask, None);
                    });
                }
            }
        }
    }

    /// aria2 RPC lays out narrow and at its size, light and dark, off and on (on makes a
    /// secret at once, as the classic window does).
    #[test]
    fn the_calm_aria2_lays_out_narrow_and_wide_light_and_dark() {
        for dark in [false, true] {
            let p = crate::app::calm::pal_for(dark);
            for width in [340.0, ARIA2[0]] {
                for on in [false, true] {
                    let s = Settings {
                        aria2_on: on,
                        aria2_token: String::new(),
                        ..Settings::default()
                    };
                    let mut dialog = OptionsDialog::new(&s, std::path::Path::new("."), Vec::new());
                    frames(width, ARIA2[1], |ui| {
                        let out = dialog.aria2_body(ui, Pos2::ZERO, [width, ARIA2[1]], &p);
                        assert!(matches!(out, Outcome::Open));
                    });
                    assert_eq!(dialog.s.aria2_token.is_empty(), !on);
                }
            }
        }
    }
}
