//! Mini mode's face in the Calm design (View → Interface → Calm): the page's colour with a
//! hairline edge, its title with its menu's ⋯ and ×, each running download as a Calm card that
//! fills as it comes in (its file's tile, its name, a thin bar, how far it is, and Pause or Resume
//! and Cancel as icon buttons), the line under them, and the button that opens the main window.
//! It is still mini mode's own window, not Calm's mini window (the main window made small): it
//! stays up while the main window is hidden in the notification area, on top unless "Stay on top"
//! is unticked, moved by its head and resized by its corner; only the drawing is Calm's.

use egui::{CornerRadius, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2, ViewportCommand, pos2};
use egui::{Ui, vec2};

use super::{Event, FOOT, HEAD, title};
use crate::app::calm::{Pal, alpha, ic, line_galley, line_galley_w, paint_file_icon, pal};
use crate::calm_sheet::{self as sheet, Btn};
use crate::model::Status;
use crate::traypanel::{self, NOTE, ROW, Row};

const IC_DOTS: &str = r#"<circle cx="6" cy="12" r="1.3" fill="currentColor"/><circle cx="12" cy="12" r="1.3" fill="currentColor"/><circle cx="18" cy="12" r="1.3" fill="currentColor"/>"#;

/// Its face at `o`, `size` big: what it was asked is added to `events`, its menu's button puts
/// where the menu opens in `menu`. Where its menu opens from the keyboard (its window's points).
pub(super) fn face(
    ui: &mut Ui,
    o: Pos2,
    size: Vec2,
    rows: &[Row],
    events: &mut Vec<Event>,
    menu: &mut Option<Pos2>,
) -> Pos2 {
    let p = pal();
    let full = Rect::from_min_size(o, size);
    let painter = ui.painter().clone();
    painter.rect_filled(full, CornerRadius::ZERO, p.bg);
    painter.rect_stroke(
        full,
        CornerRadius::ZERO,
        Stroke::new(1.0, p.line2),
        StrokeKind::Inside,
    );
    // Its head: moved by a drag on it; its title, ⋯ (its menu) and ×.
    let close = Rect::from_min_size(pos2(full.right() - 8.0 - 24.0, o.y + 4.0), vec2(24.0, 24.0));
    let dots = close.translate(vec2(-28.0, 0.0));
    let head = Rect::from_min_max(o, pos2(dots.left() - 4.0, o.y + HEAD));
    let resp = ui.interact(head, Id::unique("mini-mode-calm-head"), Sense::drag());
    if resp.drag_started() {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
    let g = line_galley_w(
        &painter,
        &[(title(), 13.0, p.ink, crate::app::calm::Weight::Medium)],
        head.width() - 14.0,
    );
    painter.galley(
        pos2(o.x + 14.0, (o.y + HEAD / 2.0 - g.size().y / 2.0).round()),
        g,
        p.ink,
    );
    let under = dots.left_bottom() - o.to_vec2();
    if sheet::icon_button(
        ui,
        &p,
        dots,
        "mini-dots",
        IC_DOTS,
        crate::i18n::t("Menu"),
        true,
        Id::unique("mini-mode-calm-menu"),
    )
    .clicked()
    {
        *menu = Some(under);
    }
    if crate::calm_form::close_x(ui, &p, close, Id::unique("mini-mode-calm-close")) {
        events.push(Event::Panel(traypanel::Event::Close));
    }

    // The downloads, as many as fit, and the line under them.
    let most = traypanel::rows_in(size.y - HEAD - FOOT, rows.len());
    let mut y = o.y + HEAD;
    for row in rows.iter().take(most) {
        let card = Rect::from_min_size(pos2(o.x + 8.0, y + 3.0), vec2(size.x - 16.0, ROW - 6.0));
        card_row(ui, &p, card, row, events);
        y += ROW;
    }
    let note = if rows.is_empty() {
        Some(crate::i18n::t("No downloads are running").to_owned())
    } else if rows.len() > most {
        Some(traypanel::more(rows.len() - most))
    } else {
        None
    };
    if let Some(note) = note {
        sheet::line(
            ui,
            &p,
            o.x + 14.0,
            y + NOTE / 2.0,
            &note,
            12.5,
            p.ink3,
            size.x - 28.0,
        );
    }

    // The main window's button at the bottom right.
    let open = crate::i18n::t("Open Mister Download Manager");
    let w = sheet::button_w(ui, open).min(size.x - 28.0);
    let rc = Rect::from_min_size(
        pos2(
            full.right() - 14.0 - w,
            full.bottom() - FOOT + (FOOT - sheet::BTN_H) / 2.0,
        ),
        vec2(w, sheet::BTN_H),
    );
    if sheet::button(
        ui,
        &p,
        rc,
        open,
        Btn::Primary,
        true,
        Id::unique("mini-mode-calm-open"),
    )
    .clicked()
    {
        events.push(Event::Panel(traypanel::Event::OpenMain));
    }
    under
}

/// One download as a card in `rc`: filled as far as it is, its file's tile and name, a thin bar,
/// how far it is, Pause (or Resume, Stop and save) and Cancel; read to screen readers as one line.
fn card_row(ui: &mut Ui, p: &Pal, rc: Rect, row: &Row, events: &mut Vec<Event>) {
    let painter = ui.painter().clone();
    let resp = ui.interact(
        rc,
        Id::unique(("mini-mode-calm-row", row.id)),
        Sense::hover(),
    );
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::ListItem,
            true,
            format!("{}, {}", row.name, row.line),
        )
    });
    let radius = CornerRadius::same(10);
    painter.rect_filled(rc, radius, p.card);
    let error = row.status == Status::Error;
    if let Some(f) = row.fraction.filter(|_| !error) {
        let fw = (rc.width() * f as f32).clamp(0.0, rc.width());
        if fw > 1.0 {
            painter.with_clip_rect(rc.shrink(0.5)).rect_filled(
                Rect::from_min_size(rc.min, vec2(fw, rc.height())),
                radius,
                p.soft,
            );
        }
    }
    painter.rect_stroke(
        rc,
        radius,
        Stroke::new(
            1.0,
            if resp.hovered() {
                alpha(p.accent, 0.35)
            } else {
                p.line
            },
        ),
        StrokeKind::Inside,
    );
    // Pause (or Resume) and Cancel at the right, as icon buttons with their words as tips.
    let (label, kind) = crate::progress::pause_button(row.status, row.live, false);
    let running = row.status == Status::Downloading;
    let (name, svg) = if row.live.is_some() {
        ("mini-stop", ic::STOP)
    } else if running || kind == crate::winui::ButtonKind::Disabled {
        ("mini-pause", ic::PAUSE)
    } else {
        ("mini-play", ic::PLAY)
    };
    let cancel_rc =
        Rect::from_center_size(pos2(rc.right() - 20.0, rc.center().y), vec2(28.0, 28.0));
    let pause_rc = cancel_rc.translate(vec2(-30.0, 0.0));
    if sheet::icon_button(
        ui,
        p,
        pause_rc,
        name,
        svg,
        crate::i18n::t(label),
        kind != crate::winui::ButtonKind::Disabled,
        Id::unique(("mini-mode-calm-pause", row.id)),
    )
    .clicked()
    {
        events.push(Event::Panel(if running {
            traypanel::Event::Pause(row.id)
        } else {
            traypanel::Event::Resume(row.id)
        }));
    }
    if sheet::icon_button(
        ui,
        p,
        cancel_rc,
        "mini-cancel",
        ic::CLOSE,
        crate::i18n::t("Cancel"),
        true,
        Id::unique(("mini-mode-calm-cancel", row.id)),
    )
    .clicked()
    {
        events.push(Event::Panel(traypanel::Event::Cancel(row.id)));
    }
    // Its file's tile, its name, the bar and how far it is.
    let tile = Rect::from_min_size(
        pos2(rc.left() + 9.0, rc.center().y - 13.0),
        vec2(22.0, 26.0),
    );
    paint_file_icon(ui, &painter, tile, &row.name);
    let tx = tile.right() + 10.0;
    let room = (pause_rc.left() - 8.0 - tx).max(10.0);
    let name_g = line_galley_w(
        &painter,
        &[(
            &crate::i18n::isolate(&row.name),
            13.0,
            p.ink,
            crate::app::calm::Weight::Medium,
        )],
        room,
    );
    painter.galley(pos2(tx, rc.top() + 7.0), name_g, p.ink);
    let bar = Rect::from_min_size(pos2(tx, rc.top() + 26.0), vec2(room, 4.0));
    painter.rect_filled(bar, CornerRadius::same(2), p.line2);
    let ink = match row.status {
        Status::Error => p.bad,
        Status::Downloading => p.accent,
        Status::Complete => p.ok,
        _ => p.warn,
    };
    if let Some(f) = row.fraction {
        let w = (bar.width() * f as f32).clamp(0.0, bar.width());
        if w > 0.5 {
            painter.rect_filled(
                Rect::from_min_size(bar.min, vec2(w.max(4.0), bar.height())),
                CornerRadius::same(2),
                ink,
            );
        }
    }
    let dot = pos2(tx + 3.0, rc.top() + 41.0);
    painter.circle_filled(dot, 3.0, ink);
    let g = line_galley(&painter, &[(&row.line, 11.5, p.ink3)], room - 10.0);
    let at = pos2(tx + 10.0, (dot.y - g.size().y / 2.0).round());
    let cut = g.elided;
    let line_rc = Rect::from_min_size(at, g.size());
    painter.galley(at, g, p.ink3);
    if cut && ui.rect_contains_pointer(line_rc) {
        crate::app::calm::tip(ui, p, line_rc, &row.line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Item;

    fn item(id: u64, status: Status, name: &str) -> Item {
        let mut i = Item::new(
            id,
            "https://x.example/big.iso".parse().unwrap(),
            std::path::PathBuf::from("dl").join(name),
            crate::model::Category::General,
        );
        (i.size, i.downloaded, i.status) = (Some(4 * 1024 * 1024), 1024 * 1024, status);
        i
    }

    /// Its Calm face lays out at its smallest and its first size, light and dark, with no
    /// download, a few, and more than fit; it asks nothing on its own.
    #[test]
    fn the_calm_face_lays_out_small_and_large_light_and_dark() {
        let items = [
            item(
                1,
                Status::Downloading,
                "a-very-long-file-name-for-a-small-window.iso",
            ),
            item(2, Status::Stopped, "b.zip"),
            item(3, Status::Error, "c.mp4"),
            item(4, Status::Downloading, "d.pdf"),
            item(5, Status::Downloading, "e.mkv"),
        ];
        for dark in [false, true] {
            crate::app::calm::test_dark(Some(dark));
            for size in [super::super::MIN, super::super::FIRST] {
                for n in [0, 2, items.len()] {
                    let rows: Vec<Row> = items[..n]
                        .iter()
                        .map(|i| traypanel::followed_by(std::slice::from_ref(i), &[], |_| true))
                        .flat_map(|r| r.into_iter())
                        .collect();
                    let ctx = egui::Context::default();
                    for frame in 0..2 {
                        let input = egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                            time: Some(frame as f64 * 0.1),
                            ..Default::default()
                        };
                        let mut events = Vec::new();
                        let mut menu = None;
                        let mut out = ctx.run_ui(input, |ui| {
                            face(ui, Pos2::ZERO, size, &rows, &mut events, &mut menu);
                        });
                        out.textures_delta.clear();
                        assert!(events.is_empty(), "{events:?}");
                        assert!(menu.is_none());
                    }
                }
            }
        }
        crate::app::calm::test_dark(None);
    }
}
