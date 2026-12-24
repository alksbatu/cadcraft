//! CADCraft's icon set, drawn in code (original work, MIT OR Apache-2.0 with the codebase).
//!
//! Icons are line drawings on a 24×24 design grid: light strokes for existing geometry, blue for
//! the geometry a command creates and amber dots for picked points. Green and coral
//! highlight small add/confirm and remove marks without replacing their shapes.

use egui::{Color32, Painter, Pos2, Rect, Stroke, pos2};

use crate::theme::Tokens;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    New,
    Open,
    Save,
    SaveAs,
    Undo,
    Redo,
    Plot,
    Publish,
    PageSetup,
    Preview,
    Import,
    Export,
    Attach,
    Share,
    ZoomWindow,
    Pan,
    Orbit,
    ZoomExtents,
    Properties,
    Blocks,
    Layers,
    Help,
    Line,
    Polyline,
    Circle,
    Arc,
    Rectangle,
    Polygon,
    Ellipse,
    Spline,
    Point,
    XLine,
    Ray,
    Donut,
    RevCloud,
    Hatch,
    Gradient,
    Boundary,
    Region,
    Wipeout,
    Table,
    Text,
    MText,
    Move,
    Copy,
    Rotate,
    Scale,
    Mirror,
    Offset,
    Trim,
    Extend,
    Fillet,
    Chamfer,
    Explode,
    Erase,
    Stretch,
    ArrayRect,
    ArrayPolar,
    Break,
    Join,
    Lengthen,
    MatchProp,
    DimLinear,
    DimAligned,
    DimRadius,
    DimDiameter,
    DimAngular,
    DimArc,
    DimOrdinate,
    DimBaseline,
    DimContinue,
    QDim,
    MLeader,
    AddLeader,
    RemoveLeader,
    AlignLeaders,
    BlockCreate,
    Insert,
    BlockEdit,
    AttDef,
    LayerProps,
    LayerOff,
    LayerIso,
    LayerFreeze,
    LayerLock,
    LayerMatch,
    MakeCurrent,
    LayerPrev,
    Bulb,
    BulbOff,
    Lock,
    Unlock,
    Sun,
    Snowflake,
    Grid,
    Snap,
    Ortho,
    Polar,
    Osnap,
    OTrack,
    Lineweight,
    Transparency,
    Isodraft,
    DynInput,
    QuickProps,
    Gear,
    Annotation,
    Workspace,
    ChevronDown,
    ChevronUp,
    ChevronLeft,
    ChevronRight,
    Plus,
    Switcher,
    Close,
    Search,
    Menu,
    Constraint,
    Coincident,
    Parallel,
    Perpendicular,
    Horizontal,
    Vertical,
    Tangent,
    Concentric,
    Equal,
    Fix,
    Collinear,
    Smooth,
    Symmetric,
    DelConstraint,
    Parameters,
    Measure,
    Distance,
    Area,
    List,
    PickAdd,
    SelectObjects,
    QuickSelect,
    ZoomIn,
    ZoomOut,
    MoveTop,
    MoveUp,
    MoveDown,
    MoveBottom,
    ZoomFit,
    TextStyle,
    DimStyle,
    ClipboardPaste, Scissors, CopySheets, CopyBase, GroupObjects, UngroupObjects,
    AuditDrawing, PurgeUnused, RemoveDuplicates, LoadLisp, EditPolyline, AlignObjects,
}

struct Pen<'a> {
    p: &'a Painter,
    r: Rect,
    w: f32,
    base: Color32,
    acc: Color32,
    pt: Color32,
    positive: Color32,
    remove: Color32,
    surface: Color32,
}

impl Pen<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        let s = self.r.width() / 24.0;
        pos2(self.r.min.x + x * s, self.r.min.y + y * s)
    }
    fn sc(&self) -> f32 {
        self.r.width() / 24.0
    }
    fn st(&self, c: Color32) -> Stroke {
        Stroke::new(self.w, c)
    }
    fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, color: Color32) {
        self.p.line_segment([self.at(x1, y1), self.at(x2, y2)], self.st(color));
    }
    fn l(&self, x1: f32, y1: f32, x2: f32, y2: f32) {
        self.line(x1, y1, x2, y2, self.base);
    }
    fn la(&self, x1: f32, y1: f32, x2: f32, y2: f32) {
        self.line(x1, y1, x2, y2, self.acc);
    }
    fn poly(&self, pts: &[(f32, f32)], closed: bool, c: Color32) {
        let mut v: Vec<Pos2> = pts.iter().map(|(x, y)| self.at(*x, *y)).collect();
        if closed && let Some(f) = v.first().copied() {
            v.push(f);
        }
        self.p.line(v, self.st(c));
    }
    fn c(&self, x: f32, y: f32, r: f32, c: Color32) {
        self.p.circle_stroke(self.at(x, y), r * self.sc(), self.st(c));
    }
    fn fill_c(&self, x: f32, y: f32, r: f32, c: Color32) {
        self.p.circle_filled(self.at(x, y), r * self.sc(), c);
    }
    /// Arc in degrees, counter-clockwise on screen (y up visually).
    fn arc(&self, x: f32, y: f32, r: f32, a0: f32, a1: f32, c: Color32) {
        let n = (((a1 - a0).abs() / 10.0).ceil() as usize).max(2);
        let pts: Vec<Pos2> = (0..=n)
            .map(|i| {
                let a = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians();
                self.at(x + r * a.cos(), y - r * a.sin())
            })
            .collect();
        self.p.line(pts, self.st(c));
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color32) {
        self.poly(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], true, c);
    }
    fn fill_rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color32) {
        self.p.rect_filled(Rect::from_min_max(self.at(x, y), self.at(x + w, y + h)), 0.0, c);
    }
    fn dot(&self, x: f32, y: f32) {
        self.fill_c(x, y, 1.6, self.pt);
    }
    fn tri(&self, pts: [(f32, f32); 3], c: Color32) {
        self.p.add(egui::Shape::convex_polygon(pts.iter().map(|(x, y)| self.at(*x, *y)).collect(), c, Stroke::NONE));
    }
    fn arrow_tip(&self, x: f32, y: f32, dx: f32, dy: f32, c: Color32) {
        let l = (dx * dx + dy * dy).sqrt().max(1e-3);
        let (ux, uy) = (dx / l, dy / l);
        let (nx, ny) = (-uy, ux);
        self.tri([(x, y), (x - ux * 3.0 + nx * 1.4, y - uy * 3.0 + ny * 1.4), (x - ux * 3.0 - nx * 1.4, y - uy * 3.0 - ny * 1.4)], c);
    }
    /// A larger arrowhead than [`Pen::arrow_tip`]: `len` long, `half` wide either side.
    #[allow(clippy::too_many_arguments)]
    fn big_arrow(&self, x: f32, y: f32, dx: f32, dy: f32, len: f32, half: f32, c: Color32) {
        let l = (dx * dx + dy * dy).sqrt().max(1e-3);
        let (ux, uy) = (dx / l, dy / l);
        let (nx, ny) = (-uy, ux);
        self.tri([(x, y), (x - ux * len + nx * half, y - uy * len + ny * half), (x - ux * len - nx * half, y - uy * len - ny * half)], c);
    }
    fn text(&self, x: f32, y: f32, s: &str, size: f32, c: Color32) {
        self.p.text(self.at(x, y), egui::Align2::CENTER_CENTER, s, egui::FontId::proportional(size * self.sc()), c);
    }
}

/// Paint `icon` into `rect` (square), with `dim` for disabled.
pub fn paint(p: &Painter, rect: Rect, icon: Icon, dim: bool) {
    paint_with_tokens(p, rect, icon, dim, Tokens::get());
}

pub(crate) fn paint_with_tokens(p: &Painter, rect: Rect, icon: Icon, dim: bool, t: Tokens) {
    let alpha = |c: Color32| if dim { c.gamma_multiply(0.4) } else { c };
    let pen = Pen {
        p,
        r: rect,
        w: (rect.width() / 16.0).clamp(1.15, 2.0),
        base: alpha(t.icon),
        acc: alpha(t.icon_accent),
        pt: alpha(t.icon_point),
        positive: alpha(t.icon_positive),
        remove: alpha(t.icon_remove),
        surface: t.panel,
    };
    let (b, a) = (pen.base, pen.acc);
    if paint_workspace(&pen, icon) { return; }
    paint_file_view(&pen, icon, b, a, dim);
    paint_document_tools(&pen, icon, b, a, dim);
    paint_draw_tools(&pen, icon, b, a, dim);
    paint_edit_tools(&pen, icon, b, a, dim);
    paint_dimensions(&pen, icon, b, a, dim);
    paint_block_tools(&pen, icon, b, a, dim);
    paint_layer_tools(&pen, icon, b, a, dim);
    paint_display_toggles(&pen, icon, b, a, dim);
    paint_navigation_controls(&pen, icon, b, a, dim);
    paint_constraints(&pen, icon, b, a, dim);
}

// Command-specific silhouettes on the common 24-unit grid. No symbol fonts.
fn paint_workspace(p: &Pen<'_>, icon: Icon) -> bool {
    let (b,a) = (p.base,p.acc);
    match icon {
        Icon::ClipboardPaste => {
            p.poly(&[(7.,5.),(4.,5.),(4.,22.),(20.,22.),(20.,5.),(17.,5.)],false,b);
            p.rect(8.,2.,8.,5.,p.pt);
            p.la(8.,12.,16.,12.);
            p.la(8.,16.,14.,16.);
        }
        Icon::Scissors => {
            p.c(5.5,17.5,3.3,p.remove);
            p.c(18.5,17.5,3.3,p.remove);
            p.l(8.,15.,20.,3.);
            p.l(16.,15.,4.,3.);
            p.fill_c(12.,11.,1.7,b);
        }
        Icon::CopySheets | Icon::CopyBase => {
            p.poly(&[(6.,16.),(3.,16.),(3.,2.),(15.,2.),(15.,5.)],false,a);
            if icon == Icon::CopySheets {
                p.rect(8.,7.,13.,15.,b);
                p.la(11.,12.,18.,12.);
                p.la(11.,16.,16.,16.);
            } else {
                p.poly(&[(8.,21.),(8.,7.),(20.,7.),(20.,11.)],false,b);
                p.c(17.,17.,3.3,p.pt);
                p.l(11.,17.,23.,17.);
                p.l(17.,11.,17.,23.);
            }
        }
        Icon::GroupObjects => {
            p.rect(2.,2.,20.,20.,b);
            p.fill_rect(5.,5.,6.,6.,a);
            p.c(15.,15.,4.,b);
        }
        Icon::UngroupObjects => {
            p.rect(3.,3.,7.,7.,b);
            p.c(17.5,17.5,4.,b);
            p.la(14.,10.,21.,3.);
            p.big_arrow(21.,3.,1.,-1.,5.,3.,a);
            p.la(10.,14.,3.,21.);
            p.big_arrow(3.,21.,-1.,1.,5.,3.,a);
        }
        Icon::AuditDrawing => {
            p.c(10.,10.,8.,b);
            p.poly(&[(6.,10.),(9.,13.),(14.,7.)],false,p.positive);
            p.l(16.,16.,22.,22.);
            p.l(16.,17.,21.,22.);
        }
        Icon::PurgeUnused => {
            p.line(3., 6., 21., 6., p.remove);
            p.poly(&[(9.,5.),(9.,2.),(15.,2.),(15.,5.)],false,p.remove);
            p.poly(&[(5.,8.),(6.,21.),(18.,21.),(19.,8.)],false,b);
            p.l(10.,10.,10.,18.);
            p.l(14.,10.,14.,18.);
        }
        Icon::RemoveDuplicates => {
            p.la(2.,4.,22.,4.);
            p.la(2.,8.,22.,8.);
            p.l(12.,10.,12.,17.);
            p.big_arrow(12.,18.,0.,1.,5.,4.,b);
            p.l(2.,21.,22.,21.);
        }
        Icon::LoadLisp => {
            p.poly(&[(7.,4.),(2.,10.),(7.,16.)],false,b);
            p.poly(&[(17.,4.),(22.,10.),(17.,16.)],false,b);
            p.la(14.,3.,10.,17.);
            p.l(5.,21.,19.,21.);
        }
        Icon::EditPolyline => {
            p.poly(&[(3.,18.),(9.,5.),(20.,10.)],false,a);
            for (x,y) in [(3.,18.),(9.,5.),(20.,10.)] { p.fill_rect(x-2.,y-2.,4.,4.,p.pt); }
        }
        Icon::AlignObjects => {
            p.l(3.,21.,21.,21.);
            p.poly(&[(3.,7.),(14.,2.),(17.,7.),(6.,12.)],true,b);
            p.la(18.,10.,18.,18.);
            p.big_arrow(18.,18.,0.,1.,4.,3.,a);
        }
        _ => return false,
    }
    true
}

fn paint_file_view(pen: &Pen<'_>, icon: Icon, b: Color32, a: Color32, dim: bool) {
    use Icon::*;
    match icon {
        New => {
            pen.poly(&[(6.0, 3.0), (15.0, 3.0), (19.0, 7.0), (19.0, 21.0), (6.0, 21.0)], true, b);
            pen.poly(&[(15.0, 3.0), (15.0, 7.0), (19.0, 7.0)], false, a);
        }
        Open => {
            pen.poly(&[(3.0, 6.0), (9.0, 6.0), (11.0, 8.0), (20.0, 8.0), (20.0, 19.0), (3.0, 19.0)], true, b);
            pen.poly(&[(3.0, 19.0), (6.0, 11.0), (22.0, 11.0), (20.0, 19.0)], false, pen.pt);
        }
        Save | SaveAs => {
            pen.poly(&[(4.0, 4.0), (17.0, 4.0), (20.0, 7.0), (20.0, 20.0), (4.0, 20.0)], true, a);
            pen.rect(8.0, 4.0, 8.0, 5.0, b);
            pen.rect(7.0, 13.0, 10.0, 7.0, b);
            if icon == SaveAs {
                // A large pencil across the lower-right corner: body, ferrule line and a filled tip.
                pen.p.add(egui::Shape::convex_polygon(
                    [(12.6, 19.4), (20.6, 11.4), (23.6, 14.4), (15.6, 22.4)].iter().map(|(x, y)| pen.at(*x, *y)).collect(),
                    pen.surface,
                    Stroke::NONE,
                ));
                pen.poly(&[(12.6, 19.4), (20.6, 11.4), (23.6, 14.4), (15.6, 22.4)], true, pen.pt);
                pen.l(19.0, 13.0, 22.0, 16.0);
                pen.tri([(12.6, 19.4), (15.6, 22.4), (10.8, 24.0)], pen.pt);
            }
        }
        Undo | Redo => {
            // CADCraft's own: a step back along the drawing's path. A short straight run with a
            // half-turn above it, the arrowhead at the free end pointing back (Undo: to the
            // left, Redo: mirrored to the right), in the icon colour.
            let m = |x: f32| if icon == Undo { x } else { 24.0 - x };
            let col = if dim { a } else { b };
            // The straight run along the bottom, then a half circle up and back over it.
            let (cx, cy, r) = (13.0_f32, 12.0_f32, 5.0_f32);
            let mut pts: Vec<egui::Pos2> = vec![pen.at(m(6.0), cy + r)];
            pts.extend((0..=20).map(|i| {
                let ang = (-90.0 + 180.0 * i as f32 / 20.0).to_radians();
                pen.at(m(cx + r * ang.cos()), cy - r * ang.sin())
            }));
            pts.push(pen.at(m(7.5), cy - r));
            pen.p.add(egui::Shape::line(pts, Stroke::new(pen.w * 1.8, col)));
            // The arrowhead at the free end, pointing back along the top run.
            let dx = if icon == Undo { -1.0 } else { 1.0 };
            pen.big_arrow(m(5.0), cy - r, dx, 0.0, 5.0, 4.6, col);
        }
        Plot => {
            pen.rect(4.0, 9.0, 16.0, 8.0, b);
            pen.rect(7.0, 4.0, 10.0, 5.0, b);
            pen.rect(7.0, 14.0, 10.0, 7.0, a);
        }
        Preview => {
            // A smaller printer on the left and the magnifier clear of it on the right.
            pen.rect(1.5, 8.0, 12.0, 6.5, b);
            pen.rect(3.8, 4.0, 7.4, 4.0, b);
            pen.rect(3.8, 12.0, 7.4, 6.0, b);
            pen.c(17.5, 13.0, 4.0, a);
            pen.p.line_segment([pen.at(20.4, 15.9), pen.at(23.0, 18.5)], Stroke::new(pen.w * 1.8, a));
        }
        Publish => {
            pen.rect(3.0, 10.0, 13.0, 7.0, b);
            pen.rect(6.0, 6.0, 7.0, 4.0, b);
            pen.rect(9.0, 3.0, 12.0, 9.0, a);
        }
        PageSetup => {
            pen.rect(5.0, 3.0, 12.0, 17.0, b);
            pen.c(17.0, 17.0, 3.0, a);
            pen.fill_c(17.0, 17.0, 1.0, a);
        }
        Import | Export => {
            pen.poly(&[(5.0, 3.0), (14.0, 3.0), (18.0, 7.0), (18.0, 21.0), (5.0, 21.0)], true, b);
            // A large, thick arrow: into the page for Import, out of it for Export.
            let arrow = if icon == Import { pen.positive } else { a };
            let thick = Stroke::new(pen.w * 2.0, arrow);
            if icon == Import {
                pen.p.line_segment([pen.at(0.5, 13.0), pen.at(8.0, 13.0)], thick);
                pen.big_arrow(14.5, 13.0, 1.0, 0.0, 7.0, 5.0, arrow);
            } else {
                pen.p.line_segment([pen.at(9.0, 13.0), pen.at(17.0, 13.0)], thick);
                pen.big_arrow(24.0, 13.0, 1.0, 0.0, 7.0, 5.0, arrow);
            }
        }
        Attach => {
            pen.rect(4.0, 5.0, 16.0, 14.0, b);
            pen.poly(&[(6.0, 17.0), (10.0, 11.0), (13.0, 15.0), (15.0, 13.0), (18.0, 17.0)], false, a);
            pen.c(15.0, 9.0, 1.5, a);
        }
        Share => {
            pen.poly(&[(4.0, 12.0), (20.0, 4.0), (14.0, 20.0), (11.0, 13.0)], true, a);
            pen.l(11.0, 13.0, 20.0, 4.0);
        }
        ZoomWindow => {
            pen.rect(3.0, 3.0, 12.0, 12.0, b);
            pen.c(14.0, 14.0, 4.5, a);
            pen.la(17.5, 17.5, 21.0, 21.0);
        }
        ZoomExtents => {
            pen.c(10.0, 10.0, 6.0, b);
            pen.l(14.5, 14.5, 20.0, 20.0);
            pen.la(7.0, 10.0, 13.0, 10.0);
            pen.la(10.0, 7.0, 10.0, 13.0);
        }
        Pan => {
            pen.poly(
                &[
                    (8.0, 20.0),
                    (5.0, 13.0),
                    (6.0, 11.0),
                    (8.0, 13.0),
                    (8.0, 5.0),
                    (10.0, 4.0),
                    (11.0, 11.0),
                    (11.0, 3.0),
                    (13.0, 3.0),
                    (14.0, 11.0),
                    (14.0, 4.0),
                    (16.0, 4.0),
                    (17.0, 12.0),
                    (17.0, 7.0),
                    (19.0, 7.0),
                    (19.0, 15.0),
                    (16.0, 20.0),
                ],
                true,
                b,
            );
        }
        _ => {}
    }
}

fn paint_document_tools(pen: &Pen<'_>, icon: Icon, b: Color32, a: Color32, _dim: bool) {
    use Icon::*;
    match icon {
        Orbit => {
            pen.c(12.0, 12.0, 4.0, b);
            pen.arc(12.0, 12.0, 9.0, 20.0, 160.0, a);
            pen.arc(12.0, 12.0, 9.0, 200.0, 340.0, a);
            pen.arrow_tip(3.5, 9.5, -0.4, 1.0, a);
        }
        Properties => {
            pen.rect(4.0, 3.0, 16.0, 18.0, b);
            for y in [8.0, 12.0, 16.0] {
                pen.l(7.0, y, 10.0, y);
                pen.la(12.0, y, 17.0, y);
            }
        }
        Blocks => {
            pen.poly(&[(12.0, 3.0), (20.0, 7.0), (12.0, 11.0), (4.0, 7.0)], true, a);
            pen.poly(&[(4.0, 7.0), (4.0, 16.0), (12.0, 20.0), (20.0, 16.0), (20.0, 7.0)], false, b);
            pen.l(12.0, 11.0, 12.0, 20.0);
        }
        Layers | LayerProps => {
            for (k, y) in [5.0f32, 10.0, 15.0].iter().enumerate() {
                let c = if k == 0 { a } else { b };
                pen.poly(&[(3.0, y + 2.0), (12.0, *y - 2.0), (21.0, y + 2.0), (12.0, y + 6.0)], true, c);
            }
        }
        _ => {}
    }
}

fn paint_draw_tools(pen: &Pen<'_>, icon: Icon, b: Color32, a: Color32, dim: bool) {
    use Icon::*;
    match icon {
        Help => {
            pen.c(12.0, 12.0, 9.0, b);
            pen.text(12.0, 12.5, "?", 12.0, a);
        }
        Line => {
            pen.la(4.5, 18.5, 19.5, 5.5);
            for (x, y) in [(4.5, 18.5), (19.5, 5.5)] {
                pen.fill_rect(x - 1.6, y - 1.6, 3.2, 3.2, pen.pt);
            }
        }
        Polyline => {
            let vertices = [(3.5, 18.0), (8.5, 6.0), (15.5, 15.0), (21.0, 8.0)];
            pen.poly(&vertices, false, a);
            for (x, y) in vertices {
                pen.fill_rect(x - 1.4, y - 1.4, 2.8, 2.8, pen.pt);
            }
        }
        Circle => {
            pen.c(12.0, 12.0, 8.5, a);
            pen.l(9.5, 12.0, 14.5, 12.0);
            pen.l(12.0, 9.5, 12.0, 14.5);
        }
        Arc => {
            pen.arc(12.0, 16.0, 9.0, 10.0, 170.0, a);
            pen.dot(3.2, 14.5);
            pen.dot(12.0, 7.0);
            pen.dot(20.8, 14.5);
        }
        Rectangle => {
            pen.rect(3.0, 6.0, 18.0, 12.0, a);
            pen.dot(3.0, 18.0);
            pen.dot(21.0, 6.0);
        }
        Polygon => {
            let pts: Vec<(f32, f32)> = (0..6)
                .map(|i| ((12.0 + 8.5 * (i as f32 * 60.0f32).to_radians().cos()), 12.0 + 8.5 * (i as f32 * 60.0f32).to_radians().sin()))
                .collect();
            pen.poly(&pts, true, a);
            pen.dot(12.0, 12.0);
        }
        Ellipse => {
            let pts: Vec<(f32, f32)> = (0..36)
                .map(|i| (12.0 + 9.0 * (i as f32 * 10.0f32).to_radians().cos(), 12.0 + 5.0 * (i as f32 * 10.0f32).to_radians().sin()))
                .collect();
            pen.poly(&pts, true, a);
            pen.dot(3.0, 12.0);
            pen.dot(21.0, 12.0);
        }
        Spline => {
            let pts: Vec<(f32, f32)> =
                (0..=20).map(|i| (3.0 + 18.0 * i as f32 / 20.0, 12.0 - 6.0 * (i as f32 / 20.0 * std::f32::consts::TAU).sin())).collect();
            pen.poly(&pts, false, a);
            pen.dot(3.0, 12.0);
            pen.dot(7.5, 6.0);
            pen.dot(16.5, 18.0);
            pen.dot(21.0, 12.0);
        }
        Point => {
            pen.dot(12.0, 12.0);
            pen.l(12.0, 5.0, 12.0, 9.0);
            pen.l(12.0, 15.0, 12.0, 19.0);
            pen.l(5.0, 12.0, 9.0, 12.0);
            pen.l(15.0, 12.0, 19.0, 12.0);
        }
        XLine => {
            pen.la(1.0, 22.0, 23.0, 2.0);
            pen.dot(12.0, 12.0);
        }
        Ray => {
            pen.la(5.0, 19.0, 23.0, 3.0);
            pen.dot(5.0, 19.0);
        }
        Donut => {
            pen.c(12.0, 12.0, 8.0, a);
            pen.c(12.0, 12.0, 4.5, a);
            pen.fill_c(12.0, 12.0, 1.0, b);
        }
        RevCloud => {
            for i in 0..6 {
                let ang = i as f32 * 60.0;
                let x = 12.0 + 6.0 * ang.to_radians().cos();
                let y = 12.0 + 6.0 * ang.to_radians().sin();
                pen.arc(x, y, 3.2, -ang - 70.0, -ang + 110.0, a);
            }
        }
        Hatch => {
            pen.rect(3.5, 4.0, 17.0, 16.0, b);
            for (start, end) in [
                ((4.0, 12.0), (11.5, 4.5)),
                ((4.5, 19.5), (19.5, 4.5)),
                ((12.5, 19.5), (20.0, 12.0)),
            ] {
                pen.la(start.0, start.1, end.0, end.1);
            }
        }
        Gradient => {
            for i in 0..9 {
                let c = Color32::from_rgb(40 + i * 22, 80 + i * 16, 160 + i * 9);
                pen.fill_rect(3.0 + i as f32 * 2.0, 3.0, 2.0, 18.0, if dim { c.gamma_multiply(0.4) } else { c });
            }
            pen.rect(3.0, 3.0, 18.0, 18.0, b);
        }
        Boundary => {
            pen.rect(4.0, 4.0, 16.0, 16.0, b);
            pen.c(12.0, 12.0, 6.0, b);
            pen.poly(&[(4.0, 4.0), (20.0, 4.0), (20.0, 20.0), (4.0, 20.0)], true, a);
            pen.dot(6.0, 6.0);
        }
        Region => {
            pen.poly(&[(4.0, 18.0), (6.0, 6.0), (16.0, 4.0), (20.0, 14.0), (12.0, 20.0)], true, a);
            pen.fill_c(12.0, 12.0, 3.0, a.gamma_multiply(0.5));
        }
        Wipeout => {
            pen.rect(3.0, 3.0, 13.0, 13.0, b);
            pen.fill_rect(8.0, 8.0, 13.0, 13.0, pen.surface);
            pen.rect(8.0, 8.0, 13.0, 13.0, a);
        }
        Table => {
            pen.rect(3.0, 4.0, 18.0, 16.0, b);
            pen.fill_rect(3.0, 4.0, 18.0, 4.0, a.gamma_multiply(0.6));
            for y in [8.0, 12.0, 16.0] {
                pen.l(3.0, y, 21.0, y);
            }
            pen.l(9.0, 8.0, 9.0, 20.0);
            pen.l(15.0, 8.0, 15.0, 20.0);
        }
        Text => pen.text(12.0, 12.5, "A", 19.0, a),
        MText => {
            pen.text(9.0, 11.0, "A", 15.0, b);
            pen.la(14.0, 15.0, 21.0, 15.0);
            pen.la(14.0, 18.0, 21.0, 18.0);
            pen.la(14.0, 21.0, 19.0, 21.0);
        }
        _ => {}
    }
}

fn paint_edit_tools(pen: &Pen<'_>, icon: Icon, b: Color32, a: Color32, _dim: bool) {
    use Icon::*;
    match icon {
        Move => {
            pen.la(3.0, 12.0, 21.0, 12.0);
            pen.la(12.0, 3.0, 12.0, 21.0);
            for head in [
                [(6.0, 9.0), (3.0, 12.0), (6.0, 15.0)],
                [(18.0, 9.0), (21.0, 12.0), (18.0, 15.0)],
                [(9.0, 6.0), (12.0, 3.0), (15.0, 6.0)],
                [(9.0, 18.0), (12.0, 21.0), (15.0, 18.0)],
            ] {
                pen.poly(&head, false, a);
            }
        }
        Copy => {
            // Two congruent profiles. The hidden edges stop at the foreground copy.
            pen.poly(&[(7.5, 15.0), (3.0, 15.0), (3.0, 4.0), (12.0, 4.0), (16.0, 8.0)], false, b);
            pen.poly(&[(9.0, 21.0), (9.0, 10.0), (18.0, 10.0), (22.0, 14.0), (22.0, 21.0)], true, a);
        }
        Rotate => {
            // Most of a circle, counter-clockwise, ending in an arrowhead along it.
            pen.arc(12.0, 12.0, 8.0, 50.0, 300.0, a);
            let end = 300f32.to_radians();
            let (px, py) = (12.0 + 8.0 * end.cos(), 12.0 - 8.0 * end.sin());
            let (ux, uy) = (-end.sin(), -end.cos());
            pen.big_arrow(px + ux * 4.5, py + uy * 4.5, ux, uy, 5.5, 3.3, a);
            pen.dot(12.0, 12.0);
        }
        Scale => {
            pen.rect(3.0, 11.0, 10.0, 10.0, b);
            pen.rect(3.0, 3.0, 18.0, 18.0, a);
            pen.la(9.0, 15.0, 18.0, 6.0);
            pen.arrow_tip(19.0, 5.0, 1.0, -1.0, a);
        }
        Mirror => {
            pen.poly(&[(3.0, 18.0), (9.0, 6.0), (9.0, 18.0)], true, b);
            pen.poly(&[(21.0, 18.0), (15.0, 6.0), (15.0, 18.0)], true, a);
            for y in [3.0, 7.0, 11.0, 15.0, 19.0] {
                pen.l(12.0, y, 12.0, y + 2.0);
            }
        }
        Offset => {
            pen.arc(14.0, 18.0, 6.0, 90.0, 180.0, b);
            pen.l(14.0, 12.0, 21.0, 12.0);
            pen.l(8.0, 18.0, 8.0, 22.0);
            pen.arc(14.0, 18.0, 10.0, 90.0, 180.0, a);
            pen.la(14.0, 8.0, 21.0, 8.0);
            pen.la(4.0, 18.0, 4.0, 22.0);
        }
        Trim => {
            // A solid edge terminates at the cutter. Two detached dashes show the offcut.
            pen.l(4.0, 20.0, 18.0, 4.0);
            pen.la(2.5, 10.0, 12.5, 10.0);
            pen.line(15.5, 10.0, 17.5, 10.0, pen.remove);
            pen.line(20.0, 10.0, 22.0, 10.0, pen.remove);
        }
        Extend => {
            pen.l(20.0, 3.0, 20.0, 21.0);
            pen.l(2.0, 13.0, 8.0, 13.0);
            pen.la(9.5, 13.0, 18.0, 13.0);
            pen.poly(&[(14.0, 9.0), (18.0, 13.0), (14.0, 17.0)], false, a);
        }
        Fillet => {
            pen.l(4.0, 20.0, 4.0, 12.0);
            pen.l(12.0, 4.0, 20.0, 4.0);
            pen.arc(12.0, 12.0, 8.0, 90.0, 180.0, a);
        }
        Chamfer => {
            pen.l(4.0, 20.0, 4.0, 10.0);
            pen.l(10.0, 4.0, 20.0, 4.0);
            pen.la(4.0, 10.0, 10.0, 4.0);
        }
        Explode => {
            pen.poly(&[(4.0, 9.0), (9.0, 4.0)], false, a);
            pen.poly(&[(15.0, 4.0), (20.0, 9.0)], false, a);
            pen.poly(&[(20.0, 15.0), (15.0, 20.0)], false, a);
            pen.poly(&[(9.0, 20.0), (4.0, 15.0)], false, a);
            pen.fill_c(12.0, 12.0, 2.0, pen.pt);
        }
        Erase => {
            pen.poly(&[(4.0, 16.0), (13.0, 7.0), (19.0, 13.0), (12.0, 20.0), (8.0, 20.0)], true, pen.remove);
            pen.l(9.0, 11.0, 15.0, 17.0);
            pen.l(8.0, 20.0, 20.0, 20.0);
        }
        Stretch => {
            pen.poly(&[(3.0, 18.0), (3.0, 8.0), (10.0, 8.0)], false, b);
            pen.poly(&[(10.0, 8.0), (20.0, 8.0), (20.0, 18.0), (3.0, 18.0)], false, a);
            for x in [12.0, 15.0, 18.0, 21.0] {
                pen.l(x, 5.0, x + 1.5, 5.0);
            }
        }
        ArrayRect => {
            for i in 0..3 {
                for j in 0..3 {
                    pen.rect(3.0 + i as f32 * 7.0, 3.0 + j as f32 * 7.0, 4.0, 4.0, if i + j == 0 { b } else { a });
                }
            }
        }
        ArrayPolar => {
            pen.dot(12.0, 12.0);
            for i in 0..6 {
                let ang = (i as f32 * 60.0).to_radians();
                pen.c(12.0 + 7.5 * ang.cos(), 12.0 + 7.5 * ang.sin(), 2.0, if i == 0 { b } else { a });
            }
        }
        Break => {
            pen.l(3.0, 12.0, 9.0, 12.0);
            pen.l(15.0, 12.0, 21.0, 12.0);
            pen.dot(9.0, 12.0);
            pen.dot(15.0, 12.0);
        }
        Join => {
            pen.l(3.0, 16.0, 11.0, 8.0);
            pen.la(11.0, 8.0, 21.0, 16.0);
            pen.dot(11.0, 8.0);
        }
        Lengthen => {
            pen.l(3.0, 12.0, 13.0, 12.0);
            pen.la(13.0, 12.0, 20.0, 12.0);
            pen.arrow_tip(21.0, 12.0, 1.0, 0.0, a);
        }
        MatchProp => {
            pen.rect(4.0, 3.0, 14.0, 6.0, pen.pt);
            pen.l(18.0, 6.0, 20.0, 6.0);
            pen.poly(&[(20.0, 6.0), (20.0, 11.0), (11.0, 11.0), (11.0, 14.0)], false, b);
            pen.fill_rect(9.5, 14.0, 3.0, 8.0, b);
        }
        _ => {}
    }
}

fn paint_dimensions(pen: &Pen<'_>, icon: Icon, b: Color32, a: Color32, _dim: bool) {
    use Icon::*;
    match icon {
        DimAligned => {
            // The linear dimension's figure turned 28° counter-clockwise, as an aligned
            // dimension follows a slanted object.
            let (sin, cos) = 28f32.to_radians().sin_cos();
            let r = |x: f32, y: f32| (12.0 + (x - 12.0) * cos + (y - 12.0) * sin, 12.0 - (x - 12.0) * sin + (y - 12.0) * cos);
            let line = |x1: f32, y1: f32, x2: f32, y2: f32, c: Color32| pen.poly(&[r(x1, y1), r(x2, y2)], false, c);
            let (y0, y1) = (9.0, 19.0);
            line(4.0, y1, 4.0, 6.0, b);
            line(20.0, y1, 20.0, 6.0, b);
            line(4.0, y0, 20.0, y0, a);
            let ((ax, ay), (bx, by)) = (r(4.0, y0), r(20.0, y0));
            pen.arrow_tip(ax, ay, -cos, sin, a);
            pen.arrow_tip(bx, by, cos, -sin, a);
        }
        DimLinear | DimBaseline | DimContinue | QDim => {
            let (y0, y1) = (8.0, 18.0);
            pen.l(4.0, y1, 4.0, 5.0);
            pen.l(20.0, y1, 20.0, 5.0);
            pen.la(4.0, y0, 20.0, y0);
            pen.arrow_tip(4.0, y0, -1.0, 0.0, a);
            pen.arrow_tip(20.0, y0, 1.0, 0.0, a);
            match icon {
                DimBaseline => pen.la(4.0, 4.0, 13.0, 4.0),
                DimContinue => {
                    pen.l(12.0, y1, 12.0, 5.0);
                }
                QDim => pen.text(12.0, 15.0, "Q", 7.0, b),
                _ => pen.l(5.5, 18.0, 18.5, 18.0),
            }
        }
        DimRadius => {
            pen.arc(12.0, 14.0, 8.0, 0.0, 180.0, b);
            pen.la(12.0, 14.0, 17.6, 8.4);
            pen.arrow_tip(17.6, 8.4, 1.0, -1.0, a);
            pen.dot(12.0, 14.0);
        }
        DimDiameter => {
            pen.c(12.0, 12.0, 8.0, b);
            pen.la(6.4, 17.6, 17.6, 6.4);
            pen.arrow_tip(6.4, 17.6, -1.0, 1.0, a);
            pen.arrow_tip(17.6, 6.4, 1.0, -1.0, a);
        }
        DimAngular => {
            pen.l(4.0, 20.0, 20.0, 20.0);
            pen.l(4.0, 20.0, 16.0, 6.0);
            pen.arc(4.0, 20.0, 11.0, 0.0, 49.0, a);
        }
        DimArc => {
            pen.arc(12.0, 18.0, 8.0, 20.0, 160.0, b);
            pen.arc(12.0, 18.0, 12.0, 25.0, 155.0, a);
        }
        DimOrdinate => {
            pen.l(4.0, 20.0, 4.0, 4.0);
            pen.l(4.0, 20.0, 20.0, 20.0);
            pen.la(10.0, 20.0, 10.0, 8.0);
            pen.la(16.0, 20.0, 16.0, 11.0);
        }
        MLeader | AddLeader | RemoveLeader | AlignLeaders => {
            pen.la(3.0, 20.0, 10.0, 9.0);
            pen.la(10.0, 9.0, 14.0, 9.0);
            pen.arrow_tip(3.0, 20.0, -0.55, 1.0, a);
            pen.l(15.0, 6.0, 22.0, 6.0);
            pen.l(15.0, 10.0, 21.0, 10.0);
            match icon {
                AddLeader => {
                    pen.line(15., 18., 23., 18., pen.positive);
                    pen.line(19., 14., 19., 22., pen.positive);
                }
                RemoveLeader => pen.line(15., 18., 23., 18., pen.remove),
                AlignLeaders => { pen.l(13.,14.,13.,22.); pen.la(13.,16.,22.,16.); pen.la(13.,20.,19.,20.); }
                _ => {}
            }
        }
        BlockCreate | Insert | BlockEdit | AttDef => {
            pen.poly(&[(9.0, 4.0), (17.0, 8.0), (9.0, 12.0), (1.0, 8.0)], true, b);
            pen.poly(&[(1.0, 8.0), (1.0, 15.0), (9.0, 19.0), (17.0, 15.0), (17.0, 8.0)], false, b);
            match icon {
                BlockCreate => {
                    pen.line(16., 4., 23., 4., pen.positive);
                    pen.line(19.5, 0.8, 19.5, 7.5, pen.positive);
                }
                Insert => {
                    pen.la(14.0, 20.0, 22.0, 20.0);
                    pen.arrow_tip(13.0, 20.0, -1.0, 0.0, a);
                }
                BlockEdit => pen.line(14.0, 22.0, 22.0, 14.0, pen.pt),
                _ => pen.text(19.0, 19.0, "A", 9.0, a),
            }
        }
        _ => {}
    }
}

fn paint_block_tools(pen: &Pen<'_>, icon: Icon, b: Color32, a: Color32, _dim: bool) {
    use Icon::*;
    match icon {
        LayerOff | LayerIso | LayerFreeze | LayerLock | LayerMatch | MakeCurrent | LayerPrev => {
            pen.poly(&[(1.5,7.),(9.,3.),(16.5,7.),(9.,11.)],true,b);
            pen.poly(&[(1.5,11.5),(9.,15.5),(11.,14.5)],false,b);
            let (x,y) = (17.,16.);
            match icon {
                LayerOff => {
                    pen.c(x,y,4.5,b);
                    pen.line(12., 21., 22., 11., pen.remove);
                }
                LayerIso => {
                    pen.poly(&[(11.,16.),(14.,13.),(17.,12.),(20.,13.),(23.,16.),(20.,19.),(17.,20.),(14.,19.)],true,b);
                    pen.fill_c(x,y,1.9,a);
                }
                LayerFreeze => {
                    for (dx,dy) in [(0.,5.8),(5.,3.),(-5.,3.)] {
                        pen.la(x-dx,y-dy,x+dx,y+dy);
                    }
                }
                LayerLock => {
                    pen.rect(13.,15.,8.,7.,pen.pt);
                    pen.arc(17.,15.,3.,0.,180.,pen.pt);
                }
                LayerMatch => { pen.l(12.,14.,22.,14.); pen.la(12.,19.,22.,19.); }
                MakeCurrent => pen.poly(&[(11.,16.),(15.,20.),(22.,11.)],false,pen.positive),
                _ => {
                    pen.arc(x,y,5.,145.,410.,a);
                    pen.big_arrow(12.,14.,-1.,1.,4.,3.,a);
                }
            }
        }
        _ => {}
    }
}

fn paint_layer_tools(pen: &Pen<'_>, icon: Icon, _b: Color32, _a: Color32, dim: bool) {
    let alpha = |c: Color32| if dim { c.gamma_multiply(0.4) } else { c };
    use Icon::*;
    match icon {
        Bulb | BulbOff => {
            let c = if icon == Bulb { Color32::from_rgb(0xf5, 0xd0, 0x3b) } else { Color32::from_rgb(0x70, 0x78, 0x86) };
            pen.fill_c(12.0, 10.0, 6.0, alpha(c));
            pen.fill_rect(9.5, 15.0, 5.0, 4.0, alpha(Color32::from_rgb(0xb0, 0xb4, 0xba)));
        }
        _ => {}
    }
}

fn paint_display_toggles(pen: &Pen<'_>, icon: Icon, b: Color32, _a: Color32, dim: bool) {
    let alpha = |c: Color32| if dim { c.gamma_multiply(0.4) } else { c };
    use Icon::*;
    match icon {
        Lock | Unlock => {
            let c = alpha(Color32::from_rgb(0xe6, 0xb4, 0x3c));
            pen.fill_rect(6.0, 11.0, 12.0, 9.0, c);
            if icon == Lock {
                pen.arc(12.0, 11.0, 4.0, 0.0, 180.0, c);
            } else {
                pen.arc(15.0, 9.0, 4.0, 0.0, 180.0, c);
            }
        }
        Sun => {
            let c = alpha(Color32::from_rgb(0xf5, 0xd0, 0x3b));
            pen.fill_c(12.0, 12.0, 4.0, c);
            for i in 0..8 {
                let ang = (i as f32 * 45.0).to_radians();
                pen.poly(&[(12.0 + 6.0 * ang.cos(), 12.0 + 6.0 * ang.sin()), (12.0 + 9.0 * ang.cos(), 12.0 + 9.0 * ang.sin())], false, c);
            }
        }
        Snowflake => {
            let c = alpha(Color32::from_rgb(0x9f, 0xd4, 0xff));
            for i in 0..3 {
                let ang = (i as f32 * 60.0).to_radians();
                pen.poly(&[(12.0 - 8.0 * ang.cos(), 12.0 - 8.0 * ang.sin()), (12.0 + 8.0 * ang.cos(), 12.0 + 8.0 * ang.sin())], false, c);
            }
        }
        Grid => {
            for k in 0..4 {
                let v = 4.0 + k as f32 * 5.33;
                pen.l(v, 3.0, v, 21.0);
                pen.l(3.0, v, 21.0, v);
            }
        }
        Snap => {
            for i in 0..4 {
                for j in 0..4 {
                    pen.fill_c(4.0 + i as f32 * 5.33, 4.0 + j as f32 * 5.33, 1.0, b);
                }
            }
        }
        Ortho => {
            pen.poly(&[(4.0, 3.0), (4.0, 20.0), (21.0, 20.0)], false, b);
        }
        Polar => {
            pen.l(4.0, 20.0, 21.0, 20.0);
            pen.l(4.0, 20.0, 18.0, 6.0);
            pen.arc(4.0, 20.0, 9.0, 0.0, 45.0, b);
            pen.c(4.0, 20.0, 1.2, b);
        }
        Osnap => {
            pen.rect(7.0, 7.0, 10.0, 10.0, b);
            pen.l(12.0, 2.0, 12.0, 7.0);
            pen.l(12.0, 17.0, 12.0, 22.0);
            pen.l(2.0, 12.0, 7.0, 12.0);
            pen.l(17.0, 12.0, 22.0, 12.0);
        }
        OTrack => {
            pen.rect(9.0, 9.0, 6.0, 6.0, b);
            for x in [2.0, 5.0, 17.0, 20.0] {
                pen.l(x, 12.0, x + 1.5, 12.0);
            }
            for y in [2.0, 5.0, 17.0, 20.0] {
                pen.l(12.0, y, 12.0, y + 1.5);
            }
        }
        Lineweight => {
            for (k, w) in [1.0f32, 2.0, 3.5].iter().enumerate() {
                let y = 6.0 + k as f32 * 6.0;
                pen.p.line_segment([pen.at(3.0, y), pen.at(21.0, y)], Stroke::new(w * pen.sc(), b));
            }
        }
        Transparency => {
            pen.fill_rect(3.0, 3.0, 12.0, 12.0, b.gamma_multiply(0.7));
            pen.fill_rect(9.0, 9.0, 12.0, 12.0, b.gamma_multiply(0.35));
        }
        Isodraft => {
            pen.poly(&[(12.0, 3.0), (20.0, 8.0), (20.0, 17.0), (12.0, 21.0), (4.0, 17.0), (4.0, 8.0)], true, b);
            pen.poly(&[(4.0, 8.0), (12.0, 12.0), (20.0, 8.0)], false, b);
            pen.l(12.0, 12.0, 12.0, 21.0);
        }
        DynInput => {
            pen.rect(3.0, 6.0, 12.0, 7.0, b);
            pen.l(6.0, 9.5, 12.0, 9.5);
            pen.l(17.0, 13.0, 21.0, 21.0);
            pen.l(17.0, 13.0, 17.0, 21.0);
        }
        Gear => {
            // A gear wheel: eight square teeth on a rim, and the hole in the middle.
            let mut outline = Vec::new();
            for i in 0..8 {
                let c = i as f32 * 45.0;
                for (da, rr) in [(-17.0, 7.0), (-11.0, 9.6), (11.0, 9.6), (17.0, 7.0)] {
                    let a = (c + da).to_radians();
                    outline.push(pen.at(12.0 + rr * a.cos(), 12.0 + rr * a.sin()));
                }
            }
            if let Some(f) = outline.first().copied() {
                outline.push(f);
            }
            pen.p.add(egui::Shape::line(outline, Stroke::new(pen.w * 1.2, b)));
            pen.c(12.0, 12.0, 3.2, b);
        }
        Annotation => {
            pen.poly(&[(12.0, 3.0), (21.0, 20.0), (3.0, 20.0)], true, b);
            pen.l(12.0, 9.0, 12.0, 15.0);
            pen.fill_c(12.0, 17.5, 1.0, b);
        }
        Workspace => {
            pen.rect(3.0, 4.0, 18.0, 16.0, b);
            pen.l(9.0, 4.0, 9.0, 20.0);
            pen.l(9.0, 9.0, 21.0, 9.0);
        }
        _ => {}
    }
}

fn paint_navigation_controls(pen: &Pen<'_>, icon: Icon, b: Color32, a: Color32, _dim: bool) {
    use Icon::*;
    match icon {
        ChevronDown => pen.poly(&[(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)], false, b),
        ChevronUp => pen.poly(&[(6.0, 15.0), (12.0, 9.0), (18.0, 15.0)], false, b),
        ChevronLeft => pen.poly(&[(15.0, 6.0), (9.0, 12.0), (15.0, 18.0)], false, b),
        ChevronRight => pen.poly(&[(9.0, 6.0), (15.0, 12.0), (9.0, 18.0)], false, b),
        Plus => {
            pen.l(12.0, 4.0, 12.0, 20.0);
            pen.l(4.0, 12.0, 20.0, 12.0);
        }
        Switcher => {
            for (x, y) in [(3.0, 3.0), (13.0, 3.0), (3.0, 13.0), (13.0, 13.0)] {
                pen.fill_rect(x, y, 8.0, 8.0, if x == 3.0 && y == 3.0 { a } else { b });
            }
        }
        ZoomIn | ZoomOut => {
            pen.c(10.0, 10.0, 7.0, b);
            pen.p.line_segment([pen.at(15.0, 15.0), pen.at(21.5, 21.5)], Stroke::new(pen.w * 2.2, b));
            pen.la(6.5, 10.0, 13.5, 10.0);
            if icon == ZoomIn {
                pen.la(10.0, 6.5, 10.0, 13.5);
            }
        }
        MoveTop | MoveBottom => {
            // A bar at the end the arrow points to.
            let (bar, tip, tail, dir) = if icon == MoveTop { (4.0, 7.0, 21.0, -1.0) } else { (20.0, 17.0, 3.0, 1.0) };
            pen.p.line_segment([pen.at(5.0, bar), pen.at(19.0, bar)], Stroke::new(pen.w * 1.6, a));
            pen.l(12.0, tail, 12.0, tip - 5.0 * dir);
            pen.big_arrow(12.0, tip, 0.0, dir, 6.0, 4.5, b);
        }
        MoveUp | MoveDown => {
            let dir = if icon == MoveUp { -1.0 } else { 1.0 };
            pen.l(12.0, 12.0 - 8.0 * dir, 12.0, 12.0 + 2.0 * dir);
            pen.big_arrow(12.0, 12.0 + 8.0 * dir, 0.0, dir, 7.0, 5.0, b);
        }
        ZoomFit => {
            // Four right-angle corners framing a rectangle.
            let s = Stroke::new(pen.w * 1.6, b);
            for (x, y, dx, dy) in [(3.0, 5.0, 1.0, 1.0), (21.0, 5.0, -1.0, 1.0), (3.0, 19.0, 1.0, -1.0), (21.0, 19.0, -1.0, -1.0)] {
                pen.p.line(vec![pen.at(x + dx * 5.0, y), pen.at(x, y), pen.at(x, y + dy * 4.5)], s);
            }
            pen.rect(8.0, 9.0, 8.0, 6.0, a);
        }
        TextStyle | DimStyle => {
            if icon == TextStyle {
                pen.text(9.5, 10.5, "A", 15.0, b);
            } else {
                pen.l(2.0, 4.0, 2.0, 12.0);
                pen.l(15.0, 4.0, 15.0, 12.0);
                pen.l(2.0, 8.0, 15.0, 8.0);
                pen.arrow_tip(2.0, 8.0, -1.0, 0.0, b);
                pen.arrow_tip(15.0, 8.0, 1.0, 0.0, b);
            }
            // A small gear: the style's settings.
            let mut outline = Vec::new();
            for i in 0..6 {
                let c = i as f32 * 60.0;
                for (da, rr) in [(-20.0, 3.6), (-12.0, 5.0), (12.0, 5.0), (20.0, 3.6)] {
                    let ang = (c + da).to_radians();
                    outline.push(pen.at(17.5 + rr * ang.cos(), 17.5 + rr * ang.sin()));
                }
            }
            if let Some(f) = outline.first().copied() {
                outline.push(f);
            }
            pen.p.add(egui::Shape::line(outline, Stroke::new(pen.w, a)));
            pen.c(17.5, 17.5, 1.5, a);
        }
        Close => {
            pen.l(6.0, 6.0, 18.0, 18.0);
            pen.l(18.0, 6.0, 6.0, 18.0);
        }
        Search => {
            pen.c(10.0, 10.0, 6.0, a);
            pen.l(14.5, 14.5, 20.0, 20.0);
        }
        Menu => {
            for y in [7.0, 12.0, 17.0] {
                pen.l(4.0, y, 20.0, y);
            }
        }
        _ => {}
    }
}

fn paint_constraints(pen: &Pen<'_>, icon: Icon, b: Color32, a: Color32, dim: bool) {
    let alpha = |c: Color32| if dim { c.gamma_multiply(0.4) } else { c };
    use Icon::*;
    match icon {
        Constraint | Fix => {
            pen.fill_rect(7.0, 11.0, 10.0, 9.0, Color32::from_rgb(0xe6, 0xb4, 0x3c));
            pen.arc(12.0, 11.0, 4.0, 0.0, 180.0, Color32::from_rgb(0xe6, 0xb4, 0x3c));
        }
        Collinear => {
            pen.l(3.0, 19.0, 9.0, 15.0);
            pen.la(12.0, 13.0, 21.0, 7.0);
        }
        Smooth => {
            // A line running into an arc without a corner.
            pen.l(3.0, 18.0, 11.0, 18.0);
            pen.arc(11.0, 10.0, 8.0, -90.0, 0.0, a);
            pen.dot(11.0, 18.0);
        }
        Symmetric => {
            pen.poly(&[(9.0, 5.0), (4.0, 12.0), (9.0, 19.0)], false, b);
            pen.poly(&[(15.0, 5.0), (20.0, 12.0), (15.0, 19.0)], false, b);
            for y in [3.0, 9.0, 15.0] {
                pen.la(12.0, y, 12.0, y + 4.0);
            }
        }
        DelConstraint => {
            let lock = alpha(Color32::from_rgb(0xe6, 0xb4, 0x3c));
            pen.fill_rect(3.0, 12.0, 9.0, 8.0, lock);
            pen.arc(7.5, 12.0, 3.5, 0.0, 180.0, lock);
            pen.l(15.0, 13.0, 21.0, 19.0);
            pen.l(21.0, 13.0, 15.0, 19.0);
        }
        Parameters => {
            pen.rect(3.0, 4.0, 18.0, 16.0, b);
            pen.text(12.0, 12.0, "fx", 10.0, a);
        }
        Coincident => {
            pen.l(3.0, 20.0, 12.0, 12.0);
            pen.l(12.0, 12.0, 21.0, 18.0);
            pen.fill_c(12.0, 12.0, 2.5, a);
        }
        Parallel => {
            pen.l(4.0, 18.0, 16.0, 4.0);
            pen.la(9.0, 20.0, 21.0, 6.0);
        }
        Perpendicular => {
            pen.l(4.0, 20.0, 20.0, 20.0);
            pen.la(12.0, 20.0, 12.0, 4.0);
            pen.rect(12.0, 16.0, 4.0, 4.0, b);
        }
        Horizontal => {
            pen.la(3.0, 12.0, 21.0, 12.0);
            pen.dot(3.0, 12.0);
            pen.dot(21.0, 12.0);
        }
        Vertical => {
            pen.la(12.0, 3.0, 12.0, 21.0);
            pen.dot(12.0, 3.0);
            pen.dot(12.0, 21.0);
        }
        Tangent => {
            pen.c(10.0, 13.0, 6.0, b);
            pen.la(3.0, 7.0, 21.0, 7.0);
        }
        Concentric => {
            pen.c(12.0, 12.0, 8.0, b);
            pen.c(12.0, 12.0, 4.0, a);
        }
        QuickProps => {
            // A small palette window with property rows and a pointer.
            pen.rect(3.0, 4.0, 15.0, 13.0, b);
            pen.l(3.0, 7.0, 18.0, 7.0);
            for y in [10.0, 13.0] {
                pen.l(5.0, y, 9.0, y);
                pen.la(11.0, y, 16.0, y);
            }
            pen.poly(&[(15.0, 14.0), (15.0, 22.0), (17.0, 20.0), (19.5, 22.5), (20.5, 21.5), (18.0, 19.0), (21.0, 18.5)], true, b);
        }
        Equal => {
            pen.l(5.0, 9.0, 19.0, 9.0);
            pen.la(5.0, 15.0, 19.0, 15.0);
        }
        Measure | Distance => {
            pen.poly(&[(3.0, 15.0), (21.0, 15.0), (21.0, 20.0), (3.0, 20.0)], true, b);
            for x in [6.0, 9.0, 12.0, 15.0, 18.0] {
                pen.l(x, 15.0, x, 17.5);
            }
            pen.la(3.0, 8.0, 21.0, 8.0);
            pen.arrow_tip(3.0, 8.0, -1.0, 0.0, a);
            pen.arrow_tip(21.0, 8.0, 1.0, 0.0, a);
        }
        Area => {
            pen.poly(&[(4.0, 18.0), (6.0, 5.0), (19.0, 7.0), (20.0, 19.0)], true, a);
            pen.text(12.0, 12.5, "A", 9.0, b);
        }
        List => {
            for y in [6.0, 11.0, 16.0] {
                pen.fill_c(5.0, y, 1.2, a);
                pen.l(8.0, y, 20.0, y);
            }
        }
        PickAdd => {
            // An object box with a plus: picks add to the selection.
            pen.rect(3.0, 3.0, 11.0, 11.0, b);
            pen.la(17.0, 11.0, 17.0, 21.0);
            pen.la(12.0, 16.0, 22.0, 16.0);
        }
        SelectObjects => {
            // A pointer picking an object box.
            pen.rect(12.0, 3.0, 9.0, 9.0, a);
            pen.poly(&[(4.0, 6.0), (4.0, 20.0), (7.5, 16.5), (10.5, 21.5), (12.5, 20.5), (9.5, 15.5), (14.0, 15.0)], true, b);
        }
        QuickSelect => {
            // A filter funnel with a spark.
            pen.poly(&[(3.0, 4.0), (19.0, 4.0), (13.0, 11.0), (13.0, 19.0), (9.0, 17.0), (9.0, 11.0)], true, b);
            pen.poly(&[(20.0, 10.0), (16.5, 15.5), (20.0, 15.5), (17.0, 21.0)], false, a);
        }
        _ => {}
    }
}

/// A shared button interaction with CADCraft's original multicolor icon painting.
pub fn button(ui: &mut egui::Ui, icon: Icon, size: f32, tooltip: &str, selected: bool) -> egui::Response {
    button_bare(ui, icon, size, tooltip, selected).on_hover_text(crate::i18n::t(tooltip))
}

/// [`button`] without its hover text, for callers that show a richer tooltip of their own. CADCraft paints the
/// button in its own colours: transparent, the hover tint, the active-tab fill while selected, and an accent ring
/// inside it while it has keyboard focus.
pub fn button_bare(ui: &mut egui::Ui, icon: Icon, size: f32, tooltip: &str, selected: bool) -> egui::Response {
    const RADIUS: egui::CornerRadius = egui::CornerRadius::same(3);
    let t = Tokens::get();
    let label = crate::i18n::t(tooltip);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, label));
    let fill = if selected {
        t.tab_active
    } else if resp.hovered() {
        t.control_hover.gamma_multiply(0.6)
    } else {
        Color32::TRANSPARENT
    };
    if fill != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, RADIUS, fill);
    }
    // A single tint would erase the blue geometry and orange picked points: the original painter keeps its own
    // colours and its explicit dimming.
    paint(ui.painter(), rect.shrink(size * 0.08), icon, !ui.is_enabled());
    if resp.has_focus() && size > 4.0 {
        ui.painter().rect_stroke(rect.shrink(2.0), RADIUS, Stroke::new(1.0, t.accent), egui::StrokeKind::Inside);
    }
    crate::control::record_widget(ui, &resp, tooltip, "button", Some(selected));
    resp
}

/// Labels and focus outlines for controls whose existing geometry is painted by the app.
/// Pointer focus is opt-in for navigation tabs; drafting buttons keep their command-line flow.
pub fn describe_control(ui: &egui::Ui, response: &egui::Response, label: &str, selected: Option<bool>, tab: bool) {
    let label = crate::i18n::t(label);
    response.widget_info(|| match selected {
        Some(selected) => egui::WidgetInfo::selected(egui::Role::Button, response.enabled(), selected, label),
        None => egui::WidgetInfo::labeled(egui::Role::Button, response.enabled(), label),
    });
    if tab {
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(egui::accesskit::Role::Tab);
            node.clear_toggled();
            if let Some(selected) = selected {
                node.set_selected(selected);
            }
        });
        // A click leaves the keyboard with the drawing (shortcuts such as Ctrl+V and typed
        // commands keep working after switching drawings), as the drafting buttons already do.
        // Keyboard focus still shows its outline below when the tab gets it another way.
    }
    if response.has_focus() && response.rect.width() > 4.0 && response.rect.height() > 4.0 {
        ui.painter().rect_stroke(response.rect.shrink(2.0), 2.0, Stroke::new(1.0, Tokens::get().accent), egui::StrokeKind::Inside);
    }
    crate::control::record_widget(ui, response, label, if tab { "tab" } else { "button" }, selected);
}
