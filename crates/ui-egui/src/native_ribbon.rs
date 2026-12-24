//! Editable ribbon tabs, panels and tools for the native workspace experiment.
//! Drag a panel frame to dock, reorder or float it. Menus provide keyboard access.
//! All command dispatch goes through the parent's native command path.

use egui::{Align2, Rect, Sense, Ui, pos2, vec2};
use serde::{Deserialize, Serialize};
use super::{object_snaps, CommandButton, Picture, Tool, LAYERS, MANAGE, VIEW};
use crate::icons::{self, Icon};

#[path = "ribbon_property_lists.rs"]
mod property_lists;

const MAX_TABS: usize = 12;
const MAX_PANELS: usize = 10;
const MAX_TOOLS: usize = 48;
const ROWS: usize = 3;
const SMALL: f32 = 24.0;
const GAP: f32 = 2.0;
const LARGE: f32 = 64.0;
const BODY_HEIGHT: f32 = ROWS as f32 * SMALL + (ROWS - 1) as f32 * GAP;
const PADDING: f32 = 5.0;
const FOOTER_HEIGHT: f32 = 22.0;
const PANEL_HEIGHT: f32 = BODY_HEIGHT + 2.0 * PADDING + FOOTER_HEIGHT;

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
            for &(id, icon) in &[("pedit",Icon::EditPolyline),("align",Icon::AlignObjects),
                ("layerp",Icon::LayerPrev),("ui.dialog.layers", Icon::LayerProps)] {
                if command.eq_ignore_ascii_case(id) { return icon; }
            }
            for (_, big, small) in crate::palettes::DRAFTING.iter().chain(crate::palettes::MODELING) {
                if let Some(t) = big.iter().chain(small.iter()).find(|t| t.1.eq_ignore_ascii_case(command)) {
                    return t.0;
                }
            }
            if let Some(t) = VIEW.iter().chain(LAYERS).chain(MANAGE).chain(PROPERTIES).chain(GROUPS).chain(UTILITIES).chain(CLIPBOARD).find(|t| t.1.eq_ignore_ascii_case(command)) {
                return t.0;
            }
        }
        self.button.picture.icon()
    }
}

/// Keep the suggestion category independent of the editable display name.
/// None is the migration marker for an older saved ribbon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Family {
    Draw, Modify, Layers, Annotation, Block, Text, Dimension, Leader,
    Table, Parametric, View, Manage, Modeling, Properties, Groups, Utilities, Clipboard, All,
}

impl Family {
    const ALL: [Self; 18] = [Self::Draw, Self::Modify, Self::Layers, Self::Annotation,
        Self::Block, Self::Text, Self::Dimension, Self::Leader, Self::Table, Self::Parametric,
        Self::View, Self::Manage, Self::Modeling, Self::Properties, Self::Groups, Self::Utilities, Self::Clipboard, Self::All];

    fn label(self) -> &'static str {
        match self {
            Self::Draw => "Draw", Self::Modify => "Modify", Self::Layers => "Layers",
            Self::Annotation => "Annotation", Self::Block => "Block", Self::Text => "Text",
            Self::Dimension => "Dimensions", Self::Leader => "Leaders", Self::Table => "Table",
            Self::Parametric => "Constraints", Self::View => "View / navigation",
            Self::Properties => "Properties", Self::Groups => "Groups", Self::Utilities => "Utilities", Self::Clipboard => "Clipboard",
            Self::Manage => "Drawing utilities", Self::Modeling => "3D modeling", Self::All => "All groups",
        }
    }

    fn from_title(title: &str) -> Self {
        match title.trim().to_ascii_lowercase().as_str() {
            "properties" => Self::Properties, "groups" => Self::Groups,
            "utilities" => Self::Utilities, "clipboard" => Self::Clipboard,
            "draw" | "hatch" => Self::Draw,
            "modify" => Self::Modify,
            "layers" | "layer" => Self::Layers,
            "annotation" | "annotate" => Self::Annotation,
            "block" | "blocks" => Self::Block,
            "text" => Self::Text,
            "dimension" | "dimensions" => Self::Dimension,
            "leader" | "leaders" => Self::Leader,
            "table" => Self::Table,
            "parametric" | "constraints" => Self::Parametric,
            "view" | "navigate" | "view / navigation" => Self::View,
            "manage" | "drawing utilities" => Self::Manage,
            "modeling" | "3d modeling" => Self::Modeling,
            _ => Self::All,
        }
    }

    fn groups(self) -> &'static [&'static str] {
        match self {
            Self::Draw => &["Draw", "Hatch"],
            Self::Modify => &["Modify"],
            Self::Annotation => &["Text", "Dimension", "Leader", "Table"],
            Self::Block => &["Block"],
            Self::Text => &["Text"],
            Self::Dimension => &["Dimension"],
            Self::Leader => &["Leader"],
            Self::Table => &["Table"],
            Self::Parametric => &["Parametric"],
            Self::Modeling => &["Primitives", "Solid", "Boolean"],
            _ => &[],
        }
    }

    fn matches_menu(self, menu: &[&str]) -> bool {
        let Some(root) = menu.first() else { return false };
        let path = menu.join(" ").to_ascii_lowercase();
        let annotation = ["text", "dimension", "leader", "table"].iter().any(|word| path.contains(*word));
        let layer = path.contains("layer");
        let block = path.contains("block") || path.contains("attribute");
        match self {
            Self::Draw => *root == "Draw" && !annotation && !layer && !block,
            Self::Modify => *root == "Modify" && !layer && !annotation && !block,
            Self::Layers => layer && matches!(*root, "Format" | "Modify" | "Tools" | "Window"),
            Self::Annotation => *root == "Dimension" || annotation && matches!(*root, "Draw" | "Modify" | "Format"),
            Self::Block => block && matches!(*root, "Draw" | "Insert" | "Modify" | "Format"),
            Self::Text => path.contains("text") && matches!(*root, "Draw" | "Modify" | "Format"),
            Self::Dimension => *root == "Dimension" || path.contains("dimension") && *root == "Format",
            Self::Leader => path.contains("leader") && matches!(*root, "Dimension" | "Draw" | "Modify" | "Format"),
            Self::Table => path.contains("table") && matches!(*root, "Draw" | "Modify" | "Format"),
            Self::Parametric => *root == "Parametric",
            Self::View => *root == "View",
            // Only the established utility buttons for Manage; do not add unrelated application settings.
            Self::Manage | Self::Modeling | Self::Properties | Self::Groups | Self::Utilities | Self::Clipboard | Self::All => false,
        }
    }

    fn extra(self) -> &'static [Tool] {
        match self {
            Self::Properties => PROPERTIES, Self::Groups => GROUPS,
            Self::Utilities => UTILITIES, Self::Clipboard => CLIPBOARD,
            Self::Layers => LAYERS,
            Self::View => VIEW,
            Self::Manage => MANAGE,
            _ => &[],
        }
    }
}

/// Live drawing controls use the same command handlers as the Properties palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectorKind { Layer, Linetype, Color, Weight, Text, Dimension, Leader, Table }
impl SelectorKind {
    fn for_family(family: Family) -> &'static [Self] {
        match family {
            Family::Layers => &[Self::Layer, Self::Linetype],
            Family::Properties => &[Self::Color, Self::Weight],
            Family::Annotation => &[Self::Text, Self::Dimension],
            Family::Text => &[Self::Text],
            Family::Dimension => &[Self::Dimension],
            Family::Leader => &[Self::Leader],
            Family::Table => &[Self::Table],
            _ => &[],
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Layer => "Current layer",
            Self::Color => "Color",
            Self::Weight => "Lineweight",
            Self::Linetype => "Current linetype",
            Self::Text => "Text style",
            Self::Dimension => "Dimension style",
            Self::Leader => "Multileader style",
            Self::Table => "Table style",
        }
    }
    fn variable(self) -> (&'static str, &'static str) {
        match self {
            Self::Layer => ("CLAYER","0"),
            Self::Color => ("CECOLOR","ByLayer"),
            Self::Weight => ("CELWEIGHT","ByLayer"),
            Self::Linetype => ("CELTYPE","ByLayer"),
            Self::Text => ("TEXTSTYLE","Standard"),
            Self::Dimension => ("DIMSTYLE","Standard"),
            Self::Leader => ("CMLEADERSTYLE","Standard"),
            Self::Table => ("CTABLESTYLE","Standard"),
        }
    }
    fn command(self, name: &str) -> (&'static str, serde_json::Value) {
        use serde_json::json;
        match self {
            Self::Color => ("color",json!({"color":name})),
            Self::Weight => {
                let value = name.strip_suffix(" mm").and_then(|s| s.parse::<f64>().ok())
                    .map_or_else(|| json!(name), |mm| json!(mm));
                ("lweight",json!({"lineweight":value}))
            }
            Self::Layer => ("layer.current",json!({"name":name})),
            Self::Linetype => ("linetype",json!({"current":name})),
            Self::Text => ("style.current",json!({"name":name})),
            Self::Dimension => ("dimstyle.current",json!({"name":name})),
            Self::Leader => ("mleaderstyle",json!({"name":name,"current":true})),
            Self::Table => ("tablestyle",json!({"name":name,"current":true})),
        }
    }
}

const SELECTOR_WIDTH: f32 = 182.0;
const MIN_SELECTOR_WIDTH: f32 = 106.0;

// Borrow only the active document for this UI pass. A Start tab may hide
// an open drawing. Never retain document data in workspace preferences.
type DrawingChoices<'a> = Option<&'a cadcraft_doc::Drawing>;

fn drawing_choices(session: &cadcraft_engine::Session, start_tab: bool) -> DrawingChoices<'_> {
    if start_tab { None } else { session.doc().ok() }
}

impl SelectorKind {
    fn current(self, d: &cadcraft_doc::Drawing) -> String {
        if self == Self::Color { return property_lists::current_color(d).name(); }
        if self == Self::Weight { return cadcraft_doc::Lineweight::from_dxf(d.header.i64("CELWEIGHT", -1) as i16).name(); }
        let (var, fallback) = self.variable();
        d.header.str(var, fallback)
    }

    fn names(self, d: &cadcraft_doc::Drawing) -> Box<dyn Iterator<Item = &str> + '_> {
        match self {
            Self::Color => Box::new(["ByLayer","ByBlock","Red","Yellow","Green","Cyan","Blue","Magenta","White"].into_iter()),
            Self::Weight => Box::new(property_lists::WEIGHTS.iter().map(String::as_str)),
            Self::Layer => Box::new(d.layers.iter().map(|s| s.name.as_str())),
            Self::Linetype => Box::new(["ByLayer", "ByBlock"].into_iter()
                .chain(d.linetypes.iter().map(|s| s.name.as_str()))),
            Self::Text => Box::new(d.text_styles.iter().map(|s| s.name.as_str())),
            Self::Dimension => Box::new(d.dim_styles.iter().map(|s| s.name.as_str())),
            Self::Leader => Box::new(d.mleader_styles.iter().map(|s| s.name.as_str())),
            Self::Table => Box::new(d.table_styles.iter().map(|s| s.name.as_str())),
        }
    }

    // Only build a sorted list while the corresponding popup is open.
    fn sorted_names(self, d: &cadcraft_doc::Drawing) -> Vec<&str> {
        let mut names: Vec<_> = self.names(d).collect();
        if matches!(self, Self::Color | Self::Weight) { return names; }
        names.sort_by_cached_key(|s| {
            let rank = if self == Self::Linetype {
                if s.eq_ignore_ascii_case("ByLayer") { 0 }
                else if s.eq_ignore_ascii_case("ByBlock") { 1 }
                else if s.eq_ignore_ascii_case("Continuous") { 2 }
                else if s.contains("$0$") || s.contains('|') { 4 }
                else { 3 }
            } else { 0 };
            (rank, s.to_lowercase())
        });
        names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        names
    }
}

enum SelectorChange {
    Set(SelectorKind, String),
    ManageLinetypes,
    LayerState(String, &'static str, bool),
}

impl SelectorChange {
    fn apply(self, app: &mut crate::CadApp) {
        if !super::can_start(app) { return; }
        match self {
            Self::Set(kind, name) => apply_selector(app, kind, &name),
            Self::ManageLinetypes => app.ui.dialog = Some("linetype".into()),
            Self::LayerState(name, key, value) => {
                let _ = app.run("layer.set", serde_json::json!({"name":name, (key):value}));
            }
        }
    }
}

fn apply_selector(app: &mut crate::CadApp, kind: SelectorKind, name: &str) {
    if !super::can_start(app) { return; }
    let Ok(d) = app.session.doc() else { return };
    let valid = if kind == SelectorKind::Color { cadcraft_color::Color::parse(name).is_some() } else { kind.names(d).any(|n| n == name) };
    if kind.current(d).eq_ignore_ascii_case(name) || !valid {
        return;
    }
    let (command,params) = kind.command(name);
    let _ = app.run(command,params);
}

// Keep a generous keyboard/mouse target around a small, DPI-scaled open chevron.
fn chevron(ui: &Ui, rect: Rect, up: bool, active: bool) {
    let t = crate::theme::Tokens::ribbon();
    let c = rect.center();
    let dy = if up { -1.65 } else { 1.65 };
    let stroke = egui::Stroke::new(1.35, if active { t.icon } else { t.text_dim });
    ui.painter().line(vec![c + vec2(-3.5, -dy), c + vec2(0., dy), c + vec2(3.5, -dy)], stroke);
}

fn panel_options(ui: &mut Ui, label: String, contents: impl FnOnce(&mut Ui)) {
    let button = egui::Button::new("").min_size(vec2(20., 19.)).frame(false);
    let (response, menu) = egui::containers::menu::MenuButton::from_button(button).ui(ui, contents);
    let open = menu.is_some();
    chevron(ui, response.rect, open, open || response.hovered() || response.has_focus());
    icons::describe_control(ui, &response, &label, None, false);
    response.on_hover_text(label);
}

fn selector_column(ui: &mut Ui, rect: Rect, kinds: &[SelectorKind], choices: DrawingChoices<'_>, ready: bool, changed: &mut Option<SelectorChange>) {
    // One or two equal-height rows; their layout never alters the panel grid.
    let row_height = BODY_HEIGHT / 2.0;
    for (i, &kind) in kinds.iter().enumerate() {
        let y = rect.top() + i as f32 * row_height;
        let row = Rect::from_min_size(pos2(rect.left(),y),vec2(rect.width(),row_height));
        let mut cell = ui.new_child(egui::UiBuilder::new().id_salt(("drawing_selector",i)).max_rect(row)
            .layout(egui::Layout::top_down(egui::Align::Min)));
        cell.set_clip_rect(ui.clip_rect().intersect(row));
        cell.spacing_mut().item_spacing.y = 0.0;
        cell.small(kind.label());
        let current = choices.map(|d| kind.current(d)).unwrap_or_else(|| "No drawing".to_owned());
        cell.add_enabled_ui(ready && choices.is_some(), |ui| {
            let visual = property_lists::has_sample(kind) && choices.is_some();
            let combo = egui::ComboBox::from_id_salt("current")
                .width((row.width()-4.0).max(20.0))
                .selected_text(if visual { "" } else { &current })
                .truncate()
                .icon(|ui, rect, _, open| chevron(ui, rect, open, open))
                .show_ui(ui, |ui| {
                    if let Some(d) = choices {
                        property_lists::menu(ui, kind, d, &current, changed);
                    }
                });
            if let Some(d) = choices.filter(|_| visual) {
                let mut inner = combo.response.rect.shrink2(vec2(4.0, 0.0));
                inner.max.x -= 16.0;
                property_lists::paint_choice(ui, inner, kind, d, &current);
                icons::describe_control(ui, &combo.response, &format!("{} · {current}", kind.label()), None, false);
            }
            combo.response.on_hover_text(current);
        });
    }
}

fn default_show_selectors() -> bool { true }

#[derive(Clone, Debug, Serialize, Deserialize)]
struct RibbonPanel {
    id: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    floating_origin: Option<[f32; 2]>,
    #[serde(default)]
    width: Option<f32>,
    title: String,
    place: Place,
    #[serde(default)]
    shared_tools: bool,
    #[serde(default)]
    family: Option<Family>,
    #[serde(default = "default_show_selectors")]
    show_selectors: bool,
    #[serde(skip)]
    edit_requested: bool,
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
    #[serde(default)]
    extended_home: bool,
    #[serde(default)]
    grouped_tabs: bool,
    // A removed or moved panel must not be recreated on the next launch.
    #[serde(default)]
    snap_panel_installed: bool,
    #[serde(default)]
    workspace_width: Option<f32>,
    tabs: Vec<RibbonTab>,
    active: u32,
    place: Place,
    collapsed: bool,
    /// Display choice only. The large flags, panel widths and docking remain untouched.
    #[serde(default)]
    icons_only: bool,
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
                RibbonPanel { floating_origin: None, width: None, id, title: title.into(), place: Place::Ribbon, shared_tools, family: Some(Family::from_title(title)), show_selectors: true, edit_requested: false, tools }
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
        let mut prefs = Self { snap_panel_installed: false, grouped_tabs: false, workspace_width: None, extended_home: false, active: tabs[0].id, tabs, place: Place::Top, collapsed: false, icons_only: false, editor_open: false, selected_tab: 0, selected_panel: 0, reset_pending: false };
        prefs.upgrade_home();
        prefs.group_related_tabs();
        prefs.install_snaps(object_snaps::Dock::Top);
        prefs
    }
}

const PROPERTIES: &[Tool] = &[
    (Icon::MatchProp, "matchprop", "Match"),
    (Icon::Properties, "ui.panel.properties", "Properties"),
    (Icon::QuickSelect, "ui.dialog.qselect", "Quick Select"),
];
const UTILITIES: &[Tool] = &[
    (Icon::Measure, "dist", "Measure"),
    (Icon::Area, "area", "Area"),
    (Icon::List, "list", "List"),
    (Icon::Search, "find", "Find"),
];
const CLIPBOARD: &[Tool] = &[
    (Icon::ClipboardPaste, "pasteclip", "Paste"),
    (Icon::Scissors, "cutclip", "Cut"),
    (Icon::CopySheets, "copyclip", "Copy to Clipboard"),
    (Icon::CopyBase, "copybase", "Copy with Base Point"),
];
const GROUPS: &[Tool] = &[
    (Icon::GroupObjects, "group", "Group"),
    (Icon::UngroupObjects, "ungroup", "Ungroup"),
];

impl RibbonPrefs {
    pub(super) fn snaps_installed(&self) -> bool {
        self.snap_panel_installed
    }

    pub(super) fn install_snaps(&mut self, previous: object_snaps::Dock) {
        if self.snap_panel_installed { return; }
        let id = self.next_id();
        let target = self.tabs.iter().position(|tab| tab.title == "View" && tab.panels.len() < MAX_PANELS)
            .or_else(|| self.tabs.iter().position(|tab| tab.panels.len() < MAX_PANELS));
        let Some(index) = target else { return };
        use object_snaps::Dock;
        let place = match previous {
            Dock::Top => Place::Ribbon,
            Dock::Bottom => Place::Bottom,
            Dock::Left => Place::Left,
            Dock::Right => Place::Right,
            Dock::Floating => Place::Floating,
            Dock::Hidden => Place::Hidden,
        };
        let tools = object_snaps::BUTTONS.iter().map(|&(mode, command)| RibbonTool {
            button: CommandButton::new(cadcraft_engine::pointmod::snap_name(mode), command, Picture::Tool),
            large: false, auto_icon: true,
        }).collect();
        self.tabs[index].panels.push(RibbonPanel {
            id, floating_origin: None, width: None, title: "Object Snap".into(), place, shared_tools: false,
            family: Some(Family::All), show_selectors: false, edit_requested: false, tools,
        });
        self.snap_panel_installed = true;
    }

    // Recognize the original Home layout once. Preserve panel IDs, commands,
    // docking choices, renamed/custom tabs and all subsequent user edits.
    fn upgrade_home(&mut self) {
        if self.extended_home { return; }
        self.extended_home = true;
        let mut next = self.next_id();
        let Some(home) = self.tabs.iter_mut().find(|t| t.title == "Home") else { return };
        if !home.panels.iter().map(|p| p.title.as_str()).eq(["Draw","Modify","Layers","Annotation","Block"]) {
            return;
        }
        home.panels.swap(2, 3);
        for (title, items) in [("Properties", PROPERTIES), ("Groups", GROUPS),
                                ("Utilities", UTILITIES), ("Clipboard", CLIPBOARD)] {
            let available: Vec<_> = items.iter().copied().filter(|t| super::known(t.1)).collect();
            if available.is_empty() { continue; }
            home.panels.push(RibbonPanel {
                floating_origin: None, width: None, id: next, title: title.into(), place: Place::Ribbon,
                shared_tools: false, family: Some(Family::from_title(title)),
                show_selectors: true, edit_requested: false, tools: list(&available),
            });
            next += 1;
        }
    }

    // Only fold the old, unmodified singleton tabs. A customized or
    // detached panel remains in its original tab.
    fn group_related_tabs(&mut self) {
        if self.grouped_tabs { return; }
        self.grouped_tabs = true;
        let block = |p: &RibbonPanel| p.title == "Block" && p.place == Place::Ribbon
            && !p.shared_tools && p.width.is_none() && p.show_selectors
            && p.family == Some(Family::Block) && p.tools.len() == catalog("Block").len()
            && p.tools.iter().zip(catalog("Block")).all(|(a,b)|
                a.button == b.button && a.large == b.large && a.auto_icon == b.auto_icon);
        if let Some(home) = self.tabs.iter().find(|t| t.title == "Home" && t.panels.iter().any(&block)).map(|t| t.id)
            && let Some(i) = self.tabs.iter().position(|t| t.title == "Insert" && t.panels.len()==1 && block(&t.panels[0]))
        {
            if self.tabs.remove(i).id == self.active { self.active = home; }
        }
        if let Some(dest) = self.tabs.iter().find(|t| t.title == "Manage" && t.panels.len() < MAX_PANELS
            && !t.panels.iter().any(|p| p.shared_tools)).map(|t| t.id)
            && let Some(i) = self.tabs.iter().position(|t| t.title == "My Tools" && t.panels.len()==1
                && t.panels[0].title=="My Tools" && t.panels[0].shared_tools && t.panels[0].place==Place::Ribbon)
        {
            let personal = self.tabs.remove(i);
            if personal.id == self.active { self.active = dest; }
            if let Some(manage) = self.tabs.iter_mut().find(|t| t.id == dest) {
                manage.panels.extend(personal.panels);
            }
        }
    }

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
                if p.family.is_none() { p.family = Some(infer_family(p)); }
                p.edit_requested = false;
                p.tools.retain(|t| t.button.valid());
                p.tools.truncate(MAX_TOOLS);
            }
        }
        self.upgrade_home();
        self.group_related_tabs();
        if !self.tabs.iter().any(|t| t.id == self.active) { self.active = self.tabs[0].id; }
        self.editor_open = false;
        self.selected_tab = 0;
        self.selected_panel = 0;
        self.reset_pending = false;
    }
    pub(super) fn migrate(&mut self, title: &str) {
        let title = match title { "Insert" => "Home", "My Tools" => "Manage", _ => title };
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

/// Exact command IDs, deduplicated case-insensitively. Catalog icons take
/// priority over the generic icon for additional native menu commands.
fn related(family: Family) -> Vec<Tool> {
    let mut tools = Vec::<Tool>::new();
    let mut add = |tool: Tool| {
        let valid = CommandButton::new(tool.2, tool.1, Picture::Tool).valid();
        if valid && (super::known(tool.1) || tool.1 == "appload")
            && !tools.iter().any(|t| t.1.eq_ignore_ascii_case(tool.1)) {
            tools.push(tool);
        }
    };
    for (name,big,small) in crate::palettes::DRAFTING.iter().chain(crate::palettes::MODELING) {
        if family.groups().contains(name) {
            for tool in big.iter().chain(small.iter()) { add(*tool); }
        }
    }
    for tool in family.extra() { add(*tool); }
    if family == Family::Layers {
        add((Icon::LayerPrev, "layerp", "Previous Layer"));
    }
    if family == Family::Modify {
        add((Icon::RemoveDuplicates, "overkill", "Overkill"));
        add((Icon::EditPolyline, "pedit", "Edit Polyline"));
        add((Icon::AlignObjects, "align", "Align"));
    }
    for c in cadcraft_engine::command_specs() {
        if family.matches_menu(c.menu) { add((Icon::Gear, c.id, c.label)); }
    }
    for (id,label,menu,_) in crate::menus::UI_COMMANDS {
        if family.matches_menu(menu) && !id.starts_with("ui.toggle.") {
            add((Icon::Gear, id, label));
        }
    }
    tools
}

fn infer_family(p: &RibbonPanel) -> Family {
    let named = Family::from_title(&p.title);
    if named != Family::All { return named; }
    // A renamed older panel keeps its category when its commands identify it.
    Family::ALL.into_iter().filter(|f| *f != Family::All)
        .map(|f| {
            let candidates = related(f);
            let count = p.tools.iter().filter(|t| candidates.iter().any(|c| c.1.eq_ignore_ascii_case(t.button.command.trim()))).count();
            (f,count)
        })
        .filter(|(_,count)| *count >= 2 && count * 2 >= p.tools.len())
        .max_by_key(|(_,count)| *count).map(|(family,_)| family).unwrap_or(Family::All)
}

fn has_command(p: &RibbonPanel, command: &str) -> bool {
    p.tools.iter().any(|t| t.button.command.trim().eq_ignore_ascii_case(command))
}

fn set_command(p: &mut RibbonPanel, tool: &Tool, show: bool) {
    if show {
        if p.tools.len() < MAX_TOOLS && !has_command(p,tool.1) {
            p.tools.push(RibbonTool::from_tool(tool,false));
        }
    } else {
        p.tools.retain(|t| !t.button.command.trim().eq_ignore_ascii_case(tool.1));
    }
}

fn command_picker(ui: &mut Ui, p: &mut RibbonPanel, family: Family) {
    let candidates = related(family);
    if candidates.is_empty() { ui.small("No registered commands in this group"); return; }
    egui::ScrollArea::vertical().id_salt(("ribbon_add_commands",p.id,family.label())).max_height(310.0).show(ui, |ui| {
        for tool in &candidates {
            let mut show = has_command(p,tool.1);
            let response = ui.add_enabled(show || p.tools.len() < MAX_TOOLS,
                egui::Checkbox::new(&mut show, tool.2)).on_hover_text(tool.1);
            if response.changed() { set_command(p,tool,show); }
        }
    });
    if p.tools.len() >= MAX_TOOLS { ui.small("Panel is full; uncheck a command first."); }
}

fn panel_menu(ui: &mut Ui, p: &mut RibbonPanel) {
    ui.strong(&p.title);
    if p.shared_tools {
        ui.small("Shared personal commands");
        if ui.button("Edit My Tools...").clicked() { p.edit_requested = true; ui.close(); }
    } else {
        let family = p.family.unwrap_or_else(|| infer_family(p));
        if !SelectorKind::for_family(family).is_empty() {
            ui.checkbox(&mut p.show_selectors,"Show live drawing selectors");
            ui.separator();
        }
        ui.small("Add / remove commands");
        if family != Family::All { command_picker(ui,p,family); }
        ui.menu_button(if family == Family::All { "Choose command group..." } else { "Other command groups..." }, |ui| {
            for group in Family::ALL {
                if group != Family::All && group != family {
                    ui.menu_button(group.label(), |ui| command_picker(ui,p,group));
                }
            }
        });
        if ui.button("Customize this panel...").clicked() { p.edit_requested = true; ui.close(); }
    }
    ui.separator();
    ui.menu_button("Dock / float / hide", |ui| {
        for place in Place::PANEL {
            if ui.selectable_label(p.place == place,place.label()).clicked() { p.place = place; ui.close(); }
        }
    });
}

/// One geometry calculation for every panel. Consecutive compact tools occupy
/// three equal rows, and a large tool starts a new column. Unlike nested Ui
/// layouts, no text width or partial column can change the vertical baseline.
fn grid_slots(tools: &[RibbonTool]) -> (Vec<Rect>, f32) {
    layout_slots(tools.iter().map(|t| t.large))
}

fn layout_slots(flags: impl Iterator<Item = bool>) -> (Vec<Rect>, f32) {
    let mut slots = Vec::with_capacity(flags.size_hint().0);
    let mut x = 0.0f32;
    let mut row = 0usize;
    let mut width = 0.0f32;
    for large in flags {
        if large {
            if row != 0 { x += SMALL + GAP; row = 0; }
            let rect = Rect::from_min_size(pos2(x,0.0),vec2(LARGE,BODY_HEIGHT));
            width = rect.right();
            slots.push(rect);
            x += LARGE + GAP;
        } else {
            let rect = Rect::from_min_size(pos2(x,row as f32 * (SMALL + GAP)),vec2(SMALL,SMALL));
            width = rect.right();
            slots.push(rect);
            row += 1;
            if row == ROWS { row = 0; x += SMALL + GAP; }
        }
    }
    (slots,width)
}

fn fitted_text(painter: &egui::Painter, rect: Rect, label: &str, color: egui::Color32) {
    let font = crate::theme::small();
    let label = label.to_owned();
    let mut shortened = label.clone();
    if painter.layout_no_wrap(label.clone(),font.clone(),color).size().x > rect.width() {
        loop {
            if shortened.pop().is_none() { shortened.clear(); break; }
            let candidate = format!("{shortened}…");
            if painter.layout_no_wrap(candidate.clone(),font.clone(),color).size().x <= rect.width() {
                shortened = candidate;
                break;
            }
        }
    }
    painter.with_clip_rect(rect).text(rect.center(),Align2::CENTER_CENTER,shortened,font,color);
}

#[derive(Clone, Copy)]
struct ToolState {
    commands: bool,
    points: bool,
    selected_snap: Option<u32>,
}

impl ToolState {
    fn read(app: &crate::CadApp) -> Self {
        Self {
            commands: super::can_start(app),
            points: object_snaps::ready(app),
            selected_snap: app.session.snap_override(),
        }
    }
}

fn snap_override(command: &str) -> Option<(u32, &'static str)> {
    if !command.starts_with('_') { return None; }
    object_snaps::BUTTONS.iter().copied().find(|(_, id)| command.eq_ignore_ascii_case(id))
}

fn activate_tool(app: &mut crate::CadApp, command: &str) {
    if let Some((_, id)) = snap_override(command) {
        object_snaps::choose(app, id);
    } else {
        super::activate(app, command);
    }
}

fn ribbon_tool_at(ui: &mut Ui, rect: Rect, index: usize, tool: &RibbonTool, ready: ToolState, clicked: &mut Option<String>) {
    let item = &tool.button;
    let snap = snap_override(item.command.trim());
    let tip = if let Some((mode, id)) = snap {
        let key = if mode == cadcraft_engine::snap::mode::END { "END".into() } else { id[1..].to_ascii_uppercase() };
        format!("{} ({key}) · Next point only", item.label)
    } else {
        super::command_tip(&item.label, &item.command)
    };
    let enabled = item.valid() && if snap.is_some() { ready.points } else { ready.commands };
    let selected = snap.map(|(mode, _)| ready.selected_snap == Some(mode));
    let mut cell = ui.new_child(egui::UiBuilder::new().id_salt(("ribbon_cell",index)).max_rect(rect));
    cell.set_clip_rect(ui.clip_rect().intersect(rect));
    cell.add_enabled_ui(enabled, |ui| {
        let response = ui.interact(rect,ui.id().with("button"),Sense::click());
        let t = crate::theme::Tokens::ribbon();
        if response.hovered() || response.has_focus() {
            ui.painter().rect_filled(rect.shrink(1.0), 4.0, t.control_hover);
        }
        if response.has_focus() {
            ui.painter().rect_stroke(rect.shrink(1.0), 4.0, egui::Stroke::new(1.25, t.icon_accent), egui::StrokeKind::Inside);
        }
        let icon_rect = if tool.large {
            Rect::from_center_size(pos2(rect.center().x,rect.top()+22.0),vec2(35.0,35.0))
        } else {
            Rect::from_center_size(rect.center(),vec2(22.0,22.0))
        };
        if let Some((mode, _)) = snap.filter(|_| tool.auto_icon) {
            object_snaps::symbol(ui, icon_rect, mode, enabled, selected == Some(true), t);
        } else {
            icons::paint_with_tokens(ui.painter(), icon_rect, tool.icon(), !enabled, t);
        }
        if selected == Some(true) {
            ui.painter().rect_stroke(rect.shrink(1.0), 3.0, egui::Stroke::new(1.5, t.icon_accent), egui::StrokeKind::Inside);
        }
        if tool.large {
            let label_rect = Rect::from_min_max(pos2(rect.left()+2.0,rect.top()+47.0),pos2(rect.right()-2.0,rect.bottom()-3.0));
            let color = if enabled { t.text } else { t.text_faint };
            let label = item.label.as_str();
            if let Some((first, second)) = label.rsplit_once(' ') {
                let mid = rect.bottom() - 16.0;
                fitted_text(ui.painter(), Rect::from_min_max(pos2(label_rect.left(),mid-15.0),pos2(label_rect.right(),mid)), first, color);
                fitted_text(ui.painter(), Rect::from_min_max(pos2(label_rect.left(),mid),pos2(label_rect.right(),mid+15.0)), second, color);
            } else {
                fitted_text(ui.painter(), label_rect, label, color);
            }
        }
        icons::describe_control(ui,&response,&tip,selected,false);
        if response.on_hover_text(&tip).clicked() && enabled {
            *clicked = Some(item.command.trim().to_owned());
        }
    });
}

#[derive(Clone, Copy, Default)]
struct Fit {
    compact: bool,
    selector_reduction: f32,
    spare: f32,
}

fn panel_kinds(p: &RibbonPanel) -> &'static [SelectorKind] {
    if p.show_selectors && !p.shared_tools {
        SelectorKind::for_family(p.family.unwrap_or_else(|| infer_family(p)))
    } else { &[] }
}

impl Fit {
    fn selector_width(self) -> f32 { if self.compact { 142.0 } else { SELECTOR_WIDTH - self.selector_reduction } }
    fn width(self, body: f32, selectors: bool) -> f32 {
        let extra = if selectors { self.selector_width() + PADDING } else { 0.0 };
        (body + extra + 2.0 * PADDING).max(if self.compact { 88.0 } else { 104.0 }) + self.spare
    }
}

const PANEL_GAP: f32 = 3.0;

fn fit_tab(tab: &RibbonTab, shared: usize, available: f32) -> Fit {
    let mut fit = Fit::default();
    for compact in [false, true] {
        fit.compact = compact;
        let mut used = 0.0;
        let mut count = 0;
        let mut automatic = 0;
        let mut automatic_selectors = 0;
        for p in tab.panels.iter().filter(|p| p.place == Place::Ribbon) {
            let body = if p.shared_tools {
                layout_slots((0..shared).map(|_| false)).1
            } else {
                layout_slots(p.tools.iter().map(|t| t.large && !compact)).1
            };
            if count > 0 { used += PANEL_GAP; }
            let selectors = !panel_kinds(p).is_empty();
            if let Some(width) = p.width {
                let small = if p.shared_tools { body } else { layout_slots(p.tools.iter().map(|_| false)).1 };
                used += bounded_width(width, small, selectors);
            } else {
                used += fit.width(body, selectors);
                automatic += 1;
                if selectors { automatic_selectors += 1; }
            }
            count += 1;
        }
        // Shorten automatic selector fields before shrinking the command icons. The
        // popup retains its own width and manually resized panels keep their dimensions.
        if !compact && used > available && automatic_selectors > 0 {
            let reduction = ((used - available) / automatic_selectors as f32).ceil();
            if reduction <= SELECTOR_WIDTH - MIN_SELECTOR_WIDTH {
                fit.selector_reduction = reduction;
                used -= reduction * automatic_selectors as f32;
            }
        }
        if used <= available {
            if count >= 4 && automatic > 0 { fit.spare = ((available - used) / automatic as f32).floor().min(68.0); }
            break;
        }
    }
    fit
}

// Drag state is per egui context. Commit only after all panels (including
// floaters) have rendered so a moved tool never runs twice in one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
enum DropTarget {
    Edge(Place),
    Ribbon(Option<(u32, bool)>),
    Float(egui::Pos2),
}

fn drop_target(screen: Rect, top: Option<Rect>, at: egui::Pos2,
               over: Option<(u32, bool)>) -> Option<DropTarget> {
    if !screen.contains(at) { return None; }
    if let Some(neighbor) = over { return Some(DropTarget::Ribbon(Some(neighbor))); }
    let threshold = 50.0_f32.min(screen.width() / 4.0).min(screen.height() / 4.0);
    if at.y <= screen.top() + threshold { return Some(DropTarget::Edge(Place::Top)); }
    if top.is_some_and(|r| r.contains(at)) { return Some(DropTarget::Ribbon(None)); }
    if at.y >= screen.bottom() - threshold - 30.0 { return Some(DropTarget::Edge(Place::Bottom)); }
    if at.x <= screen.left() + threshold { return Some(DropTarget::Edge(Place::Left)); }
    if at.x >= screen.right() - threshold { return Some(DropTarget::Edge(Place::Right)); }
    Some(DropTarget::Float(at))
}

fn relocate(r: &mut RibbonPrefs, id: u32, target: DropTarget) {
    let Some((ti, pi)) = r.tabs.iter().enumerate().find_map(|(i, tab)|
        tab.panels.iter().position(|p| p.id == id).map(|j| (i, j))) else { return };
    match target {
        DropTarget::Edge(edge) => r.tabs[ti].panels[pi].place = edge,
        DropTarget::Float(_) => r.tabs[ti].panels[pi].place = Place::Floating,
        DropTarget::Ribbon(over) => {
            let target = over.and_then(|(neighbor, _)| r.tabs.iter().position(|t| t.panels.iter().any(|p| p.id == neighbor)))
                .or_else(|| r.tabs.iter().position(|t| t.id == r.active))
                .unwrap_or(ti);
            let pi = if target == ti {
                pi
            } else {
                if r.tabs[target].panels.len() >= MAX_PANELS { return; }
                let moved = r.tabs[ti].panels.remove(pi);
                r.tabs[target].panels.push(moved);
                r.tabs[target].panels.len() - 1
            };
            let tab = &mut r.tabs[target];
            tab.panels[pi].place = Place::Ribbon;
            r.active = tab.id;
            r.collapsed = false;
            if let Some((neighbor, after)) = over
                && neighbor != id
                && let Some(j) = tab.panels.iter().position(|p| p.id == neighbor)
            {
                let p = tab.panels.remove(pi);
                let insertion = j + usize::from(after) - usize::from(pi < j);
                tab.panels.insert(insertion, p);
            }
        }
    }
}

fn grip(ui: &mut Ui, p: &RibbonPanel, rect: Rect, vertical: bool) {
    let response = ui.interact(rect, ui.id().with(("panel-grip", p.id)), Sense::drag())
        .on_hover_cursor(egui::CursorIcon::Grab)
        .on_hover_text(format!("Drag {} to a window edge, the ribbon or a floating position", p.title));
    let color = if response.hovered() || response.dragged() {
        crate::theme::Tokens::ribbon().icon
    } else { crate::theme::Tokens::ribbon().text_dim };
    for i in -1..=1 {
        let offset = i as f32 * 4.0;
        let delta = if vertical { vec2(0.0, offset) } else { vec2(offset, 0.0) };
        ui.painter().circle_filled((if rect.width() > 42.0 { pos2(rect.left()+8.0, rect.center().y) } else { rect.center() }) + delta, 1.15, color);
    }
    if response.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("cc-moving-panel"), p.id));
    }
}

fn finish_drag(ctx: &egui::Context, r: &mut RibbonPrefs) {
    let key = egui::Id::new("cc-moving-panel");
    let Some(id) = ctx.data_mut(|d| d.get_temp::<u32>(key)) else { return };
    let (released, cancel, held) = ctx.input(|i| (i.pointer.button_released(egui::PointerButton::Primary),
        i.key_pressed(egui::Key::Escape), i.pointer.primary_down()));
    if cancel || released || !held {
        ctx.data_mut(|d| d.remove::<u32>(key));
        if cancel || !released { return; }
    }
    let Some(at) = ctx.pointer_interact_pos() else { return };
    let screen = ctx.content_rect();
    let top = ctx.data_mut(|d| d.get_temp::<Rect>(egui::Id::new("cc-ribbon-top")));
    let over = ctx.data_mut(|d| d.get_temp::<(u32,bool)>(egui::Id::new("cc-ribbon-neighbor")));
    let Some(target) = drop_target(screen, top, at, over) else { return };
    if released {
        relocate(r, id, target);
        if let DropTarget::Float(pos) = target {
            let origin = pos2((pos.x - 48.0).max(screen.left()), (pos.y - PANEL_HEIGHT).max(screen.top()));
            ctx.data_mut(|d| d.insert_temp(egui::Id::new(("cc-float-origin",id)), origin));
        }
        ctx.request_repaint();
        return;
    }
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, key));
    let mut preview = screen;
    let label = match target {
        DropTarget::Edge(Place::Left) => { preview.max.x = screen.left()+SIDE_WIDTH; "Dock left" }
        DropTarget::Edge(Place::Right) => { preview.min.x = screen.right()-SIDE_WIDTH; "Dock right" }
        DropTarget::Edge(Place::Bottom) => { preview.min.y = screen.bottom()-SIDE_WIDTH-30.0; preview.max.y -= 30.0; "Dock bottom" }
        DropTarget::Edge(_) => { preview.max.y = screen.top()+PANEL_HEIGHT; "Dock top" }
        DropTarget::Ribbon(neighbor) => {
            if let Some(rect) = top { preview = rect; }
            if neighbor.is_some() { "Insert in ribbon" } else { "Return to ribbon" }
        }
        DropTarget::Float(_) => { preview = Rect::from_center_size(at, vec2(170.0, 56.0)); "Float panel" }
    };
    painter.rect_filled(preview, 2.0, egui::Color32::from_rgba_unmultiplied(200,200,200,65));
    painter.rect_stroke(preview, 2.0, egui::Stroke::new(2.0, crate::theme::Tokens::ribbon().icon_accent), egui::StrokeKind::Inside);
    let tip = pos2(at.x.clamp(screen.left()+screen.width().min(170.0)*0.5,
        screen.right()-screen.width().min(170.0)*0.5), (at.y-22.0).max(screen.top()+18.0));
    painter.rect_filled(Rect::from_center_size(tip, vec2(154.0, 26.0)), 4.0, egui::Color32::from_rgb(45,45,45));
    painter.text(tip, Align2::CENTER_CENTER, label, egui::FontId::proportional(13.0), egui::Color32::WHITE);
}

fn min_width(small: f32, selectors: bool) -> f32 {
    (small + 2.0*PADDING + if selectors { MIN_SELECTOR_WIDTH + PADDING } else { 0.0 }).max(80.0)
}

fn bounded_width(width: f32, small: f32, selectors: bool) -> f32 {
    width.clamp(min_width(small,selectors), 4096.0)
}

fn resize_edge(ui: &mut Ui, rect: Rect, saved: &mut Option<f32>, min: f32) {
    let x = rect.right()-2.0;
    let handle = Rect::from_min_max(pos2(x-3.0,rect.top()),pos2(x+2.0,rect.bottom()-FOOTER_HEIGHT));
    let response = ui.interact(handle, ui.id().with("resize-panel"), Sense::click_and_drag())
        .on_hover_cursor(egui::CursorIcon::ResizeHorizontal)
        .on_hover_text("Drag to resize · double-click for automatic width");
    if response.double_clicked() {
        *saved = None;
    } else if response.dragged() {
        *saved = Some((rect.width()+response.drag_delta().x).round().clamp(min,4096.0));
        ui.ctx().request_repaint();
    }
    let t = crate::theme::Tokens::ribbon();
    let highlight = response.dragged() || response.hovered();
    let half = if highlight { handle.height()*0.46 } else { 8.0 };
    let y = handle.center().y;
    ui.painter().line_segment([pos2(x,y-half),pos2(x,y+half)],
        egui::Stroke::new(2.0,if highlight {t.text} else {t.control_hover}));
}

fn panel_surface(painter: &egui::Painter, rect: Rect, footer: f32, t: crate::theme::Tokens) {
    // An inset caption rule divides the controls without boxing in each group.
    painter.rect_filled(rect, 5.0, t.panel);
    painter.line_segment(
        [pos2(rect.left() + PADDING, footer), pos2(rect.right() - PADDING, footer)],
        egui::Stroke::new(1.0, t.chrome),
    );
}

fn workspace_panel(ui: &mut Ui, controls: &mut super::Controls, saved: &mut Option<f32>, ready: bool) {
    ui.push_id("aks-view-workspace", |ui| {
        let t = crate::theme::Tokens::ribbon();
        let width = saved.unwrap_or(374.0).clamp(348.0,4096.0);
        let (rect,_) = ui.allocate_exact_size(vec2(width,PANEL_HEIGHT),Sense::hover());
        let footer = rect.bottom()-FOOTER_HEIGHT;
        panel_surface(ui.painter(), rect, footer, t);
        fitted_text(ui.painter(),Rect::from_min_max(pos2(rect.left(),footer),rect.max),"Workspace",t.text_dim);
        let step = (width-14.0)/3.0;
        for i in 0..3 {
            let origin = rect.min + vec2(6.0+step*i as f32,PADDING);
            let bounds = Rect::from_min_size(origin,vec2(step-3.0,BODY_HEIGHT));
            let mut col = ui.new_child(egui::UiBuilder::new().id_salt(("ws",i)).max_rect(bounds)
                .layout(egui::Layout::top_down(egui::Align::Min)));
            col.spacing_mut().item_spacing.y = 2.0;
            col.spacing_mut().interact_size.y = 23.0;
            match i {
                0 => {
                    controls.layout_menu(&mut col);
                    if col.button("My Tools…").clicked() { controls.tools = true; }
                    if col.button("Customize…").on_hover_text("Customize ribbon").clicked() { controls.edit = true; }
                }
                1 => {
                    super::theme_choices(&mut col,&mut controls.theme);
                    col.checkbox(&mut controls.axes, "X/Y axes");
                    let defaults = col.menu_button("Defaults", |ui| controls.defaults(ui));
                    if defaults.inner.is_none() { controls.confirm = false; }
                }
                _ => {
                    if col.button("Ribbon panels…").clicked() { controls.edit = true; }
                    if col.add_enabled(ready,egui::Button::new("Snap settings…")).clicked() { controls.drafting = true; }
                    if col.button("All snaps on").clicked() { controls.all = true; }
                }
            }
        }
        resize_edge(ui,rect,saved,348.0);
    });
}

fn panel(ui: &mut Ui, fit: Fit, p: &mut RibbonPanel, shared: &[CommandButton], choices: DrawingChoices<'_>, ready: ToolState, clicked: &mut Option<String>, changed: &mut Option<SelectorChange>) {
    ui.push_id(p.id, |ui| {
        let mut tools: Vec<RibbonTool> = if p.shared_tools {
            shared.iter().cloned().map(|button| RibbonTool { button, large: false, auto_icon: false }).collect()
        } else { p.tools.clone() };
        let kinds = panel_kinds(p);
        let selectors = !kinds.is_empty();
        let small = layout_slots(tools.iter().map(|_| false)).1;
        let minimum = min_width(small,selectors);
        let manual = p.width.map(|w| bounded_width(w,small,selectors));
        let compact = manual.map_or(fit.compact, |w| {
            let natural = grid_slots(&tools).1;
            w < min_width(natural, selectors)
        });
        if compact { for t in &mut tools { t.large = false; } }
        let (slots,body_width) = grid_slots(&tools);
        let width = manual.unwrap_or_else(|| fit.width(body_width, selectors));
        let selector_width = width - body_width - 3.0*PADDING;
        let total_width = body_width + if kinds.is_empty() { 0.0 } else { selector_width + PADDING };
        let (rect,_) = ui.allocate_exact_size(vec2(width,PANEL_HEIGHT),Sense::hover());
        let t = crate::theme::Tokens::ribbon();
        let painter = ui.painter().clone();
        let footer_y = rect.bottom()-FOOTER_HEIGHT;
        panel_surface(&painter, rect, footer_y, t);
        let origin = vec2(rect.center().x - total_width * 0.5, rect.top() + PADDING);
        for (index,(slot,tool)) in slots.into_iter().zip(&tools).enumerate() {
            ribbon_tool_at(ui,slot.translate(origin),index,tool,ready,clicked);
        }
        if !kinds.is_empty() {
            let column = Rect::from_min_size(pos2(origin.x+body_width+PADDING,origin.y),vec2(selector_width,BODY_HEIGHT));
            selector_column(ui,column,kinds,choices,ready.commands,changed);
        }
        if tools.is_empty() && kinds.is_empty() {
            fitted_text(&painter,Rect::from_min_max(rect.min,pos2(rect.right(),footer_y)),"Empty panel",t.text_dim);
        }
        resize_edge(ui,rect,&mut p.width,minimum);
        let label_rect = Rect::from_min_max(pos2(rect.left()+4.0,footer_y),pos2(rect.right()-25.0,rect.bottom()));
        grip(ui, p, label_rect, true);
        let mut caption = label_rect;
        caption.min.x += 14.0;
        fitted_text(&painter,caption,&p.title,t.text_dim);
        if p.place == Place::Ribbon
            && let Some(at) = ui.ctx().pointer_interact_pos()
            && ui.clip_rect().intersect(rect).contains(at)
            && let Some(moving) = ui.ctx().data_mut(|d| d.get_temp::<u32>(egui::Id::new("cc-moving-panel")))
            && moving != p.id
        {
            let after = at.x > rect.center().x;
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("cc-ribbon-neighbor"), (p.id, after)));
            let x = if after { rect.right()-1.0 } else { rect.left()+1.0 };
            painter.line_segment([pos2(x,rect.top()), pos2(x,rect.bottom())], egui::Stroke::new(3.0,crate::theme::Tokens::ribbon().icon_accent));
        }
        let menu_rect = Rect::from_min_max(pos2(rect.right()-25.0,footer_y+1.0),pos2(rect.right()-3.0,rect.bottom()-1.0));
        let mut menu = ui.new_child(egui::UiBuilder::new().id_salt("ribbon_panel_menu").max_rect(menu_rect).layout(egui::Layout::top_down(egui::Align::Center)));
        menu.spacing_mut().button_padding = vec2(3.0,1.0);
        panel_options(&mut menu, format!("{} · commands and docking", p.title), |ui| panel_menu(ui, p));
    });
}

fn display_choice(ui: &mut Ui, prefs: &mut RibbonPrefs) {
    ui.horizontal(|ui| {
        ui.label("Display");
        let full = ui.selectable_label(!prefs.icons_only, "Ribbon").clicked();
        let icons = ui.selectable_label(prefs.icons_only, "Icons only").clicked();
        if full || icons {
            prefs.icons_only = icons;
            prefs.collapsed = false;
            // A full panel needs a horizontal surface. Reuse the saved top layout.
            if full && !matches!(prefs.place, Place::Top | Place::Floating) {
                prefs.place = Place::Top;
            }
        }
    });
}

fn ribbon_body(ui: &mut Ui, controls: &mut super::Controls, prefs: &mut RibbonPrefs, shared: &[CommandButton], choices: DrawingChoices<'_>, ready: ToolState, vertical: bool, clicked: &mut Option<String>, changed: &mut Option<SelectorChange>) {
    // Keep the tab strip and controls on a single line. Reserve the right
    // edge for the controls so tabs can scroll without hiding the menu.
    let width = ui.available_width();
    ui.allocate_ui_with_layout(vec2(width, 26.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.menu_button("⋯", |ui| {
            ui.menu_button("Workspace", |ui| controls.fallback(ui));
            display_choice(ui, prefs);
            if ui.button("Customize Ribbon...").clicked() { prefs.editor_open = true; ui.close(); }
            ui.separator();
            for p in Place::WHOLE {
                if ui.selectable_label(prefs.place == p, p.label()).clicked() { prefs.place = p; ui.close(); }
            }
        }).response.on_hover_text("Ribbon settings and docking");
        let label = if prefs.collapsed { "Expand ribbon" } else { "Collapse ribbon" };
        let toggle = ui.add(egui::Button::new("").min_size(vec2(22., 22.)).frame(false));
        chevron(ui, toggle.rect, !prefs.collapsed, toggle.hovered() || toggle.has_focus());
        icons::describe_control(ui, &toggle, label, None, false);
        if toggle.on_hover_text(label).clicked() { prefs.collapsed = !prefs.collapsed; }
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            egui::ScrollArea::horizontal().id_salt("ribbon_tabs").show(ui, |ui| {
                for tab in &prefs.tabs {
                    let active = prefs.active == tab.id;
                    let response = ui.selectable_label(active, &tab.title);
                    if active {
                        let bounds = response.rect.shrink2(vec2(4.0, 1.0));
                        ui.painter().line_segment(
                            [bounds.left_bottom(), bounds.right_bottom()],
                            egui::Stroke::new(2.0, crate::theme::Tokens::ribbon().icon_accent),
                        );
                    }
                    if response.clicked() || response.double_clicked() { prefs.active = tab.id; }
                    if response.double_clicked() { prefs.collapsed = !prefs.collapsed; }
                }
            });
        });
    });
    if prefs.collapsed { return; }
    let saved = &mut prefs.workspace_width;
    let Some(tab) = prefs.tabs.iter_mut().find(|t| t.id == prefs.active) else { return };
    if prefs.icons_only {
        egui::ScrollArea::horizontal().id_salt(("ribbon_icons", tab.id)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(1., 1.);
                for p in tab.panels.iter_mut().filter(|p| p.place == Place::Ribbon) {
                    side_panel(ui, p, shared, choices, ready, clicked, changed);
                }
            });
        });
        return;
    }
    let view = tab.title.eq_ignore_ascii_case("View");
    if vertical {
        egui::ScrollArea::both().id_salt("ribbon_vertical_body").show(ui, |ui| {
            for p in tab.panels.iter_mut().filter(|p| p.place == Place::Ribbon) { panel(ui,Fit::default(),p,shared,choices,ready,clicked,changed); }
        });
    } else {
        let extra = if view { saved.unwrap_or(374.0).clamp(348.0,4096.0) + PANEL_GAP } else { 0.0 };
        let fit = fit_tab(tab, shared.len(), ui.available_width()-extra);
        egui::ScrollArea::horizontal().id_salt(("ribbon_horizontal_body", tab.id)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = PANEL_GAP;
                if view { workspace_panel(ui,controls,saved,ready.commands); }
                for p in tab.panels.iter_mut().filter(|p| p.place == Place::Ribbon) { panel(ui,fit,p,shared,choices,ready,clicked,changed); }
            });
        });
    }
}

fn ribbon_visuals(ui: &mut Ui) {
    let t = crate::theme::Tokens::ribbon();
    let v = ui.visuals_mut();
    v.override_text_color = Some(t.text);
    v.selection.bg_fill = t.tab_active;
    v.widgets.hovered.weak_bg_fill = t.control_hover;
}

fn dock(place: Place, id: &str, size: f32) -> egui::Panel {
    let id = egui::Id::new(id);
    match place {
        Place::Bottom => egui::Panel::bottom(id),
        Place::Left => egui::Panel::left(id),
        Place::Right => egui::Panel::right(id),
        _ => egui::Panel::top(id),
    }.exact_size(size).resizable(false).frame(egui::Frame::NONE.fill(crate::theme::Tokens::ribbon().chrome))
}

const SIDE_WIDTH: f32 = 38.0;

// Detached side panels act as toolbars, with one icon per row. Keep
// selectors in the panel menu so they cannot widen the drawing gutter.
fn side_panel(ui: &mut Ui, p: &mut RibbonPanel, shared: &[CommandButton], choices: DrawingChoices<'_>,
              ready: ToolState, clicked: &mut Option<String>, changed: &mut Option<SelectorChange>) {
    ui.push_id(p.id, |ui| {
        let vertical = ui.layout().is_vertical();
        let size = if vertical { vec2(30.0, 14.0) } else { vec2(14.0, 28.0) };
        let (handle, _) = ui.allocate_exact_size(size, Sense::hover());
        grip(ui, p, handle, !vertical);
        ui.spacing_mut().item_spacing = vec2(1.0, 1.0);
        panel_options(ui, format!("{} · options and docking", p.title), |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            if let Some(d) = choices && p.show_selectors && !p.shared_tools {
                for &kind in SelectorKind::for_family(p.family.unwrap_or_else(|| infer_family(p))) {
                    let current = kind.current(d);
                    ui.menu_button(format!("{} · {}", kind.label(), current), |ui| {
                        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                            ui.add_enabled_ui(ready.commands, |ui| {
                                property_lists::menu(ui, kind, d, &current, changed);
                            });
                        });
                    });
                }
            }
            panel_menu(ui, p);
        });
        let mut draw = |index, mut tool: RibbonTool| {
            tool.large = false;
            let (rect, _) = ui.allocate_exact_size(vec2(30.0, 28.0), Sense::hover());
            ribbon_tool_at(ui, rect, index, &tool, ready, clicked);
        };
        if p.shared_tools {
            for (i, button) in shared.iter().enumerate() {
                draw(i, RibbonTool { button: button.clone(), large: false, auto_icon: false });
            }
        } else {
            for (i, tool) in p.tools.iter().enumerate() { draw(i, tool.clone()); }
        }
        ui.separator();
    });
}

fn icon_strip(ui: &mut Ui, controls: &mut super::Controls, edge: Place, r: &mut RibbonPrefs, shared: &[CommandButton],
              choices: DrawingChoices<'_>, ready: ToolState, clicked: &mut Option<String>, changed: &mut Option<SelectorChange>) {
    let mut contents = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing = vec2(1.0, 1.0);
        ui.menu_button("☰", |ui| {
            ui.menu_button("Workspace", |ui| controls.fallback(ui));
            ui.spacing_mut().item_spacing = vec2(5.0, 4.0);
            for tab in &r.tabs {
                if ui.selectable_label(r.active == tab.id, &tab.title).clicked() {
                    r.active = tab.id;
                    r.collapsed = false;
                    ui.close();
                }
            }
            ui.separator();
            if ui.button("Show full ribbon at top").clicked() {
                r.icons_only = false;
                r.place = Place::Top;
                r.collapsed = false;
                ui.close();
            }
            if ui.button("Customize Ribbon…").clicked() { r.editor_open = true; ui.close(); }
        }).response.on_hover_text("Ribbon tabs and docking");
        if let Some(tab) = r.tabs.iter_mut().find(|t| t.id == r.active) {
            for p in tab.panels.iter_mut().filter(|p| p.place == Place::Ribbon) {
                side_panel(ui, p, shared, choices, ready, clicked, changed);
            }
        }
    };
    if edge.vertical() {
        egui::ScrollArea::vertical().show(ui, |ui| { ui.vertical_centered(&mut contents); });
    } else {
        egui::ScrollArea::horizontal().show(ui, |ui| { ui.horizontal(&mut contents); });
    }
}

/// The ribbon and detached edge-docked panels are native widgets in the main window.
pub(super) fn docked(app: &mut crate::CadApp, ui: &mut Ui) {
    let ready = ToolState::read(app);
    let choices = drawing_choices(&app.session, app.ui.start_tab);
    let mut changed = None;
    let mut controls = super::Controls::read(app);
    let prefs = &mut app.ui.native_workspaces;
    let shared = &prefs.buttons;
    let ribbon = &mut prefs.ribbon;
    let mut clicked = None;
    ui.ctx().data_mut(|d| {
        d.remove::<Rect>(egui::Id::new("cc-ribbon-top"));
        d.remove::<(u32,bool)>(egui::Id::new("cc-ribbon-neighbor"));
    });
    let place = ribbon.place;
    if Place::EDGES.contains(&place) {
        let size = if place != Place::Top { SIDE_WIDTH } else if ribbon.collapsed { 30.0 } else if ribbon.icons_only { 68.0 } else { 144.0 };
        dock(place, "cc_editable_ribbon", size).show(ui, |ui| {
            ribbon_visuals(ui);
            if place == Place::Top {
                let bounds = ui.max_rect();
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("cc-ribbon-top"), bounds));
                ribbon_body(ui,&mut controls,ribbon,shared,choices,ready,false,&mut clicked,&mut changed);
            } else {
                icon_strip(ui,&mut controls,place,ribbon,shared,choices,ready,&mut clicked,&mut changed);
            }
        });
    }
    for place in Place::EDGES {
        if !ribbon.tabs.iter().any(|t| t.panels.iter().any(|p| p.place == place)) { continue; }
        let id = format!("cc_ribbon_detached_{place:?}");
        dock(place, &id, if place == Place::Top { 124.0 } else { SIDE_WIDTH }).show(ui, |ui| {
            ribbon_visuals(ui);
            if place.vertical() {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        for p in ribbon.tabs.iter_mut().flat_map(|t| &mut t.panels).filter(|p| p.place == place) {
                            side_panel(ui,p,shared,choices,ready,&mut clicked,&mut changed);
                        }
                    });
                });
            } else {
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for p in ribbon.tabs.iter_mut().flat_map(|t| &mut t.panels).filter(|p| p.place == place) {
                            if place == Place::Bottom {
                                side_panel(ui,p,shared,choices,ready,&mut clicked,&mut changed);
                            } else {
                                panel(ui,Fit::default(),p,shared,choices,ready,&mut clicked,&mut changed);
                            }
                        }
                    });
                });
            }
        });
    }
    controls.commit(app);
    if let Some(change) = changed { change.apply(app); }
    else if let Some(command) = clicked { activate_tool(app, &command); }
}

pub(super) fn floating(app: &mut crate::CadApp, ctx: &egui::Context) {
    let ready = ToolState::read(app);
    let choices = drawing_choices(&app.session, app.ui.start_tab);
    let mut changed = None;
    let mut controls = super::Controls::read(app);
    let prefs = &mut app.ui.native_workspaces;
    let shared = &prefs.buttons;
    let ribbon = &mut prefs.ribbon;
    let mut clicked = None;
    if ribbon.place == Place::Floating {
        let mut open = true;
        egui::Window::new("Ribbon").frame(egui::Frame::window(&ctx.global_style()).fill(crate::theme::Tokens::ribbon().chrome)).id(egui::Id::new("cc_floating_ribbon"))
            .open(&mut open).default_width(840.0).resizable(true).show(ctx, |ui| {
                ribbon_visuals(ui);
                ribbon_body(ui,&mut controls,ribbon,shared,choices,ready,false,&mut clicked,&mut changed);
            });
        if !open { ribbon.place = Place::Top; }
    }
    for p in ribbon.tabs.iter_mut().flat_map(|t| &mut t.panels).filter(|p| p.place == Place::Floating) {
        let mut open = true;
        let key = egui::Id::new(("cc-float-origin",p.id));
        let mut window = egui::Window::new(p.title.clone()).frame(egui::Frame::window(&ctx.global_style()).fill(crate::theme::Tokens::ribbon().chrome)).id(egui::Id::new(("cc_floating_ribbon_panel",p.id)));
        if let Some([x, y]) = p.floating_origin {
            window = window.default_pos(pos2(x, y));
        }
        if let Some(pos) = ctx.data_mut(|d| d.get_temp::<egui::Pos2>(key)) {
            ctx.data_mut(|d| d.remove::<egui::Pos2>(key));
            window = window.current_pos(pos);
        }
        let shown = window.open(&mut open).resizable(true).show(ctx, |ui| {
                ribbon_visuals(ui);
                egui::ScrollArea::both().show(ui, |ui| panel(ui,Fit::default(),p,shared,choices,ready,&mut clicked,&mut changed));
            });
        if let Some(shown) = shown {
            let origin = shown.response.rect.min;
            p.floating_origin = Some([origin.x, origin.y]);
        }
        if !open { p.place = Place::Ribbon; }
    }
    finish_drag(ctx, ribbon);
    controls.commit(app);
    if let Some(change) = changed { change.apply(app); }
    else if let Some(command) = clicked { activate_tool(app, &command); }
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
    display_choice(ui, r);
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
        t.panels.push(RibbonPanel { floating_origin: None, width:None,id:next,title:"New panel".into(),place:Place::Ribbon,shared_tools:false,family:Some(Family::All),show_selectors:true,edit_requested:false,tools:Vec::new() });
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
    if !p.shared_tools {
        let mut family = p.family.unwrap_or_else(|| infer_family(p));
        ui.horizontal(|ui| {
            ui.label("Suggested commands:");
            ui.menu_button(family.label(), |ui| {
                for choice in Family::ALL {
                    if ui.selectable_label(family == choice,choice.label()).clicked() { family = choice; ui.close(); }
                }
            });
            ui.menu_button("Add / remove commands...", |ui| {
                if family == Family::All {
                    for group in Family::ALL {
                        if group != Family::All { ui.menu_button(group.label(), |ui| command_picker(ui,p,group)); }
                    }
                } else { command_picker(ui,p,family); }
            });
        });
        p.family = Some(family);
        if !SelectorKind::for_family(family).is_empty() {
            ui.checkbox(&mut p.show_selectors,"Show live drawing selectors");
        }
    }
    ui.small("Command buttons — single command names or loaded AutoLISP commands; large or compact.");
    edit_tools(ui,p);
}

pub(super) fn editor(app: &mut crate::CadApp, ctx: &egui::Context) {
    let prefs = &mut app.ui.native_workspaces;
    let r = &mut prefs.ribbon;
    let mut requested = None;
    for (ti,tab) in r.tabs.iter_mut().enumerate() {
        for (pi,p) in tab.panels.iter_mut().enumerate() {
            if std::mem::take(&mut p.edit_requested) { requested = Some((ti,pi,p.shared_tools)); }
        }
    }
    if let Some((ti,pi,shared)) = requested {
        if shared { prefs.editor_open = true; }
        else { r.selected_tab = ti; r.selected_panel = pi; r.editor_open = true; }
    }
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
    fn snap_panel_moves_across_tabs_and_migrates_only_once() {
        let mut prefs = RibbonPrefs::default();
        let tab = prefs.tabs.iter().position(|tab| tab.title == "View").unwrap();
        let index = prefs.tabs[tab].panels.iter().position(|p| p.title == "Object Snap").unwrap();
        prefs.tabs[tab].panels.remove(index);
        prefs.snap_panel_installed = false;
        prefs.install_snaps(object_snaps::Dock::Hidden);
        let panel = prefs.tabs[tab].panels.last().unwrap();
        assert_eq!(panel.place, Place::Hidden);
        assert_eq!(panel.tools.len(), object_snaps::BUTTONS.len());
        let id = panel.id;
        let neighbor = prefs.tabs[0].panels[0].id;
        relocate(&mut prefs, id, DropTarget::Ribbon(Some((neighbor, true))));
        assert_eq!(prefs.tabs[0].panels[1].id, id);
        assert_eq!(prefs.tabs[0].panels[1].place, Place::Ribbon);
        relocate(&mut prefs, id, DropTarget::Float(pos2(250.0, 160.0)));
        prefs.tabs[0].panels[1].floating_origin = Some([200.0, 100.0]);
        let mut restored: RibbonPrefs = serde_json::from_value(serde_json::to_value(prefs).unwrap()).unwrap();
        restored.sanitize();
        restored.install_snaps(object_snaps::Dock::Top);
        let panel = &restored.tabs[0].panels[1];
        assert_eq!(panel.place, Place::Floating);
        assert_eq!(panel.floating_origin, Some([200.0, 100.0]));
        assert_eq!(restored.tabs.iter().flat_map(|t| &t.panels).filter(|p| p.title == "Object Snap").count(), 1);
    }

    #[test]
    fn ribbon_snaps_answer_a_point_prompt_only() {
        let mut app = crate::CadApp::new(cadcraft_engine::Session::new(), crate::Services::default());
        let old = app.session.settings.osmode;
        activate_tool(&mut app, "_endp");
        assert!(!app.session.prompting());
        app.start("line");
        assert!(ToolState::read(&app).points);
        for &(mode, id) in object_snaps::BUTTONS {
            activate_tool(&mut app, id);
            assert_eq!(ToolState::read(&app).selected_snap, Some(mode));
        }
        app.session.cmdline("0,0").unwrap();
        assert_eq!(app.session.snap_override(), None);
        assert_eq!(app.session.settings.osmode, old);
    }

    #[test]
    fn drop_zones_distinguish_edges_ribbon_and_canvas() {
        let screen = Rect::from_min_size(pos2(0.0,0.0),vec2(1900.0,1000.0));
        let top = Rect::from_min_size(pos2(0.0,70.0),vec2(1900.0,144.0));
        for (pt, edge) in [(pos2(3.0,500.0),Place::Left), (pos2(1895.0,500.0),Place::Right),
                           (pos2(400.0,4.0),Place::Top), (pos2(400.0,945.0),Place::Bottom)] {
            assert_eq!(drop_target(screen,Some(top),pt,None), Some(DropTarget::Edge(edge)));
        }
        let middle = screen.center();
        assert_eq!(drop_target(screen,Some(top),middle,None), Some(DropTarget::Float(middle)));
        assert_eq!(drop_target(screen,Some(top),top.center(),None), Some(DropTarget::Ribbon(None)));
        assert_eq!(drop_target(screen,Some(top),pos2(-2.0,55.0),None),None);
    }

    #[test]
    fn panel_drag_reorders_and_survives_a_restart() {
        let mut r = RibbonPrefs::default();
        let id = r.tabs[0].panels[0].id;
        let next = r.tabs[0].panels[1].id;
        let count = r.tabs[0].panels[0].tools.len();
        relocate(&mut r, id, DropTarget::Edge(Place::Bottom));
        let mut saved: RibbonPrefs = serde_json::from_value(serde_json::to_value(r).unwrap()).unwrap();
        saved.sanitize();
        assert_eq!(saved.tabs[0].panels[0].place, Place::Bottom);
        relocate(&mut saved, id, DropTarget::Ribbon(Some((next,true))));
        assert_eq!(saved.tabs[0].panels[1].id, id);
        assert_eq!(saved.tabs[0].panels[1].tools.len(), count);
        assert_eq!(saved.tabs[0].panels[1].place, Place::Ribbon);
        relocate(&mut saved, id, DropTarget::Ribbon(Some((next,false))));
        assert_eq!(saved.tabs[0].panels[0].id, id);
    }

    #[test]
    fn icons_only_preserves_v9_custom_panels_and_sizes() {
        let mut old = RibbonPrefs::default();
        old.tabs[0].panels[0].width = Some(333.);
        old.tabs[0].panels[0].tools[0].button.label = "Custom".into();
        let mut json = serde_json::to_value(old).unwrap();
        json.as_object_mut().unwrap().remove("iconsOnly");
        let mut restored: RibbonPrefs = serde_json::from_value(json).unwrap();
        restored.sanitize();
        assert!(!restored.icons_only);
        let panels = serde_json::to_value(&restored.tabs).unwrap();
        restored.icons_only = true;
        let mut next: RibbonPrefs = serde_json::from_value(serde_json::to_value(restored).unwrap()).unwrap();
        next.sanitize();
        assert!(next.icons_only);
        assert_eq!(serde_json::to_value(next.tabs).unwrap(), panels);
    }

    #[test]
    fn automatic_icons_distinguish_commands_and_keep_user_overrides() {
        let mut unique = std::collections::HashSet::new();
        for tool in CLIPBOARD.iter().chain(GROUPS).chain(MANAGE) {
            let mut button = RibbonTool::from_tool(tool,false);
            assert_eq!(button.icon(),tool.0, "{}",tool.1);
            assert_ne!(button.icon(), Icon::Gear);
            assert!(unique.insert(button.icon()), "{}",tool.1);
            button.auto_icon = false;
            button.button.picture = Picture::Line;
            assert_eq!(button.icon(), Icon::Line);
        }
    }

    #[test]
    fn manual_width_round_trips_and_protects_the_controls() {
        let mut prefs = RibbonPrefs::default();
        prefs.tabs[0].panels[0].width = Some(245.0);
        let mut restored: RibbonPrefs = serde_json::from_value(serde_json::to_value(prefs).unwrap()).unwrap();
        restored.sanitize();
        assert_eq!(restored.tabs[0].panels[0].width,Some(245.0));
        assert!(bounded_width(10.0,102.0,true) >= 102.0+106.0+3.0*PADDING);
        assert_eq!(bounded_width(275.0,102.0,true),275.0);
    }

    #[test]
    fn stock_tabs_keep_commands_and_only_fold_equivalent_panels() {
        let mut r = RibbonPrefs::default();
        assert!(!r.tabs.iter().any(|t| t.title=="Insert" || t.title=="My Tools"));
        assert!(r.tabs.iter().any(|t| t.title=="Manage" && t.panels.iter().any(|p| p.shared_tools)));
        assert!(r.tabs.iter().any(|t| t.title=="Parametric"));
        let mut block = r.tabs[0].panels.iter().find(|p|p.title=="Block").unwrap().clone();
        block.id = 98;
        block.tools.pop();
        r.tabs.push(RibbonTab{id:99,title:"Insert".into(),panels:vec![block]});
        r.grouped_tabs = false;
        r.sanitize();
        assert!(r.tabs.iter().any(|t|t.id==99));
    }

    #[test]
    fn ribbon_defaults_have_compact_groups() {
        let r = RibbonPrefs::default();
        assert_eq!(r.place, Place::Top);
        assert_eq!(r.tabs[0].title, "Home");
        assert!(r.tabs[0].panels.iter().any(|p| p.title == "Layers"));
        assert!(r.tabs[0].panels[0].tools.iter().any(|t| !t.large));
    }
    #[test]
    fn home_upgrades_once_and_keeps_detached_modify() {
        let mut old = RibbonPrefs::default();
        let home = &mut old.tabs[0];
        home.panels.truncate(5);
        home.panels.swap(2, 3);
        home.panels[1].place = Place::Left;
        let mut json = serde_json::to_value(old).unwrap();
        json.as_object_mut().unwrap().remove("extendedHome");
        let mut restored: RibbonPrefs = serde_json::from_value(json).unwrap();
        restored.sanitize();
        let home = &mut restored.tabs[0];
        assert_eq!(home.panels[1].place, Place::Left);
        assert_eq!(home.panels[2].title, "Annotation");
        assert_eq!(home.panels[3].title, "Layers");
        for title in ["Properties", "Utilities", "Clipboard"] {
            let panel = home.panels.iter().find(|p| p.title == title).unwrap();
            assert!(!panel.tools.is_empty());
            assert!(panel.tools.iter().all(|t| super::super::known(&t.button.command)));
        }
        home.panels.pop();
        let len = home.panels.len();
        restored.sanitize();
        assert_eq!(restored.tabs[0].panels.len(), len);
    }

    #[test]
    fn home_fits_wide_and_compacts_without_changing_saved_tools() {
        let mut prefs = RibbonPrefs::default();
        let home = &mut prefs.tabs[0];
        let original = fit_tab(home, 0, 1875.0);
        assert!(!original.compact);
        home.panels[1].place = Place::Left;
        let detached = fit_tab(home, 0, 1875.0);
        assert!(detached.spare > original.spare);
        assert!(fit_tab(home, 0, 1280.0).compact);
        assert!(home.panels[0].tools[0].large);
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
    fn live_selectors_migrate_without_resetting_custom_layouts() {
        let mut r = RibbonPrefs::default();
        let p = &mut r.tabs[0].panels[2];
        p.title = "My Layers".into();
        p.place = Place::Floating;
        p.show_selectors = false;
        let mut value = serde_json::to_value(&r).unwrap();
        value["tabs"][0]["panels"][3].as_object_mut().unwrap().remove("show_selectors");
        let mut restored: RibbonPrefs = serde_json::from_value(value).unwrap();
        restored.sanitize();
        assert_eq!(restored.tabs[0].panels[2].title,"My Layers");
        assert_eq!(restored.tabs[0].panels[2].place,Place::Floating);
        assert!(!restored.tabs[0].panels[2].show_selectors);
        assert!(restored.tabs[0].panels[3].show_selectors);
        assert_eq!(SelectorKind::for_family(Family::Annotation), &[SelectorKind::Text,SelectorKind::Dimension]);
        assert_eq!(SelectorKind::for_family(Family::Dimension), &[SelectorKind::Dimension]);
    }

    #[test]
    fn selector_reads_active_drawing_and_switches_existing_dimension_style() {
        use serde_json::json;
        let mut app = crate::CadApp::new(cadcraft_engine::Session::new(),crate::Services::default());
        let kind = SelectorKind::Dimension;
        let current = |app: &crate::CadApp| kind.current(app.session.doc().unwrap());
        let original = current(&app);
        assert!(drawing_choices(&app.session, app.ui.start_tab).is_some());
        app.run("dimstyle", json!({"name":"Test 5 1","current":false})).unwrap();
        let count = app.session.doc().unwrap().dim_styles.len();
        assert!(kind.sorted_names(app.session.doc().unwrap()).contains(&"Test 5 1"));

        app.ui.start_tab = true;
        assert!(drawing_choices(&app.session, app.ui.start_tab).is_none());
        apply_selector(&mut app, kind, "Test 5 1");
        assert_eq!(current(&app), original);
        app.ui.start_tab = false;

        apply_selector(&mut app, kind, "Test 5 1");
        assert_eq!(current(&app), "Test 5 1");
        apply_selector(&mut app, kind, "Nonexistent style");
        assert_eq!(current(&app), "Test 5 1");
        assert_eq!(app.session.doc().unwrap().dim_styles.len(), count);

        app.cmd.buffer = "LINE".into();
        apply_selector(&mut app, kind, &original);
        assert_eq!(current(&app), "Test 5 1");
    }

    #[test]
    fn selectors_follow_document_switches_without_copying_styles() {
        use serde_json::json;
        let mut app = crate::CadApp::new(cadcraft_engine::Session::new(), crate::Services::default());
        let kind = SelectorKind::Dimension;
        app.run("dimstyle", json!({"name":"First drawing","current":true})).unwrap();
        app.session.new_drawing(false);
        let initial = kind.current(app.session.doc().unwrap());
        apply_selector(&mut app, kind, "First drawing");
        let second = app.session.doc().unwrap();
        assert_eq!(kind.current(second), initial);
        assert!(!kind.names(second).any(|n| n == "First drawing"));
        app.session.execute("document.switch", &json!({"index":0})).unwrap();
        assert_eq!(kind.current(app.session.doc().unwrap()), "First drawing");
    }

    #[test]
    fn grid_has_equal_rows_and_no_overlap() {
        let small = RibbonTool::from_tool(&(Icon::Line,"line","Line"),false);
        let large = RibbonTool::from_tool(&(Icon::Move,"move","Move"),true);
        let tools = vec![small.clone(),small.clone(),small.clone(),small.clone(),large,small];
        let (slots,width) = grid_slots(&tools);
        assert_eq!(slots[0].top(),0.0);
        assert_eq!(slots[1].top(),SMALL+GAP);
        assert_eq!(slots[2].bottom(),BODY_HEIGHT);
        assert_eq!(slots[3].top(),0.0);
        assert_eq!(slots[4].height(),BODY_HEIGHT);
        assert_eq!(slots[5].top(),0.0);
        assert_eq!(slots[5].right(),width);
        for (i,a) in slots.iter().enumerate() {
            for b in slots.iter().skip(i+1) { assert!(!a.intersects(*b)); }
        }
    }

    #[test]
    fn related_commands_are_distinct_and_can_be_toggled() {
        let draw = related(Family::Draw);
        let modify = related(Family::Modify);
        assert!(draw.iter().any(|t| t.1 == "line"));
        assert!(modify.iter().any(|t| t.1 == "move"));
        assert!(!draw.iter().any(|t| t.1 == "move"));
        for (i,t) in draw.iter().enumerate() {
            assert!(!draw.iter().skip(i+1).any(|other| other.1.eq_ignore_ascii_case(t.1)));
        }
        let mut r = RibbonPrefs::default();
        let p = &mut r.tabs[0].panels[0];
        let line = draw.iter().find(|t| t.1 == "line").unwrap();
        set_command(p,line,false);
        assert!(!has_command(p,"LINE"));
        set_command(p,line,true);
        set_command(p,line,true);
        assert_eq!(p.tools.iter().filter(|t| t.button.command.eq_ignore_ascii_case("line")).count(),1);
    }

    #[test]
    fn category_survives_rename_and_legacy_preferences_migrate() {
        let mut r = RibbonPrefs::default();
        r.tabs[0].panels[0].title = "My drawing tools".into();
        let mut value = serde_json::to_value(&r).unwrap();
        value["tabs"][0]["panels"][1].as_object_mut().unwrap().remove("family");
        let mut restored: RibbonPrefs = serde_json::from_value(value).unwrap();
        restored.sanitize();
        assert_eq!(restored.tabs[0].panels[0].family,Some(Family::Draw));
        assert_eq!(restored.tabs[0].panels[1].family,Some(Family::Modify));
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
