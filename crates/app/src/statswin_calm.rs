//! Statistics (#2434) in the Calm design (View → Interface → Calm). The same window, record,
//! periods, pages, Turn on, Reset statistics... and notes as the classic one; only the drawing
//! is Calm's: a header with a chart in an accent tile and the period under the title, the pages
//! as a segmented control beside the period's drop-down list, the totals as tiles, the data per
//! day as rounded bars in the accent, the lists in soft cards, and the buttons at the bottom
//! right with the note beside them.

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Color32, CornerRadius, Id, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::{ROWS, StatsWindow, category_label, files_text, speed_text};
use crate::app::calm::{Pal, bold, font, medium, pal, text_width, tip};
use crate::calm_sheet::{self as sheet, Btn};
use crate::calm_win;
use crate::dialogs::{Outcome, window};
use crate::model;
use crate::stats::{Period, Summary};
use crate::winui;

/// The window's size; taller by [`OFF_H`] while the record is off (its line with Turn on).
const W: f32 = 660.0;
const H: f32 = 600.0;
const OFF_H: f32 = 52.0;
/// A card's heading row, and a list's row.
const CARD_HEAD: f32 = 36.0;
const ROW: f32 = 24.0;
/// A tile's height (a total's label and value).
const TILE_H: f32 = 64.0;

const IC_CHART: &str =
    r#"<path d="M4 20h16"/><path d="M7 16v-5"/><path d="M12 16V7"/><path d="M17 16v-8"/>"#;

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

/// The classic window again after the Calm one: its title bar back, once.
pub(super) fn leave(ctx: &egui::Context, title: &str) {
    let os = crate::i18n::os_text(title).to_string();
    let mut was = merged(ctx, &os, None);
    if was {
        calm_win::leave(&os, &mut was);
        merged(ctx, &os, Some(false));
    }
}

/// One line of `text` in `font`, cut with "…" past `max_w`.
fn one_line(
    painter: &egui::Painter,
    text: &str,
    f: egui::FontId,
    ink: Color32,
    max_w: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::default();
    job.append(text, 0.0, TextFormat::simple(f, ink));
    job.wrap = TextWrapping {
        max_width: max_w.max(4.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    painter.layout_job(job)
}

/// A card's heading at its top left (medium), and `right` at its top right (quieter).
fn card_head(ui: &Ui, p: &Pal, rc: Rect, heading: &str, right: Option<&str>) {
    let painter = ui.painter();
    let cy = rc.top() + CARD_HEAD / 2.0 + 2.0;
    let mut room = rc.width() - 28.0;
    if let Some(r) = right {
        let w = text_width(painter, r, 12.0);
        sheet::text_right(painter, rc.right() - 14.0, cy, r, 12.0, p.ink3);
        room -= w + 12.0;
    }
    let g = one_line(painter, heading, medium(13.0), p.ink, room);
    painter.galley(
        pos2(rc.left() + 14.0, (cy - g.size().y / 2.0).round()),
        g,
        p.ink,
    );
}

/// Totals as tiles across `rc`: each its label (quiet) and its value (large).
fn tiles(ui: &Ui, p: &Pal, rc: Rect, items: &[(&str, String)], id: &str) {
    let n = items.len().max(1) as f32;
    let gap = 10.0;
    let painter = ui.painter().clone();
    // Each as wide as its label and value need, the room left shared; equal where they don't fit.
    let needs: Vec<f32> = items
        .iter()
        .map(|(label, value)| {
            let label = text_width(&painter, label.trim_end_matches([':', '：']), 12.0);
            let value = painter
                .layout_no_wrap(crate::i18n::ltr(value), bold(17.0), p.ink)
                .size()
                .x;
            label.max(value) + 28.0
        })
        .collect();
    let room = rc.width() - gap * (n - 1.0);
    let spare = room - needs.iter().sum::<f32>();
    let widths: Vec<f32> = if spare >= 0.0 {
        needs.iter().map(|w| w + spare / n).collect()
    } else {
        vec![room / n; items.len()]
    };
    let mut x = rc.left();
    for (k, (label, value)) in items.iter().enumerate() {
        let w = widths[k];
        let t = Rect::from_min_size(pos2(x, rc.top()), vec2(w, TILE_H));
        x += w + gap;
        sheet::card(&painter, p, t);
        let label = label.trim_end_matches([':', '：']);
        sheet::line(
            ui,
            p,
            t.left() + 14.0,
            t.top() + 20.0,
            label,
            12.0,
            p.ink3,
            w - 28.0,
        );
        let shown = crate::i18n::ltr(value);
        let g = one_line(&painter, &shown, bold(17.0), p.ink, w - 28.0);
        let cut = g.elided;
        let vr = Rect::from_min_size(pos2(t.left() + 14.0, t.top() + 32.0), g.size());
        painter.galley(vr.min, g, p.ink);
        if cut && ui.rect_contains_pointer(vr) {
            tip(ui, p, vr, value);
        }
        winui::readable(ui, t, (id, k), &format!("{label}: {value}"));
    }
}

/// "None yet" in a card's empty list.
fn none_yet(ui: &Ui, p: &Pal, x: f32, cy: f32, w: f32) {
    // i18n: Statistics window: an empty list
    sheet::line(ui, p, x, cy, crate::i18n::t("None yet"), 13.0, p.ink3, w);
}

/// A list's row: `name` at its left (cut, whole on hover), `cols` right-aligned at their right
/// edges (from the row's right); a hairline above every row but the first.
#[allow(clippy::too_many_arguments)]
fn row(
    ui: &Ui,
    p: &Pal,
    rc: Rect,
    first: bool,
    name: &str,
    name_w: f32,
    cols: &[(f32, &str, bool)],
    id: impl std::hash::Hash + std::fmt::Debug,
    said: &str,
) {
    let painter = ui.painter();
    if !first {
        painter.hline(
            rc.left() + 14.0..=rc.right() - 14.0,
            rc.top(),
            Stroke::new(1.0, p.line),
        );
    }
    let cy = rc.center().y;
    sheet::line(ui, p, rc.left() + 14.0, cy, name, 13.0, p.ink, name_w);
    for (from_right, text, strong) in cols {
        let ink = if *strong { p.ink } else { p.ink2 };
        sheet::text_right(
            painter,
            rc.right() - 14.0 - from_right,
            cy,
            &crate::i18n::ltr(text),
            12.5,
            ink,
        );
    }
    winui::readable(ui, rc, id, said);
}

impl StatsWindow {
    /// The Calm window; `on` is Options → General → Keep download statistics (Turn on sets
    /// it), `asking` whether Reset statistics...' question is open.
    pub(super) fn calm_show(
        &mut self,
        ctx: &egui::Context,
        on: &mut bool,
        asking: bool,
    ) -> Outcome<()> {
        let p = pal();
        let size = [W, H + if *on { 0.0 } else { OFF_H }];
        // i18n: the Statistics window's title (Downloads → Statistics...)
        let title = crate::i18n::t("Statistics");
        window(ctx, "statistics", title, size, true, p.bg, |ui, o| {
            self.calm_body(ui, o, &p, size, on, asking)
        })
    }

    fn calm_body(
        &mut self,
        ui: &mut Ui,
        o: Pos2,
        p: &Pal,
        size: [f32; 2],
        on: &mut bool,
        asking: bool,
    ) -> Outcome<()> {
        let title = crate::i18n::t("Statistics");
        let os = crate::i18n::os_text(title).to_string();
        let mut was = merged(ui.ctx(), &os, None);
        let full = calm_win::page(
            ui,
            p,
            &os,
            o,
            size,
            &mut was,
            sheet::Tile::Icon("stats-chart", IC_CHART),
            title,
            &[(crate::i18n::t(self.period.label()), p.ink2)],
            "statistics",
        );
        merged(ui.ctx(), &os, Some(was));
        let (x0, x1) = (full.left() + sheet::PAD, full.right() - sheet::PAD);
        let mut y = full.top() + sheet::HEAD_H + 4.0;

        // The pages at the left, the period at the right.
        let tabs: Vec<String> = [
            // i18n: Statistics window: the tab with the totals and the chart of data per day
            crate::i18n::mark("Summary"),
            // i18n: Statistics window: the tab with data by category, by kind of download and by site
            crate::i18n::mark("Where from"),
            // i18n: Statistics window: the tab with finished, failed and cancelled downloads, failure reasons and records
            crate::i18n::mark("Reliability"),
        ]
        .iter()
        .map(|s| crate::i18n::t(s).to_owned())
        .collect();
        let seg_rc = Rect::from_min_size(pos2(x0, y), vec2(sheet::seg_w(ui, &tabs), 30.0));
        if let Some(i) = sheet::seg(
            ui,
            p,
            seg_rc,
            &tabs,
            self.tab,
            Id::unique("stats-calm-tabs"),
        ) {
            self.tab = i;
        }
        // i18n: Statistics window: label before the period picker
        let period_l = crate::i18n::t("Period:");
        let periods: Vec<String> = Period::ALL
            .iter()
            .map(|q| crate::i18n::t(q.label()).to_owned())
            .collect();
        let at = Period::ALL
            .iter()
            .position(|q| *q == self.period)
            .unwrap_or(0);
        let sel_w = 170.0_f32.min((x1 - seg_rc.right() - 12.0).max(90.0));
        let sel_rc = Rect::from_min_size(pos2(x1 - sel_w, y), vec2(sel_w, 30.0));
        let label = period_l.trim_end_matches([':', '：']);
        let label_w = text_width(ui.painter(), label, 12.5);
        if sel_rc.left() - 10.0 - label_w > seg_rc.right() + 8.0 {
            sheet::text_right(
                ui.painter(),
                sel_rc.left() - 10.0,
                sel_rc.center().y,
                label,
                12.5,
                p.ink3,
            );
        }
        y += 30.0 + 12.0;

        // The record off: said in a card, with Turn on.
        if !*on {
            let card = Rect::from_min_max(pos2(x0, y), pos2(x1, y + OFF_H - 12.0));
            sheet::card(ui.painter(), p, card);
            // i18n: Statistics window: a button: turns the statistics record back on (Options → General → Keep download statistics)
            let turn_on = crate::i18n::t(crate::i18n::mark("Turn on"));
            let bw = sheet::button_w(ui, turn_on).max(76.0);
            let brc = Rect::from_min_size(
                pos2(
                    card.right() - 6.0 - bw,
                    card.center().y - sheet::BTN_H / 2.0,
                ),
                vec2(bw, sheet::BTN_H),
            );
            // i18n: Statistics window, at the right of the period: the statistics record is turned off (Options → General → Keep download statistics), so downloads that end now aren't counted
            let off = crate::i18n::t("Statistics are off: new downloads aren't counted.");
            let x = calm_win::fail_mark(ui.painter(), p, card.left() + 12.0, card.center().y);
            sheet::line(
                ui,
                p,
                x,
                card.center().y,
                off,
                13.0,
                p.ink,
                brc.left() - 10.0 - x,
            );
            if sheet::button(
                ui,
                p,
                brc,
                turn_on,
                Btn::Normal,
                true,
                Id::unique("stats-calm-on"),
            )
            .clicked()
            {
                *on = true;
            }
            y = card.bottom() + 12.0;
        }

        // The page.
        let state = self.loaded.lock().unwrap().clone();
        let reset = state.as_ref().and_then(|r| r.reset.clone());
        let mut any = false;
        let mut bottom = full.bottom() - sheet::FOOT_H - 14.0;
        match state.map(|r| r.record) {
            None => {
                let c = pos2((x0 + x1) / 2.0, (y + bottom) / 2.0 - 12.0);
                sheet::spinner(ui, p, c, 11.0);
                // i18n: Statistics window: while the record is being read
                let text = crate::i18n::t("Reading the statistics...");
                let w = text_width(ui.painter(), text, 13.0);
                sheet::line(
                    ui,
                    p,
                    c.x - w / 2.0,
                    c.y + 30.0,
                    text,
                    13.0,
                    p.ink3,
                    x1 - x0,
                );
            }
            Some(Err(e)) => {
                let text = crate::i18n::fmt(
                    // i18n: Statistics window: the record couldn't be read; {error} is the system's reason
                    crate::i18n::t("The statistics couldn't be read: {error}"),
                    &[("error", &e)],
                );
                let x = calm_win::fail_mark(ui.painter(), p, x0, y + 10.0);
                let g = ui.painter().layout(text, font(13.0), p.ink, x1 - x);
                ui.painter().galley(pos2(x, y), g, p.ink);
            }
            Some(Ok(record)) => {
                any = !record.entries.is_empty() || record.skipped > 0;
                if self.summary.as_ref().is_none_or(|(q, _)| *q != self.period) {
                    let now = crate::clock::now();
                    self.summary =
                        Some((self.period, Summary::of(&record.entries, self.period, &now)));
                }
                if record.skipped > 0 {
                    let text = crate::i18n::fmt(
                        // i18n: Statistics window: lines of the record that couldn't be read (cut short, edited); {n} is how many
                        crate::i18n::t(
                            "{n} lines of the record couldn't be read and are left out.",
                        ),
                        &[("n", &crate::i18n::integer(record.skipped as u64))],
                    );
                    sheet::line(ui, p, x0, bottom - 8.0, &text, 12.5, p.ink3, x1 - x0);
                    bottom -= 24.0;
                }
                let page = Rect::from_min_max(pos2(x0, y), pos2(x1, bottom));
                if let Some((_, s)) = &self.summary {
                    match self.tab {
                        0 => summary_page(ui, p, page, s, self.period),
                        1 => sources_page(ui, p, page, s),
                        _ => reliability_page(ui, p, page, s),
                    }
                }
            }
        }

        // The period's list over the page (drawn after it).
        if let Some(i) = calm_win::select(
            ui,
            p,
            sel_rc,
            Id::unique("stats-calm-period"),
            &periods,
            at,
            true,
            label,
        ) {
            self.period = Period::ALL[i];
        }

        // The foot: Close and Reset statistics... at the right, the note at the left.
        let top = sheet::footer(ui, p, full);
        let can_reset = any && !asking;
        let (b, left) = sheet::buttons_right(
            ui,
            p,
            x1,
            top,
            &[
                (crate::i18n::t("Close"), Btn::Primary, true),
                (
                    // i18n: Statistics window: a button: deletes the statistics record, after a question
                    crate::i18n::t(crate::i18n::mark("Reset statistics...")),
                    Btn::Normal,
                    can_reset,
                ),
            ],
            "stats-calm",
        );
        let note = match &reset {
            // i18n: Statistics window: a note at its foot after Reset statistics...: the record was emptied
            Some(Ok(())) => crate::i18n::t("The statistics were reset.").to_owned(),
            Some(Err(e)) => crate::i18n::fmt(
                // i18n: Statistics window: a note at its foot: Reset statistics... failed; {error} is the system's reason
                crate::i18n::t("The statistics couldn't be reset: {error}"),
                &[("error", e)],
            ),
            // i18n: Statistics window: a note at its foot: the statistics are kept and shown on this computer only
            None => crate::i18n::t("Kept on this computer only.").to_owned(),
        };
        let ink = if matches!(reset, Some(Err(_))) {
            p.bad
        } else {
            p.ink3
        };
        sheet::line(
            ui,
            p,
            x0,
            top + sheet::BTN_H / 2.0,
            &note,
            12.5,
            ink,
            left - x0 - 4.0,
        );
        if b[1].clicked() && can_reset {
            self.ask_reset();
        }
        let list_open = calm_win::list_open(ui.ctx());
        if b[0].clicked() || (!asking && !list_open && winui::escape_pressed(ui)) {
            Outcome::Closed
        } else {
            Outcome::Open
        }
    }
}

/// Summary: the totals as tiles, and the data per day (per month for a year or all time) as
/// bars in a card.
fn summary_page(ui: &mut Ui, p: &Pal, page: Rect, s: &Summary, period: Period) {
    let items = [
        // i18n: Statistics window, Summary: the data in the downloads finished in the period
        (crate::i18n::t("Data downloaded:"), model::size(s.bytes)),
        // i18n: Statistics window, Summary: how many downloads finished in the period
        (
            crate::i18n::t("Files finished:"),
            crate::i18n::integer(s.files),
        ),
        // i18n: Statistics window, Summary: the time downloads were receiving data (paused, queued or waiting doesn't count)
        (
            crate::i18n::t("Time spent downloading:"),
            model::time(s.active_ms as f64 / 1000.0),
        ),
        // i18n: Statistics window, Summary: the data over the time spent downloading
        (crate::i18n::t("Average speed:"), speed_text(s.speed)),
    ];
    tiles(
        ui,
        p,
        Rect::from_min_size(page.min, vec2(page.width(), TILE_H)),
        &items,
        "stats-calm-total",
    );
    let card = Rect::from_min_max(pos2(page.left(), page.top() + TILE_H + 12.0), page.max);
    sheet::card(ui.painter(), p, card);
    let chart_title = if period.by_month() {
        // i18n: Statistics window, Summary: the chart's title: data finished each month
        crate::i18n::t("Data per month")
    } else {
        // i18n: Statistics window, Summary: the chart's title: data finished each day
        crate::i18n::t("Data per day")
    };
    let values: Vec<u64> = s.over_time.iter().map(|d| d.1).collect();
    let when: Vec<String> = s
        .over_time
        .iter()
        .map(|(d, _)| {
            if period.by_month() {
                d.format("%Y-%m").to_string()
            } else {
                crate::regional::short_date(*d)
            }
        })
        .collect();
    let most = values.iter().copied().max().unwrap_or(0);
    let top = (most > 0).then(|| {
        crate::i18n::fmt(
            // i18n: Statistics window, Summary: beside the chart: its tallest bar's data; {size} is e.g. 1.2 GB
            crate::i18n::t("Most: {size}"),
            &[("size", &crate::i18n::ltr(&model::size(most)))],
        )
    });
    card_head(ui, p, card, chart_title, top.as_deref());
    let area = Rect::from_min_max(
        pos2(card.left() + 16.0, card.top() + CARD_HEAD + 6.0),
        pos2(card.right() - 16.0, card.bottom() - 34.0),
    );
    bars(ui, p, area, &values, &when);
    if let (Some(first), Some(last)) = (when.first(), when.last()) {
        let painter = ui.painter();
        let cy = card.bottom() - 17.0;
        sheet::line(
            ui,
            p,
            area.left(),
            cy,
            &crate::i18n::ltr(first),
            12.0,
            p.ink3,
            area.width() / 2.0,
        );
        if when.len() > 1 {
            sheet::text_right(
                painter,
                area.right(),
                cy,
                &crate::i18n::ltr(last),
                12.0,
                p.ink3,
            );
        }
    }
    if s.files == 0 && s.failed == 0 && s.cancelled == 0 {
        // i18n: Statistics window: nothing recorded in the period
        let text = crate::i18n::t(
            "Nothing recorded in this period yet. Downloads count here once they finish, fail or are removed before finishing.",
        );
        let painter = ui.painter();
        let w = (area.width() - 40.0).min(420.0);
        let mut job = LayoutJob::simple(text.to_owned(), font(13.0), p.ink3, w);
        job.halign = egui::Align::Center;
        let g = painter.layout_job(job);
        let at = pos2(area.center().x, area.center().y - g.size().y / 2.0);
        painter.galley(at, g, p.ink3);
    }
}

/// The bars of `values` across `area`, in the accent with rounded tops; the one under the
/// pointer lit, with its day and data in a tip.
fn bars(ui: &Ui, p: &Pal, area: Rect, values: &[u64], when: &[String]) {
    let painter = ui.painter();
    painter.hline(
        area.left()..=area.right(),
        area.bottom() - 0.5,
        Stroke::new(1.0, p.line2),
    );
    let most = values.iter().copied().max().unwrap_or(0).max(1) as f32;
    let n = values.len().max(1) as f32;
    let step = area.width() / n;
    let gap = if step >= 6.0 {
        (step / 3.5).floor().max(1.0)
    } else {
        0.0
    };
    let bar_w = (step - gap).clamp(1.0, 28.0);
    let mut said = Vec::with_capacity(values.len());
    for (k, v) in values.iter().enumerate() {
        let cx = area.left() + step * (k as f32 + 0.5);
        let column = Rect::from_min_max(
            pos2(area.left() + step * k as f32, area.top()),
            pos2(area.left() + step * (k + 1) as f32, area.bottom()),
        );
        let text = format!(
            "{}: {}",
            crate::i18n::ltr(when.get(k).map_or("", String::as_str)),
            crate::i18n::ltr(&model::size(*v))
        );
        let hot = ui.rect_contains_pointer(column);
        if *v > 0 {
            let h = ((area.height() - 2.0) * (*v as f32 / most)).max(2.0);
            let bar = Rect::from_min_max(
                pos2(
                    (cx - bar_w / 2.0).round(),
                    (area.bottom() - 1.0 - h).round(),
                ),
                pos2(
                    (cx + bar_w / 2.0)
                        .round()
                        .max((cx - bar_w / 2.0).round() + 1.0),
                    area.bottom() - 1.0,
                ),
            );
            let r = (bar_w / 2.0).min(4.0) as u8;
            painter.rect_filled(
                bar,
                CornerRadius {
                    nw: r,
                    ne: r,
                    sw: 0,
                    se: 0,
                },
                if hot { p.accent_text } else { p.accent },
            );
        }
        if hot {
            tip(ui, p, column, &text);
        }
        said.push(text);
    }
    winui::readable(ui, area, "stats-calm-chart", &said.join(", "));
}

/// Where from: data and files by category and by kind of download, side by side, and the top
/// sites with their average speed under them.
fn sources_page(ui: &mut Ui, p: &Pal, page: Rect, s: &Summary) {
    let lists_h = CARD_HEAD + ROWS as f32 * ROW + 10.0;
    let half = (page.width() - 12.0) / 2.0;
    let cats: Vec<(String, u64, u64)> = s
        .categories
        .iter()
        .take(ROWS)
        .map(|(key, b, n)| (category_label(key), *b, *n))
        .collect();
    let kinds: Vec<(String, u64, u64)> = s
        .kinds
        .iter()
        .map(|(k, b, n)| (k.label().to_owned(), *b, *n))
        .collect();
    for (k, (heading, list, id)) in [
        // i18n: Statistics window, Where from: the list of categories (Video, Music...) with their data and files
        (crate::i18n::t("By category"), &cats, "stats-calm-cat"),
        // i18n: Statistics window, Where from: the list of kinds of download (files, videos, torrents...) with their data and files
        (crate::i18n::t("By kind"), &kinds, "stats-calm-kind"),
    ]
    .into_iter()
    .enumerate()
    {
        let card = Rect::from_min_size(
            pos2(page.left() + k as f32 * (half + 12.0), page.top()),
            vec2(half, lists_h),
        );
        sheet::card(ui.painter(), p, card);
        card_head(ui, p, card, heading, None);
        let mut y = card.top() + CARD_HEAD;
        if list.is_empty() {
            none_yet(
                ui,
                p,
                card.left() + 14.0,
                y + ROW / 2.0,
                card.width() - 28.0,
            );
        }
        for (i, (name, bytes, files)) in list.iter().take(ROWS).enumerate() {
            let size = model::size(*bytes);
            let files = files_text(*files);
            let rc = Rect::from_min_size(pos2(card.left(), y), vec2(card.width(), ROW));
            row(
                ui,
                p,
                rc,
                i == 0,
                name,
                card.width() - 28.0 - 150.0,
                &[(70.0, &size, true), (0.0, &files, false)],
                (id, i),
                &format!("{name}: {size}, {files}"),
            );
            y += ROW;
        }
    }
    // i18n: Statistics window, Where from: the sites MDM downloaded the most data from (host names only)
    let sites_h = CARD_HEAD + 5.0 * ROW + 10.0;
    let card = Rect::from_min_size(
        pos2(page.left(), page.top() + lists_h + 12.0),
        vec2(
            page.width(),
            sites_h
                .min(page.bottom() - page.top() - lists_h - 12.0)
                .max(CARD_HEAD + ROW),
        ),
    );
    sheet::card(ui.painter(), p, card);
    // i18n: Statistics window, Where from: the column of a site's average speed
    let speed_head = crate::i18n::t("Average speed");
    card_head(ui, p, card, crate::i18n::t("Top sites"), Some(speed_head));
    let mut y = card.top() + CARD_HEAD;
    if s.sites.is_empty() {
        none_yet(
            ui,
            p,
            card.left() + 14.0,
            y + ROW / 2.0,
            card.width() - 28.0,
        );
    }
    for (k, site) in s.sites.iter().enumerate() {
        let size = model::size(site.bytes);
        let files = files_text(site.files);
        let speed = speed_text(site.speed);
        let rc = Rect::from_min_size(pos2(card.left(), y), vec2(card.width(), ROW));
        row(
            ui,
            p,
            rc,
            k == 0,
            &crate::i18n::ltr(&site.host),
            card.width() - 28.0 - 330.0,
            &[
                (220.0, &size, true),
                (120.0, &files, false),
                (0.0, &speed, false),
            ],
            ("stats-calm-site", k),
            &format!("{}: {size}, {files}, {speed}", site.host),
        );
        y += ROW;
    }
}

/// Reliability: finished, failed and removed with their shares as tiles, then the most common
/// failure reasons and the records in cards.
fn reliability_page(ui: &mut Ui, p: &Pal, page: Rect, s: &Summary) {
    let total = s.files + s.failed + s.cancelled;
    let share = |n: u64| {
        if total == 0 {
            String::new()
        } else {
            format!(" ({})", crate::i18n::percent(n as f64 / total as f64, 0))
        }
    };
    let items = [
        // i18n: Statistics window, Reliability: downloads that finished in the period
        (
            crate::i18n::t("Finished:"),
            format!("{}{}", crate::i18n::integer(s.files), share(s.files)),
        ),
        // i18n: Statistics window, Reliability: downloads that failed in the period (each failure counts)
        (
            crate::i18n::t("Failed:"),
            format!("{}{}", crate::i18n::integer(s.failed), share(s.failed)),
        ),
        // i18n: Statistics window, Reliability: downloads removed from the list before they finished, in the period
        (
            crate::i18n::t("Removed before finishing:"),
            format!(
                "{}{}",
                crate::i18n::integer(s.cancelled),
                share(s.cancelled)
            ),
        ),
    ];
    tiles(
        ui,
        p,
        Rect::from_min_size(page.min, vec2(page.width(), TILE_H)),
        &items,
        "stats-calm-shares",
    );
    let card_h = CARD_HEAD + 3.0 * ROW + 10.0;
    let card = Rect::from_min_size(
        pos2(page.left(), page.top() + TILE_H + 12.0),
        vec2(page.width(), card_h),
    );
    sheet::card(ui.painter(), p, card);
    // i18n: Statistics window, Reliability: the reasons downloads failed most often in the period
    card_head(
        ui,
        p,
        card,
        crate::i18n::t("Most common failure reasons"),
        None,
    );
    let mut y = card.top() + CARD_HEAD;
    if s.reasons.is_empty() {
        none_yet(
            ui,
            p,
            card.left() + 14.0,
            y + ROW / 2.0,
            card.width() - 28.0,
        );
    }
    for (k, (key, n)) in s.reasons.iter().enumerate() {
        let reason = crate::stats::reason_text(key);
        let count = crate::i18n::integer(*n);
        let rc = Rect::from_min_size(pos2(card.left(), y), vec2(card.width(), ROW));
        row(
            ui,
            p,
            rc,
            k == 0,
            &reason,
            card.width() - 28.0 - 80.0,
            &[(0.0, &count, true)],
            ("stats-calm-reason", k),
            &format!("{reason}: {count}"),
        );
        y += ROW;
    }
    let card = Rect::from_min_size(
        pos2(page.left(), card.bottom() + 12.0),
        vec2(page.width(), card_h),
    );
    sheet::card(ui.painter(), p, card);
    // i18n: Statistics window, Reliability: the period's records (largest file, fastest download, busiest day)
    card_head(ui, p, card, crate::i18n::t("Records"), None);
    let none = crate::i18n::t("None yet").to_owned();
    let records = [
        // i18n: Statistics window, Reliability → Records: the largest file finished
        (
            crate::i18n::t("Largest file:"),
            s.largest.map_or_else(|| none.clone(), model::size),
        ),
        // i18n: Statistics window, Reliability → Records: the highest average speed of one download
        (
            crate::i18n::t("Fastest download:"),
            s.fastest.map_or_else(|| none.clone(), model::rate),
        ),
        // i18n: Statistics window, Reliability → Records: the day with the most data finished
        (
            crate::i18n::t("Busiest day:"),
            s.busiest.map_or(none.clone(), |(d, b)| {
                format!("{}, {}", crate::regional::short_date(d), model::size(b))
            }),
        ),
    ];
    let mut y = card.top() + CARD_HEAD;
    for (k, (label, value)) in records.iter().enumerate() {
        let label = label.trim_end_matches([':', '：']);
        let rc = Rect::from_min_size(pos2(card.left(), y), vec2(card.width(), ROW));
        let value_w = text_width(ui.painter(), &crate::i18n::ltr(value), 12.5);
        row(
            ui,
            p,
            rc,
            k == 0,
            label,
            card.width() - 28.0 - value_w - 16.0,
            &[(0.0, value, true)],
            ("stats-calm-record", k),
            &format!("{label}: {value}"),
        );
        y += ROW;
    }
    // The page's room under the cards stays empty: hover there says nothing.
    let _ = ui.interact(Rect::NOTHING, Id::NULL, Sense::hover());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// The Calm window laid out on each page, with the record on and off, read and not yet, in
    /// a narrow and a normal window, light and dark, without a panic.
    #[test]
    fn the_calm_statistics_lay_out() {
        let ctx = egui::Context::default();
        crate::theme::language_fonts(&ctx);
        let now = chrono::Utc::now().timestamp();
        let entry = |at: i64, outcome: crate::stats::Outcome, bytes: u64| crate::stats::Entry {
            at,
            outcome,
            bytes,
            active_ms: Some(4000),
            host: "files.example.org".into(),
            category: "video".into(),
            kind: crate::stats::Kind::File,
            reason: (outcome == crate::stats::Outcome::Failed).then(|| "network".to_owned()),
        };
        let record = crate::stats::Record {
            entries: vec![
                entry(now, crate::stats::Outcome::Finished, 5_000_000),
                entry(now - 86_400, crate::stats::Outcome::Finished, 120_000_000),
                entry(now - 3 * 86_400, crate::stats::Outcome::Failed, 0),
            ],
            skipped: 2,
        };
        for dark in [false, true] {
            crate::app::calm::test_dark(Some(dark));
            for size in [egui::vec2(320.0, 300.0), egui::vec2(1200.0, 800.0)] {
                for (tab, read, mut on) in [
                    (0, false, true),
                    (0, true, false),
                    (1, true, true),
                    (2, true, true),
                ] {
                    let mut w = StatsWindow {
                        period: Period::Month,
                        tab,
                        loaded: Arc::new(Mutex::new(read.then(|| super::super::Read {
                            record: Ok(record.clone()),
                            reset: None,
                        }))),
                        summary: None,
                        asking: None,
                    };
                    for k in 0..3 {
                        let mut out = ctx.run_ui(
                            egui::RawInput {
                                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                                time: Some(f64::from(k) * 0.1),
                                ..Default::default()
                            },
                            |ui| {
                                let size = [W, H + if on { 0.0 } else { OFF_H }];
                                let out = w.calm_body(ui, Pos2::ZERO, &pal(), size, &mut on, false);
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
