use eframe::egui::*;
use std::{path::PathBuf, sync::Arc};

pub const BG: Color32 = Color32::from_rgb(24, 23, 26);
pub const PANEL: Color32 = Color32::from_rgb(34, 32, 35);
pub const RAISED: Color32 = Color32::from_rgb(46, 43, 46);
pub const EDGE: Color32 = Color32::from_rgb(64, 59, 62);
pub const TEXT: Color32 = Color32::from_rgb(247, 242, 236);
pub const MUTED: Color32 = Color32::from_rgb(184, 174, 174);
pub const ACCENT: Color32 = Color32::from_rgb(255, 130, 42);
pub const SELECTED: Color32 = Color32::from_rgb(75, 47, 35);
pub const AMBER: Color32 = Color32::from_rgb(255, 187, 112);
pub const DARK: Color32 = Color32::from_rgb(39, 22, 13);
pub const UV: Rect = Rect {
    min: Pos2::ZERO,
    max: pos2(1., 1.),
};
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("heading".into()))
}
pub fn body(size: f32) -> FontId {
    FontId::proportional(size)
}
pub fn mono(size: f32) -> FontId {
    FontId::monospace(size)
}
pub fn glyph(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}
pub fn configure(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let fontdir = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:/Windows".into()))
        .join("Fonts");
    let regular = FontFamily::Proportional;
    for (file, key, family) in [
        ("segoeui.ttf", "ui", regular.clone()),
        (
            "seguisb.ttf",
            "semibold",
            FontFamily::Name("heading".into()),
        ),
        ("segmdl2.ttf", "symbols", FontFamily::Name("icons".into())),
    ] {
        let mut fallbacks = fonts.families[&regular].clone();
        if let Ok(bytes) = std::fs::read(fontdir.join(file)) {
            fonts
                .font_data
                .insert(key.into(), Arc::new(FontData::from_owned(bytes)));
            fallbacks.insert(0, key.into());
        }
        fonts.families.insert(family, fallbacks);
    }
    ctx.set_fonts(fonts);
    let mut style = (*ctx.style()).clone();
    style.visuals = Visuals::dark();
    style.visuals.panel_fill = PANEL;
    style.visuals.window_fill = PANEL;
    style.visuals.extreme_bg_color = BG;
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, EDGE);
    style.visuals.widgets.inactive.weak_bg_fill = RAISED;
    style.visuals.widgets.inactive.bg_fill = RAISED;
    style.visuals.selection.bg_fill = SELECTED;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    style.visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(78, 56, 46);
    style.visuals.widgets.active.weak_bg_fill = SELECTED;
    style.visuals.hyperlink_color = ACCENT;
    style.spacing.item_spacing = vec2(6., 5.);
    style.spacing.button_padding = vec2(9., 5.);
    style.spacing.interact_size = vec2(28., 27.);
    style.text_styles.insert(TextStyle::Body, body(14.));
    style.text_styles.insert(TextStyle::Button, body(13.));
    style.text_styles.insert(TextStyle::Heading, bold(21.));
    style.text_styles.insert(TextStyle::Small, body(12.));
    ctx.set_style(style);
}
pub fn frame(fill: Color32, x: i8, y: i8) -> Frame {
    Frame::new()
        .fill(fill)
        .inner_margin(Margin::symmetric(x, y))
}
pub fn txt(ui: &mut Ui, s: &str, font: FontId, color: Color32) -> Response {
    ui.label(RichText::new(s).font(font).color(color))
}
pub fn accessible(r: &Response, name: &str) {
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, r.enabled(), name));
}
#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Quiet,
    Soft,
    Selected,
    Primary,
}
pub fn button(ui: &mut Ui, code: char, label: &str, tip: &str, tone: Tone) -> Response {
    let galley = ui.painter().layout_no_wrap(label.into(), bold(13.), TEXT);
    let w = if label.is_empty() {
        29.
    } else {
        galley.size().x + 20. + if code != ' ' { 23. } else { 0. }
    };
    let (rect, r) = ui.allocate_exact_size(vec2(w, 30.), Sense::click());
    let selected = tone == Tone::Selected;
    let fill = match tone {
        Tone::Primary => {
            if r.hovered() {
                Color32::from_rgb(255, 161, 76)
            } else {
                ACCENT
            }
        }
        Tone::Selected => SELECTED,
        _ if r.hovered() => RAISED,
        Tone::Soft => RAISED,
        Tone::Quiet => Color32::TRANSPARENT,
    };
    let fg = if !ui.is_enabled() {
        Color32::from_gray(93)
    } else if tone == Tone::Primary {
        DARK
    } else if selected {
        ACCENT
    } else if label.is_empty() {
        MUTED
    } else {
        TEXT
    };
    ui.painter().rect_filled(rect, 5, fill);
    if tone == Tone::Soft || selected || r.has_focus() {
        ui.painter().rect_stroke(
            rect,
            5,
            Stroke::new(1.0_f32, if r.has_focus() { ACCENT } else { EDGE }),
            StrokeKind::Inside,
        );
    }
    if code != ' ' {
        ui.painter().text(
            if label.is_empty() {
                rect.center()
            } else {
                pos2(rect.left() + 17., rect.center().y)
            },
            Align2::CENTER_CENTER,
            code,
            glyph(14.5),
            fg,
        );
    }
    if !label.is_empty() {
        ui.painter().text(
            pos2(rect.right() - 9., rect.center().y),
            Align2::RIGHT_CENTER,
            label,
            bold(13.),
            fg,
        );
    }
    accessible(&r, if tip.is_empty() { label } else { tip });
    r.on_hover_text(tip)
}
pub fn row(ui: &mut Ui, height: f32, selected: bool, name: &str) -> (Rect, Response) {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    ui.painter().rect_filled(
        rect,
        5,
        if selected {
            SELECTED
        } else if r.hovered() {
            RAISED
        } else {
            Color32::TRANSPARENT
        },
    );
    if selected || r.has_focus() {
        ui.painter().rect_stroke(
            rect,
            5,
            Stroke::new(
                1.0_f32,
                if r.has_focus() {
                    ACCENT
                } else {
                    Color32::from_rgb(126, 69, 38)
                },
            ),
            StrokeKind::Inside,
        );
    }
    accessible(&r, name);
    (rect, r)
}
pub fn checker(p: &Painter, rect: Rect, size: f32) {
    p.rect_filled(rect, 0, Color32::from_rgb(50, 48, 52));
    let show = rect.intersect(p.clip_rect());
    if !show.is_positive() {
        return;
    }
    let start_x = ((show.left() - rect.left()) / size).floor() as i32;
    let start_y = ((show.top() - rect.top()) / size).floor() as i32;
    let end_x = ((show.right() - rect.left()) / size).ceil() as i32;
    let end_y = ((show.bottom() - rect.top()) / size).ceil() as i32;
    for y in start_y..end_y {
        for x in start_x..end_x {
            if (x + y) % 2 == 0 {
                let tile = Rect::from_min_size(
                    rect.min + vec2(x as f32 * size, y as f32 * size),
                    Vec2::splat(size),
                );
                p.rect_filled(tile.intersect(rect), 0, Color32::from_rgb(60, 56, 60));
            }
        }
    }
}
pub fn sprite(p: &Painter, id: TextureId, size: [u32; 2], rect: Rect) {
    let ratio = (rect.width() / size[0] as f32).min(rect.height() / size[1] as f32);
    let ratio = if ratio >= 1. { ratio.floor() } else { ratio };
    let dst = Rect::from_center_size(
        rect.center(),
        vec2(size[0] as f32 * ratio, size[1] as f32 * ratio),
    );
    p.image(id, dst, UV, Color32::WHITE);
}
pub fn color(hex: &str) -> Color32 {
    let [r, g, b, _] = crate::project::rgb(hex).unwrap_or([0, 0, 0, 255]);
    Color32::from_rgb(r, g, b)
}
pub fn line_title(ui: &mut Ui, label: &str) {
    txt(ui, label, bold(14.), TEXT);
}
pub fn edit_color(ui: &mut Ui, hex: &mut String, tip: &str) -> Response {
    let [r, g, b, _] = crate::project::rgb(hex).unwrap_or([0, 0, 0, 255]);
    let mut rgb = [r, g, b];
    let response = ui.color_edit_button_srgb(&mut rgb).on_hover_text(tip);
    if response.changed() {
        *hex = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
    }
    response
}
