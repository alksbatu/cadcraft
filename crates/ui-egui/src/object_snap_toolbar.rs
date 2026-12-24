//! AKSCad Object Snap toolbar. Uses the same one-point override path as
//! Shift+right-click. No button starts a command or writes OSMODE.
use crate::{CadApp, theme::Tokens};
use cadcraft_engine::{pointmod, snap::mode};
use egui::{Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Dock {
    Left, #[default] Right, Top, Bottom, Floating, Hidden,
}

pub(super) const BUTTONS: &[(u32, &str)] = &[
    (mode::END, "_endp"), (mode::MID, "_mid"), (mode::INT, "_int"),
    (mode::APP, "_app"), (mode::EXT, "_ext"), (mode::CEN, "_cen"),
    (mode::GCEN, "_gcen"), (mode::QUA, "_qua"), (mode::TAN, "_tan"),
    (mode::PER, "_per"), (mode::PAR, "_par"), (mode::NOD, "_nod"),
    (mode::INS, "_ins"), (mode::NEA, "_nea"), (0, "_non"),
];

pub(super) fn menu(ui: &mut Ui, dock: &mut Dock) {
    for (position, label) in [(Dock::Left,"Left"), (Dock::Right,"Right"), (Dock::Top,"Top"),
                              (Dock::Bottom,"Bottom"), (Dock::Floating,"Float"), (Dock::Hidden,"Hide")] {
        if ui.selectable_label(*dock == position, label).clicked() {
            *dock = position;
            ui.close();
        }
    }
}

pub(super) fn ready(app: &CadApp) -> bool {
    !app.ui.start_tab && !app.shows_modal() && app.cmd.buffer.is_empty()
        && !app.ui.native_workspaces.editor_open && !app.ui.native_workspaces.ribbon.editor_open
        && app.ui.dialog.is_none() && app.pending_pick.is_none()
        && app.session.current_prompt().is_some_and(|p| pointmod::accepts(&p))
}

pub(super) fn choose(app: &mut CadApp, id: &str) {
    if ready(app) && BUTTONS.iter().any(|&(_, word)| id == word) {
        crate::context_menu::choose_snap(app, id);
    }
}

// Draw the geometrical snap markers directly at the current display scale.
pub(super) fn symbol(ui: &Ui, r: Rect, m: u32, enabled: bool, active: bool, t: Tokens) {
    let pen = ui.painter();
    let c = r.center();
    let at = |x, y| c + vec2(x, y);
    let base = Stroke::new(1.55, if enabled { t.icon } else { t.text_faint });
    let hi = Stroke::new(1.8, if !enabled { t.text_faint } else if active { t.snap } else { t.icon_accent });
    let line = |a,b,stroke| { pen.line_segment([a,b],stroke); };
    let square = |p,w,stroke| { pen.rect_stroke(Rect::from_center_size(p,vec2(w,w)),0.0,stroke,StrokeKind::Middle); };
    let circle = |p,r,stroke| { pen.circle_stroke(p,r,stroke); };
    let closed = |pts| { pen.add(egui::Shape::closed_line(pts,hi)); };
    match m {
        mode::END => { line(at(-8.,7.),at(4.,-4.),base); square(at(4.,-4.),8.,hi); }
        mode::MID => { line(at(-10.,4.),at(10.,4.),base); closed(vec![at(-7.,4.),at(0.,-7.),at(7.,4.)]); }
        mode::INT | mode::APP | mode::NOD => {
            line(at(-7.,-7.),at(7.,7.),base); line(at(-7.,7.),at(7.,-7.),hi);
            if m == mode::APP { square(c, 11.,hi); }
            if m == mode::NOD { circle(c, 5.,hi); }
        }
        mode::EXT => {
            line(at(-9.,7.),c,base);
            for x in [1.,5.] { line(at(x,-x),at(x+2.,-x-2.),hi); }
            square(c,4.,hi);
        }
        mode::CEN | mode::GCEN => {
            if m == mode::CEN { circle(c,8.,base); }
            else { closed(vec![at(-8.,-5.),at(2.,-8.),at(9.,0.),at(3.,8.),at(-8.,5.)]); }
            line(at(-4.,0.),at(4.,0.),hi); line(at(0.,-4.),at(0.,4.),hi);
        }
        mode::QUA => {
            circle(at(0.,2.),7.,base);
            closed(vec![at(0.,-9.),at(4.,-5.),at(0.,-1.),at(-4.,-5.)]);
        }
        mode::TAN => {
            circle(at(0.,2.),7.,base); line(at(-10.,-5.),at(10.,-5.),hi);
            pen.circle_filled(at(0.,-5.),2.1,hi.color);
        }
        mode::PER => {
            line(at(-7.,-8.),at(-7.,7.),base); line(at(-7.,7.),at(9.,7.),base);
            line(at(-7.,0.),c,hi); line(c,at(0.,7.),hi);
        }
        mode::PAR => { for y in [-4.,4.] { line(at(-8.,y+5.),at(8.,y-5.),hi); } }
        mode::INS => { closed(vec![at(-7.,-7.),at(0.,-7.),c,at(7.,0.),at(7.,7.),at(-7.,7.)]); }
        mode::NEA => { closed(vec![at(-7.,-7.),at(7.,-7.),at(-7.,7.),at(7.,7.)]); }
        _ => { circle(c,8.,base); line(at(-6.,6.),at(6.,-6.),hi); }
    }
}

fn landing(screen: Rect, point: egui::Pos2) -> Dock {
    if point.x <= screen.left()+48.0 { Dock::Left }
    else if point.x >= screen.right()-48.0 { Dock::Right }
    else if point.y <= screen.top()+90.0 { Dock::Top }
    else if point.y >= screen.bottom()-85.0 { Dock::Bottom }
    else { Dock::Floating }
}

fn row(ui: &mut Ui, app: &mut CadApp, vertical: bool) {
    ui.spacing_mut().item_spacing = vec2(1.,1.);
    let t = Tokens::get();
    let handle = if vertical { vec2(28.,16.) } else { vec2(16.,28.) };
    let (rect, drag) = ui.allocate_exact_size(handle, Sense::drag());
    for i in -1..=1 {
        let x = i as f32 * 4.;
        let delta = if vertical { vec2(x,0.) } else { vec2(0.,x) };
        ui.painter().circle_filled(rect.center()+delta,1.4,t.icon);
    }
    let drag = drag.on_hover_cursor(egui::CursorIcon::Grab).on_hover_text("Object Snap · drag to dock or float");
    if (drag.dragged() || drag.drag_stopped()) && let Some(at) = ui.ctx().pointer_interact_pos() {
        let screen = ui.ctx().content_rect();
        if screen.contains(at) {
            let place = landing(screen,at);
            if drag.drag_stopped() {
                app.ui.native_workspaces.snaps = place;
                if place == Dock::Floating {
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("aks-snap-origin"),at-vec2(20.,42.)));
                }
                ui.ctx().request_repaint();
            } else {
                let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip,drag.id));
                let tip = pos2(at.x.max(screen.left()+70.).min(screen.right()-70.), (at.y-26.).max(screen.top()+16.));
                painter.rect_filled(Rect::from_center_size(tip,vec2(135.,26.)),4.,t.chrome_dark);
                painter.text(tip,egui::Align2::CENTER_CENTER,format!("Snap · {place:?}"),egui::FontId::proportional(13.),t.text);
            }
        }
    }
    ui.menu_button("▾", |ui| menu(ui,&mut app.ui.native_workspaces.snaps))
        .response.on_hover_text("Object Snap toolbar");
    let enabled = ready(app);
    let current = app.session.snap_override();
    for &(m, id) in BUTTONS {
        let size = if vertical { vec2(30.,30.) } else { vec2(37.,39.) };
        let (r, response) = ui.allocate_exact_size(size,Sense::click());
        let active = current == Some(m);
        if active || (response.hovered() && enabled) {
            ui.painter().rect_filled(r,3.,if active { t.select_bg } else { t.control_hover });
        }
        let marker = if vertical { r } else {
            Rect::from_center_size(pos2(r.center().x,r.top()+12.),vec2(24.,24.))
        };
        symbol(ui,marker,m,enabled,active,t);
        let name = pointmod::snap_name(m);
        let key = if m == mode::END { "END".to_owned() } else { id.trim_start_matches('_').to_ascii_uppercase() };
        if !vertical {
            ui.painter().text(pos2(r.center().x,r.bottom()-8.),egui::Align2::CENTER_CENTER,
                &key,egui::FontId::proportional(10.5),if enabled {t.text} else {t.text_dim});
        }
        if active {
            ui.painter().rect_stroke(r,3.,Stroke::new(1.5,t.snap),StrokeKind::Inside);
        }
        crate::icons::describe_control(ui,&response,name,Some(active),false);
        let hint = match (enabled,m) {
            (false,_) => "Available when a command asks for a point",
            (_,mode::TAN) => "Pick the side of a circle or arc for the next tangent point.",
            (_,mode::PER) => "Snap the next segment at a right angle to the chosen object.",
            (_,mode::NEA) => "Use the closest point on the object for the next pick.",
            (_,mode::APP) => "Pick where two objects appear to cross in this view.",
            (_,0) => "Ignore running snaps for the next pick only.",
            _ => "Next point only",
        };
        if response.on_hover_text(format!("{name} ({key})\n{hint}")).clicked() && enabled {
            choose(app,id);
        }
    }
}

pub(super) fn docked(app: &mut CadApp, ui: &mut Ui) {
    let dock = app.ui.native_workspaces.snaps;
    let id = "aks-object-snaps";
    let panel = match dock {
        Dock::Left => egui::Panel::left(id),
        Dock::Right => egui::Panel::right(id),
        Dock::Top => egui::Panel::top(id),
        Dock::Bottom => egui::Panel::bottom(id),
        _ => return,
    };
    panel.exact_size(if matches!(dock, Dock::Left | Dock::Right) { 36. } else { 44. }).resizable(false).frame(egui::Frame::NONE.fill(Tokens::get().chrome))
        .show(ui,|ui| {
            if matches!(dock,Dock::Left|Dock::Right) {
                egui::ScrollArea::vertical().show(ui,|ui| ui.vertical_centered(|ui| row(ui,app,true)));
            } else {
                egui::ScrollArea::horizontal().show(ui,|ui| ui.horizontal(|ui| row(ui,app,false)));
            }
        });
}

pub(super) fn floating(app: &mut CadApp, ctx: &egui::Context) {
    if app.ui.native_workspaces.snaps != Dock::Floating { return; }
    let mut open = true;
    let mut w = egui::Window::new("Object Snap").id(egui::Id::new("aks-floating-snaps"));
    let key = egui::Id::new("aks-snap-origin");
    if let Some(pos) = ctx.data_mut(|d| d.get_temp::<egui::Pos2>(key)) {
        ctx.data_mut(|d| d.remove::<egui::Pos2>(key));
        w = w.current_pos(pos);
    }
    w.open(&mut open).default_width(630.).resizable(true).show(ctx,|ui| {
        egui::ScrollArea::horizontal().show(ui,|ui| ui.horizontal(|ui| row(ui,app,false)));
    });
    if !open { app.ui.native_workspaces.snaps = Dock::Hidden; }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> CadApp {
        CadApp::new(cadcraft_engine::Session::new(),crate::Services::default())
    }

    #[test]
    fn toolbar_uses_all_native_modes_only_at_point_prompts() {
        let mut a = app();
        choose(&mut a, "_tan");
        assert!(!a.session.prompting());
        a.start("line");
        let old = a.session.settings.osmode;
        assert_eq!(BUTTONS.len(), mode::ALL.len()+1);
        for &(m, _) in &mode::ALL {
            assert_eq!(BUTTONS.iter().filter(|b| b.0 == m).count(),1);
        }
        for &(m, id) in BUTTONS {
            choose(&mut a, id);
            assert_eq!(a.session.snap_override(),Some(m),"{id}");
        }
        a.session.cmdline("0,0").unwrap();
        assert_eq!(a.session.snap_override(), None);
        assert_eq!(a.session.settings.osmode, old);
        a.session.cancel();
        a.start("move");
        assert!(!ready(&a));
        choose(&mut a,"_tan");
        assert_eq!(a.session.snap_override(),None);
    }

    #[test]
    fn tangent_is_one_pick_and_does_not_enable_running_snaps() {
        let mut a = app();
        a.session.settings.osmode = mode::OFF | mode::MID;
        for input in ["circle","20,0","2","line","30,0"] {
            a.session.cmdline(input).unwrap();
        }
        choose(&mut a,"_tan");
        assert_eq!(a.session.snap_override(),Some(mode::TAN));
        a.session.cmdline("20,2").unwrap();
        let q = a.session.last_point;
        assert!((q.x-20.4).abs()<1e-6 && (q.y-3.84_f64.sqrt()).abs()<1e-6,"{q:?}");
        assert!(a.session.prompting());
        assert_eq!(a.session.snap_override(),None);
        assert_eq!(a.session.settings.osmode,mode::OFF | mode::MID);
    }

    #[test]
    fn snaps_remember_docking_and_can_be_hidden() {
        let mut a = app();
        for dock in [Dock::Left,Dock::Right,Dock::Top,Dock::Bottom,Dock::Floating,Dock::Hidden] {
            a.ui.native_workspaces.snaps = dock;
            let mut b = app();
            b.load_prefs(&a.prefs_json());
            assert_eq!(b.ui.native_workspaces.snaps,dock);
        }
    }
}
