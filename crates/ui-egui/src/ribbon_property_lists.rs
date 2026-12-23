//! Samples and choices for the active drawing in docked and floating ribbon panels.
use super::{SelectorChange, SelectorKind};
use crate::icons::{self, Icon};
use cadcraft_color::{Color, Rgb};
use cadcraft_doc::{Drawing, Layer, Lineweight};
use egui::{Align2, Rect, Ui, pos2, vec2};
use std::sync::LazyLock;

pub(super) static WEIGHTS: LazyLock<Vec<String>> = LazyLock::new(|| {
    [Lineweight::Default, Lineweight::ByBlock, Lineweight::ByLayer]
        .into_iter().chain(Lineweight::STANDARD.into_iter().map(Lineweight::Mm100)).map(Lineweight::name).collect()
});

pub(super) fn current_color(d: &Drawing) -> Color {
    d.header.get("CECOLOR_RGB").and_then(|v| v.as_i64()).and_then(|v| u32::try_from(v).ok())
        .map_or_else(|| Color::from_aci(d.header.i64("CECOLOR", 256) as i16), |rgb| Color::True(Rgb::from_u32(rgb)))
}

pub(super) fn has_sample(kind: SelectorKind) -> bool {
    matches!(kind, SelectorKind::Layer | SelectorKind::Color | SelectorKind::Linetype | SelectorKind::Weight)
}

fn layer_icons(layer: &Layer) -> [(Icon, &'static str, bool, &'static str); 3] {
    [
        (if layer.on { Icon::Bulb } else { Icon::BulbOff }, "on", layer.on, if layer.on { "Layer on" } else { "Layer off" }),
        (if layer.frozen { Icon::Snowflake } else { Icon::Sun }, "frozen", layer.frozen, if layer.frozen { "Frozen" } else { "Thawed" }),
        (if layer.locked { Icon::Lock } else { Icon::Unlock }, "locked", layer.locked, if layer.locked { "Locked" } else { "Unlocked" }),
    ]
}

fn sample_weight(d: &Drawing, name: &str) -> Lineweight {
    let value = if name.eq_ignore_ascii_case("ByLayer") {
        d.layer(&d.header.str("CLAYER", "0")).map(|l| l.lineweight)
    } else {
        name.strip_suffix(" mm").and_then(|s| s.parse::<f64>().ok()).map(|mm| Lineweight::Mm100((mm * 100.0).round() as u16))
    };
    match value {
        Some(v @ Lineweight::Mm100(_)) => v,
        _ => Lineweight::from_dxf(d.header.i64("LWDEFAULT", 25) as i16),
    }
}

pub(super) fn paint_choice(ui: &Ui, rect: Rect, kind: SelectorKind, d: &Drawing, name: &str) {
    if rect.width() <= 0.0 { return; }
    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
    let mut x = rect.left();
    if kind == SelectorKind::Layer && let Some(layer) = d.layer(name) {
        for (icon, _, _, _) in layer_icons(layer) {
            let r = Rect::from_center_size(pos2(x + 7.0, rect.center().y), vec2(14.0, 14.0));
            icons::paint(&painter, r, icon, false);
            x += 15.0;
        }
    }
    paint_value(ui, Rect::from_min_max(pos2(x, rect.top()), rect.max), kind, d, name);
}

fn paint_value(ui: &Ui, rect: Rect, kind: SelectorKind, d: &Drawing, name: &str) {
    if rect.width() <= 0.0 { return; }
    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
    let y = rect.center().y;
    let ink = ui.visuals().text_color();
    let mut x = rect.left();
    match kind {
        SelectorKind::Layer | SelectorKind::Color => {
            let color = if kind == SelectorKind::Layer { d.layer(name).map(|l| l.color) } else { Color::parse(name) };
            let color = match color {
                Some(Color::ByLayer) => d.layer(&d.header.str("CLAYER", "0")).map(|l| l.color).unwrap_or(Color::WHITE),
                Some(c) => c,
                None => Color::WHITE,
            };
            crate::layers::swatch(&painter, Rect::from_center_size(pos2(x + 7.0, y), vec2(13.0, 13.0)), color);
            x += 19.0;
        }
        SelectorKind::Linetype | SelectorKind::Weight => {
            let width = (rect.width() * 0.32).clamp(20.0, 68.0);
            let sample = Rect::from_min_size(pos2(x, y - 6.0), vec2(width, 12.0));
            if kind == SelectorKind::Linetype {
                let lt = if name.eq_ignore_ascii_case("ByLayer") {
                    d.layer(&d.header.str("CLAYER", "0")).and_then(|l| d.linetype(&l.linetype))
                } else { d.linetype(name) };
                crate::layers::lt_sample(&painter, sample, lt, ink);
            } else {
                crate::layers::lw_sample(&painter, sample, sample_weight(d, name), ink);
            }
            x += width + 6.0;
        }
        _ => {}
    }
    painter.text(pos2(x, y), Align2::LEFT_CENTER, name, crate::theme::body(), ink);
}

fn row(ui: &mut Ui, kind: SelectorKind, d: &Drawing, name: &str, current: &str, changed: &mut Option<SelectorChange>) {
    let selected = name.eq_ignore_ascii_case(current);
    let r = ui.add_sized(vec2(ui.available_width().clamp(95.0, 340.0), 21.0), egui::Button::selectable(selected, ""));
    paint_value(ui, r.rect.shrink2(vec2(4.0, 0.0)), kind, d, name);
    icons::describe_control(ui, &r, name, Some(selected), false);
    if r.on_hover_text(name).clicked() {
        *changed = Some(SelectorChange::Set(kind, name.to_owned()));
        ui.close();
    }
}

pub(super) fn menu(ui: &mut Ui, kind: SelectorKind, d: &Drawing, current: &str, changed: &mut Option<SelectorChange>) {
    ui.set_min_width(212.0);
    for name in kind.sorted_names(d) {
        ui.push_id((kind.label(), name), |ui| {
            if kind == SelectorKind::Layer && let Some(layer) = d.layer(name) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 1.0;
                    for (icon, field, value, label) in layer_icons(layer) {
                        if icons::button(ui, icon, 20.0, label, false).clicked() {
                            *changed = Some(SelectorChange::LayerState(name.to_owned(), field, !value));
                        }
                    }
                    row(ui, kind, d, name, current, changed);
                });
            } else if has_sample(kind) {
                row(ui, kind, d, name, current, changed);
            } else if ui.selectable_label(name.eq_ignore_ascii_case(current), name).clicked() {
                *changed = Some(SelectorChange::Set(kind, name.to_owned()));
                ui.close();
            }
        });
    }
    match kind {
        SelectorKind::Linetype => {
            ui.separator();
            if ui.button(crate::tl!("Add Linetypes…")).clicked() {
                *changed = Some(SelectorChange::ManageLinetypes);
                ui.close();
            }
        }
        SelectorKind::Color => {
            ui.separator();
            ui.menu_button(crate::tl!("Select Color…"), |ui| {
                let id = ui.id().with("ribbon-color-palette");
                if let Some(color) = crate::layers::color_palette(ui, id, current_color(d), true) {
                    *changed = Some(SelectorChange::Set(kind, color.name()));
                    ui.close();
                }
            });
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::apply_selector;

    #[test]
    fn linetype_priority_preserves_full_reference_names_and_real_patterns() {
        let mut d = Drawing::new_metric();
        for name in ["01$0$nested$0$Stroke", "Centre", "A|Stroke"] {
            d.linetypes.push(cadcraft_doc::Linetype::simple(name, "", &[12.0, -3.0, 0.0, -3.0]));
        }
        let names = SelectorKind::Linetype.sorted_names(&d);
        assert_eq!(&names[..3], &["ByLayer", "ByBlock", "Continuous"]);
        let index = |name| names.iter().position(|s| *s == name).unwrap();
        assert!(index("Centre") < index("01$0$nested$0$Stroke"));
        assert!(index("Centre") < index("A|Stroke"));
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let out = ctx.run_ui(Default::default(), |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(220.0, 22.0), egui::Sense::hover());
            paint_choice(ui, rect, SelectorKind::Linetype, &d, "Centre");
        });
        assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Circle(c) if c.radius < 1.0)), "dot in dash-dot sample");
    }

    #[test]
    fn color_and_weight_choices_set_the_active_document_defaults() {
        let mut app = crate::CadApp::new(cadcraft_engine::Session::new(), crate::Services::default());
        for name in ["Blue", "Color 183", "12,34,56", "ByLayer"] {
            apply_selector(&mut app, SelectorKind::Color, name);
            assert_eq!(SelectorKind::Color.current(app.session.doc().unwrap()), name);
        }
        for name in ["0.00 mm", "0.05 mm", "2.11 mm", "ByBlock", "Default", "ByLayer"] {
            apply_selector(&mut app, SelectorKind::Weight, name);
            assert_eq!(SelectorKind::Weight.current(app.session.doc().unwrap()), name);
        }
        SelectorChange::LayerState("0".into(), "locked", true).apply(&mut app);
        assert!(app.session.doc().unwrap().layer("0").unwrap().locked);
    }
}
