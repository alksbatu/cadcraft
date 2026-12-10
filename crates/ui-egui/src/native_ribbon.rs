//! Editable ribbon tabs, panels and tools for the native workspace experiment.
//! Docking is explicit (panel menus), with movable in-window floating windows.
//! All command dispatch goes through the parent's native command path.

use egui::Ui;
use serde::{Deserialize, Serialize};
use super::{CommandButton, Picture, Tool, LAYERS, MANAGE, VIEW};
use crate::icons::{self, Icon};

const MAX_TABS: usize = 12;
const MAX_PANELS: usize = 8;
const MAX_TOOLS: usize = 48;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Place {
    #[default]
    Ribbon,
    Top,
    Bottom,
    Left,
    Right,
    Floating,
    Hidden,
}
impl Place {
    const EDGES: [Self; 4] = [Self::Top, Self::Bottom, Self::Left, Self::Right];
    const WHOLE: [Self; 5] = [Self::Top, Self::Bottom, Self::Left, Self::Right, Self::Floating];
    const PANEL: [Self; 7] = [Self::Ribbon, Self::Top, Self::Bottom, Self::Left, Self::Right, Self::Floating, Self::Hidden];
    fn label(self) -> &'static str {
        match self {
            Self::Ribbon => "In ribbon",
            Self::Top => "Dock top",
            Self::Bottom => "Dock bottom",
            Self::Left => "Dock left",
            Self::Right => "Dock right",
            Self::Floating => "Float",
            Self::Hidden => "Hide",
        }
    }
    fn vertical(self) -> bool { matches!(self, Self::Left | Self::Right) }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct RibbonTool {
    button: CommandButton,
    large: bool,
    auto_icon: bool,
}
impl Default for RibbonTool {
    fn default() -> Self {
        Self { button: CommandButton::default(), large: false, auto_icon: true }
    }
}
impl RibbonTool {
    fn from_tool(tool: &Tool, large: bool) -> Self {
        Self { button: CommandButton::new(tool.2, tool.1, Picture::Tool), large, auto_icon: true }
    }
    fn icon(&self) -> Icon {
        if self.auto_icon {
            let command = self.button.command.trim();
            for (_, big, small) in crate::palettes::DRAFTING {
                if let Some(t) = big.iter().chain(small.iter()).find(|t| t.1.eq_ignore_ascii_case(command)) {
                    return t.0;
                }
            }
            if let Some(t) = VIEW.iter().chain(LAYERS).chain(MANAGE).find(|t| t.1.eq_ignore_ascii_case(command)) {
                return t.0;
            }
        }
        self.button.picture.icon()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct RibbonPanel {
    id: u32,
    title: String,
    place: Place,
    #[serde(default)]
    shared_tools: bool,
    tools: Vec<RibbonTool>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct RibbonTab {
    id: u32,
    title: String,
    panels: Vec<RibbonPanel>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct RibbonPrefs {
    tabs: Vec<RibbonTab>,
    active: u32,
    place: Place,
    collapsed: bool,
    #[serde(skip)]
    pub(super) editor_open: bool,
    #[serde(skip)]
    selected_tab: usize,
    #[serde(skip)]
    selected_panel: usize,
    #[serde(skip)]
    reset_pending: bool,
}

fn catalog(name: &str) -> Vec<RibbonTool> {
    crate::palettes::DRAFTING.iter().find(|g| g.0 == name).map(|(_, big, small)| {
        big.iter().enumerate().map(|(i,t)| RibbonTool::from_tool(t, i < 2))
            .chain(small.iter().map(|t| RibbonTool::from_tool(t, false))).collect()
    }).unwrap_or_default()
}
fn list(items: &[Tool]) -> Vec<RibbonTool> {
    items.iter().enumerate().map(|(i,t)| RibbonTool::from_tool(t, i == 0)).collect()
}

impl Default for RibbonPrefs {
    fn default() -> Self {
        let mut id = 0;
        let mut tab = |title: &str, panels: Vec<(&str, Vec<RibbonTool>, bool)>| {
            id += 1;
            let tab_id = id;
            let panels = panels.into_iter().map(|(title,tools,shared_tools)| {
                id += 1;
                RibbonPanel { id, title: title.into(), place: Place::Ribbon, shared_tools, tools }
            }).collect();
            RibbonTab { id: tab_id, title: title.into(), panels }
        };
        let mut draw = catalog("Draw");
        draw.extend(catalog("Hatch").into_iter().map(|mut t| { t.large = false; t }));
        let mut annotation = catalog("Text");
        annotation.extend(catalog("Dimension").into_iter().take(2).map(|mut t| { t.large = false; t }));
        let tabs = vec![
            tab("Home", vec![("Draw",draw,false),("Modify",catalog("Modify"),false),("Layers",list(LAYERS),false),("Annotation",annotation,false),("Block",catalog("Block"),false)]),
            tab("Insert", vec![("Block",catalog("Block"),false)]),
            tab("Annotate", vec![("Text",catalog("Text"),false),("Dimensions",catalog("Dimension"),false),("Leaders",catalog("Leader"),false),("Table",catalog("Table"),false)]),
            tab("Parametric", vec![("Constraints",catalog("Parametric"),false)]),
            tab("View", vec![("Navigate",list(VIEW),false)]),
            tab("Manage", vec![("Drawing utilities",list(MANAGE),false)]),
            tab("My Tools", vec![("My Tools",Vec::new(),true)]),
        ];
        Self { active: tabs[0].id, tabs, place: Place::Top, collapsed: false, editor_open: false, selected_tab: 0, selected_panel: 0, reset_pending: false }
    }
}

impl RibbonPrefs {
    pub(super) fn sanitize(&mut self) {
        self.tabs.truncate(MAX_TABS);
        if self.tabs.is_empty() { *self = Self::default(); }
        if !Place::WHOLE.contains(&self.place) { self.place = Place::Top; }
        let mut ids = std::collections::HashSet::new();
        let mut id = 1u32;
        for tab in &mut self.tabs {
            if tab.id == 0 || tab.id > 1_000_000 || !ids.insert(tab.id) {
                while ids.contains(&id) { id += 1; }
                tab.id = id;
                ids.insert(id);
            }
            clean_title(&mut tab.title, "Tab");
            tab.panels.truncate(MAX_PANELS);
            for p in &mut tab.panels {
                if p.id == 0 || p.id > 1_000_000 || !ids.insert(p.id) {
                    while ids.contains(&id) { id += 1; }
                    p.id = id;
                    ids.insert(id);
                }
                clean_title(&mut p.title, "Panel");
                p.tools.retain(|t| t.button.valid());
                p.tools.truncate(MAX_TOOLS);
            }
        }
        if !self.tabs.iter().any(|t| t.id == self.active) { self.active = self.tabs[0].id; }
        self.editor_open = false;
        self.selected_tab = 0;
        self.selected_panel = 0;
        self.reset_pending = false;
    }
    pub(super) fn migrate(&mut self, title: &str) {
        if let Some(t) = self.tabs.iter().find(|t| t.title == title) { self.active = t.id; }
    }
    fn next_id(&self) -> u32 {
        self.tabs.iter().flat_map(|t| std::iter::once(t.id).chain(t.panels.iter().map(|p| p.id))).max().unwrap_or(0) + 1
    }
}

fn clean_title(title: &mut String, fallback: &str) {
    *title = title.chars().filter(|c| !c.is_control()).take(40).collect();
    if title.trim().is_empty() { *title = fallback.into(); }
}

fn place_menu(ui: &mut Ui, value: &mut Place, choices: &[Place]) {
    ui.menu_button(value.label(), |ui| {
        for &candidate in choices {
            if ui.selectable_label(*value == candidate, candidate.label()).clicked() {
                *value = candidate;
                ui.close();
            }
        }
    });
}

fn ribbon_tool(ui: &mut Ui, tool: &RibbonTool, ready: bool, large: bool, clicked: &mut Option<String>) {
    let item = &tool.button;
    let tip = format!("{} ({})", item.label, item.command);
    let enabled = ready && item.valid();
    let hit = ui.add_enabled_ui(enabled, |ui| {
        if large {
            ui.allocate_ui_with_layout(egui::vec2(56.0, 70.0), egui::Layout::top_down(egui::Align::Center), |ui| {
                ui.set_width(56.0);
                let a = icons::button(ui, tool.icon(), 36.0, &tip, false).clicked();
                let b = ui.add(egui::Label::new(egui::RichText::new(&item.label).small()).truncate().sense(egui::Sense::click()))
                    .on_hover_text(&tip).clicked();
                a || b
            }).inner
        } else {
            icons::button(ui, tool.icon(), 22.0, &tip, false).clicked()
        }
    }).inner;
    if hit { *clicked = Some(item.command.trim().to_owned()); }
}

fn panel(ui: &mut Ui, p: &mut RibbonPanel, shared: &[CommandButton], ready: bool, clicked: &mut Option<String>) {
    ui.push_id(p.id, |ui| {
        ui.group(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(2.0, 1.0);
            let tools: Vec<RibbonTool> = if p.shared_tools {
                shared.iter().cloned().map(|button| RibbonTool { button, large: false, auto_icon: false }).collect()
            } else { p.tools.clone() };
            ui.horizontal(|ui| {
                for tool in tools.iter().filter(|t| t.large) {
                    ribbon_tool(ui, tool, ready, true, clicked);
                }
                let compact: Vec<_> = tools.iter().filter(|t| !t.large).collect();
                for column in compact.chunks(3) {
                    ui.vertical(|ui| {
                        for tool in column { ribbon_tool(ui, tool, ready, false, clicked); }
                    });
                }
                if tools.is_empty() { ui.small("Empty panel"); }
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.small(&p.title);
                ui.menu_button("▾", |ui| {
                    for place in Place::PANEL {
                        if ui.selectable_label(p.place == place, place.label()).clicked() {
                            p.place = place;
                            ui.close();
                        }
                    }
                }).response.on_hover_text("Move, float or hide this panel");
            });
        });
    });
}

fn ribbon_body(ui: &mut Ui, prefs: &mut RibbonPrefs, shared: &[CommandButton], ready: bool, vertical: bool, clicked: &mut Option<String>) {
    ui.horizontal(|ui| {
        ui.menu_button("Ribbon ▾", |ui| {
            if ui.button("Customize Ribbon...").clicked() { prefs.editor_open = true; ui.close(); }
            for p in Place::WHOLE {
                if ui.selectable_label(prefs.place == p, p.label()).clicked() { prefs.place = p; ui.close(); }
            }
        });
        if ui.button(if prefs.collapsed { "Expand" } else { "Collapse" }).clicked() { prefs.collapsed = !prefs.collapsed; }
    });
    egui::ScrollArea::horizontal().id_salt("ribbon_tabs").show(ui, |ui| {
        ui.horizontal(|ui| {
            for tab in &prefs.tabs {
                if ui.selectable_label(prefs.active == tab.id, &tab.title).clicked() { prefs.active = tab.id; }
            }
        });
    });
    if prefs.collapsed { return; }
    ui.separator();
    let Some(tab) = prefs.tabs.iter_mut().find(|t| t.id == prefs.active) else { return };
    if vertical {
        egui::ScrollArea::both().id_salt("ribbon_vertical_body").show(ui, |ui| {
            for p in tab.panels.iter_mut().filter(|p| p.place == Place::Ribbon) { panel(ui,p,shared,ready,clicked); }
        });
    } else {
        egui::ScrollArea::horizontal().id_salt("ribbon_horizontal_body").show(ui, |ui| {
            ui.horizontal(|ui| {
                for p in tab.panels.iter_mut().filter(|p| p.place == Place::Ribbon) { panel(ui,p,shared,ready,clicked); }
            });
        });
    }
}

fn dock(place: Place, id: &str, size: f32) -> egui::Panel {
    let id = egui::Id::new(id);
    match place {
        Place::Bottom => egui::Panel::bottom(id),
        Place::Left => egui::Panel::left(id),
        Place::Right => egui::Panel::right(id),
        _ => egui::Panel::top(id),
    }.exact_size(size).resizable(false).frame(egui::Frame::NONE.fill(crate::theme::Tokens::get().chrome))
}

/// The ribbon and detached edge-docked panels are native widgets in the main window.
pub(super) fn docked(app: &mut crate::CadApp, ui: &mut Ui) {
    let ready = super::can_start(app);
    let prefs = &mut app.ui.native_workspaces;
    let shared = &prefs.buttons;
    let ribbon = &mut prefs.ribbon;
    let mut clicked = None;
    let place = ribbon.place;
    if Place::EDGES.contains(&place) {
        let size = if place.vertical() { if ribbon.collapsed { 128.0 } else { 270.0 } } else if ribbon.collapsed { 60.0 } else { 168.0 };
        dock(place, "cc_editable_ribbon", size).show(ui, |ui| {
            ribbon_body(ui,ribbon,shared,ready,place.vertical(),&mut clicked);
        });
    }
    for place in Place::EDGES {
        if !ribbon.tabs.iter().any(|t| t.panels.iter().any(|p| p.place == place)) { continue; }
        let id = format!("cc_ribbon_detached_{place:?}");
        dock(place, &id, if place.vertical() { 242.0 } else { 118.0 }).show(ui, |ui| {
            if place.vertical() {
                egui::ScrollArea::both().show(ui, |ui| {
                    for p in ribbon.tabs.iter_mut().flat_map(|t| &mut t.panels).filter(|p| p.place == place) { panel(ui,p,shared,ready,&mut clicked); }
                });
            } else {
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for p in ribbon.tabs.iter_mut().flat_map(|t| &mut t.panels).filter(|p| p.place == place) { panel(ui,p,shared,ready,&mut clicked); }
                    });
                });
            }
        });
    }
    if let Some(command) = clicked { super::activate(app, &command); }
}

pub(super) fn floating(app: &mut crate::CadApp, ctx: &egui::Context) {
    let ready = super::can_start(app);
    let prefs = &mut app.ui.native_workspaces;
    let shared = &prefs.buttons;
    let ribbon = &mut prefs.ribbon;
    let mut clicked = None;
    if ribbon.place == Place::Floating {
        let mut open = true;
        egui::Window::new("Ribbon").id(egui::Id::new("cc_floating_ribbon"))
            .open(&mut open).default_width(840.0).resizable(true).show(ctx, |ui| {
                ribbon_body(ui,ribbon,shared,ready,false,&mut clicked);
            });
        if !open { ribbon.place = Place::Top; }
    }
    for p in ribbon.tabs.iter_mut().flat_map(|t| &mut t.panels).filter(|p| p.place == Place::Floating) {
        let mut open = true;
        egui::Window::new(p.title.clone()).id(egui::Id::new(("cc_floating_ribbon_panel",p.id)))
            .open(&mut open).resizable(true).show(ctx, |ui| {
                egui::ScrollArea::both().show(ui, |ui| panel(ui,p,shared,ready,&mut clicked));
            });
        if !open { p.place = Place::Ribbon; }
    }
    if let Some(command) = clicked { super::activate(app, &command); }
}

fn order_controls(ui: &mut Ui, i: usize, len: usize) -> Option<usize> {
    let up = ui.add_enabled(i > 0, egui::Button::new("Up")).clicked();
    let down = ui.add_enabled(i + 1 < len, egui::Button::new("Down")).clicked();
    if up { Some(i.saturating_sub(1)) } else if down { Some(i+1) } else { None }
}

fn edit_tools(ui: &mut Ui, p: &mut RibbonPanel) {
    if p.shared_tools {
        ui.label("This panel shares the Classic/Original My Tools list. Edit it using My Tools in the workspace menu.");
        return;
    }
    let len = p.tools.len();
    let mut remove = None;
    let mut swap = None;
    egui::ScrollArea::vertical().id_salt("edit_ribbon_commands").max_height(310.0).show(ui, |ui| {
        for (i,t) in p.tools.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut t.button.label).hint_text("Label").desired_width(105.0).char_limit(48));
                    ui.add(egui::TextEdit::singleline(&mut t.button.command).hint_text("Command").desired_width(112.0).char_limit(64));
                    ui.checkbox(&mut t.large, "Large");
                    ui.menu_button(if t.auto_icon { "Auto icon" } else { t.button.picture.label() }, |ui| {
                        if ui.button("Auto icon").clicked() { t.auto_icon = true; ui.close(); }
                        for pic in Picture::ALL {
                            if ui.button(pic.label()).clicked() { t.auto_icon = false; t.button.picture = pic; ui.close(); }
                        }
                    });
                    if let Some(j) = order_controls(ui,i,len) { swap = Some((i,j)); }
                    if ui.button("Remove").clicked() { remove = Some(i); }
                });
            });
        }
    });
    if let Some(i) = remove { p.tools.remove(i); } else if let Some((i,j)) = swap { p.tools.swap(i,j); }
    if ui.add_enabled(p.tools.len() < MAX_TOOLS, egui::Button::new("Add command")).clicked() { p.tools.push(RibbonTool::default()); }
}

fn edit_layout(ui: &mut Ui, r: &mut RibbonPrefs) {
    if r.tabs.is_empty() { *r = RibbonPrefs::default(); r.editor_open = true; }
    r.selected_tab = r.selected_tab.min(r.tabs.len()-1);
    let mut ti = r.selected_tab;
    let mut add = false;
    let mut remove = false;
    let mut swap = None;
    ui.horizontal(|ui| {
        ui.label("Ribbon");
        place_menu(ui, &mut r.place, &Place::WHOLE);
        ui.checkbox(&mut r.collapsed, "Collapsed");
    });
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Tab:");
        ui.menu_button(r.tabs[ti].title.clone(), |ui| {
            for (i,t) in r.tabs.iter().enumerate() {
                if ui.selectable_label(i == ti,&t.title).clicked() { ti = i; ui.close(); }
            }
        });
        add = ui.add_enabled(r.tabs.len() < MAX_TABS, egui::Button::new("Add tab")).clicked();
        remove = ui.add_enabled(r.tabs.len() > 1, egui::Button::new("Remove tab")).clicked();
        swap = order_controls(ui,ti,r.tabs.len());
    });
    if add {
        let id = r.next_id();
        r.tabs.push(RibbonTab { id,title:"New tab".into(),panels:Vec::new() });
        ti = r.tabs.len()-1;
    } else if remove {
        r.tabs.remove(ti);
        ti = ti.min(r.tabs.len()-1);
    } else if let Some(j) = swap {
        r.tabs.swap(ti,j);
        ti = j;
    }
    if r.selected_tab != ti { r.selected_panel = 0; }
    r.selected_tab = ti;
    r.active = r.tabs[ti].id;
    let next = r.next_id();
    let targets: Vec<_> = r.tabs.iter().enumerate().filter(|(i,t)| *i != ti && t.panels.len() < MAX_PANELS).map(|(i,t)| (i,t.title.clone())).collect();
    let t = &mut r.tabs[ti];
    ui.horizontal(|ui| {
        ui.label("Tab name");
        ui.add(egui::TextEdit::singleline(&mut t.title).char_limit(40));
    });
    ui.separator();
    if ui.add_enabled(t.panels.len() < MAX_PANELS, egui::Button::new("Add panel")).clicked() {
        t.panels.push(RibbonPanel { id:next,title:"New panel".into(),place:Place::Ribbon,shared_tools:false,tools:Vec::new() });
        r.selected_panel = t.panels.len()-1;
    }
    if t.panels.is_empty() { return; }
    let mut pi = r.selected_panel.min(t.panels.len()-1);
    let mut remove = false;
    let mut swap = None;
    let mut destination = None;
    ui.horizontal(|ui| {
        ui.label("Panel:");
        ui.menu_button(t.panels[pi].title.clone(), |ui| {
            for (i,p) in t.panels.iter().enumerate() {
                if ui.selectable_label(i == pi,&p.title).clicked() { pi = i; ui.close(); }
            }
        });
        remove = ui.button("Remove panel").clicked();
        swap = order_controls(ui,pi,t.panels.len());
        ui.menu_button("Move to tab...", |ui| {
            for (i,name) in &targets {
                if ui.button(name).clicked() { destination = Some(*i); ui.close(); }
            }
        });
    });
    if let Some(dest) = destination {
        let moved = t.panels.remove(pi);
        r.tabs[dest].panels.push(moved);
        r.selected_tab = dest;
        r.selected_panel = r.tabs[dest].panels.len()-1;
        return;
    }
    if remove {
        t.panels.remove(pi);
        r.selected_panel = pi.saturating_sub(1);
        return;
    }
    if let Some(j) = swap { t.panels.swap(pi,j); pi = j; }
    r.selected_panel = pi;
    let p = &mut t.panels[pi];
    ui.horizontal(|ui| {
        ui.label("Panel name");
        ui.add(egui::TextEdit::singleline(&mut p.title).char_limit(40));
        place_menu(ui,&mut p.place,&Place::PANEL);
    });
    ui.separator();
    ui.small("Command buttons — single command names or loaded AutoLISP commands; large or compact.");
    edit_tools(ui,p);
}

pub(super) fn editor(app: &mut crate::CadApp, ctx: &egui::Context) {
    let r = &mut app.ui.native_workspaces.ribbon;
    if !r.editor_open { return; }
    let mut open = true;
    egui::Window::new("Customize Ribbon").id(egui::Id::new("cc_ribbon_editor"))
        .open(&mut open).default_width(710.0).resizable(true).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                edit_layout(ui,r);
                ui.separator();
                if ui.button("Restore default ribbon").clicked() { r.reset_pending = true; }
                if r.reset_pending {
                    ui.horizontal(|ui| {
                        ui.label("Replace your customized ribbon?");
                        if ui.button("Restore").clicked() { *r = RibbonPrefs::default(); r.editor_open = true; }
                        if ui.button("Cancel").clicked() { r.reset_pending = false; }
                    });
                }
            });
        });
    r.editor_open = open;
    if !open {
        r.sanitize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ribbon_defaults_have_compact_groups() {
        let r = RibbonPrefs::default();
        assert_eq!(r.place, Place::Top);
        assert_eq!(r.tabs[0].title, "Home");
        assert!(r.tabs[0].panels.iter().any(|p| p.title == "Layers"));
        assert!(r.tabs[0].panels[0].tools.iter().any(|t| !t.large));
    }
    #[test]
    fn edited_layout_round_trips() {
        let mut r = RibbonPrefs::default();
        r.place = Place::Floating;
        r.tabs[0].title = "My drafting".into();
        r.tabs[0].panels[0].place = Place::Right;
        r.tabs[0].panels[0].tools.push(RibbonTool { button: CommandButton::new("Compare","COMPARE",Picture::Layers),large:true,auto_icon:false });
        let mut restored: RibbonPrefs = serde_json::from_value(serde_json::to_value(&r).unwrap()).unwrap();
        restored.sanitize();
        assert_eq!(restored.place, Place::Floating);
        assert_eq!(restored.tabs[0].title,"My drafting");
        assert_eq!(restored.tabs[0].panels[0].place,Place::Right);
        assert!(restored.tabs[0].panels[0].tools.iter().any(|t| t.button.command == "COMPARE"));
    }
    #[test]
    fn invalid_commands_and_duplicate_ids_are_repaired() {
        let mut r = RibbonPrefs::default();
        r.tabs[0].panels[0].id = r.tabs[0].id;
        r.tabs[0].panels[0].tools.push(RibbonTool::default());
        r.sanitize();
        assert_ne!(r.tabs[0].panels[0].id,r.tabs[0].id);
        assert!(r.tabs[0].panels[0].tools.iter().all(|t| t.button.valid()));
    }
}
