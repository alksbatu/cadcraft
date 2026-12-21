//! Windows queues live only in the Plot dialog. Drawing page setups and file plotter
//! definitions remain portable. The companion uses the installed Windows drivers.
use super::{PlotState, plot_params, set_temp, temp};
use crate::CadApp;
use cadcraft_doc::PageSetup;
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, OnceLock};

#[derive(Deserialize)]
struct Queues {
    names: Vec<String>,
    preferred: String,
}

#[derive(Deserialize)]
struct Paper {
    id: String,
    name: String,
    width: f64,
    height: f64,
}

#[derive(Deserialize)]
struct Sheet {
    papers: Vec<Paper>,
    selected: String,
    margins: [f64; 4],
}

impl Sheet {
    fn paper(&self) -> Result<&Paper, String> {
        let p = self.papers.iter().find(|p| p.id == self.selected).ok_or("Unknown printer paper")?;
        let [l, b, r, t] = self.margins;
        if !p.width.is_finite() || !p.height.is_finite() || p.width <= 0. || p.height <= 0.
            || [l,b,r,t].iter().any(|x| !x.is_finite() || *x < 0.)
        {
            return Err("Invalid printer dimensions".into());
        }
        Ok(p)
    }

    fn apply(&self, page: &mut PageSetup) -> Result<(), String> {
        let p = self.paper()?;
        let (w, h) = if page.landscape { (p.height, p.width) } else { (p.width, p.height) };
        let [l, b, r, t] = self.margins;
        if l + r >= w || b + t >= h { return Err("No printable area on this paper".into()); }
        page.device = "None".into();
        page.paper.clone_from(&p.name);
        page.width_mm = p.width;
        page.height_mm = p.height;
        page.margins_mm = self.margins;
        Ok(())
    }
}

type Task<T> = Arc<OnceLock<Result<T, String>>>;

// Queue enumeration, network driver calls and the OS dialog must not block egui.
fn start<T: serde::de::DeserializeOwned + Send + Sync + 'static>(
    ctx: &egui::Context, params: Value, data: String,
) -> Task<T> {
    let task = Arc::new(OnceLock::new());
    let result = Arc::clone(&task);
    let ctx = ctx.clone();
    if let Err(err) = std::thread::Builder::new().name("windows-print".into()).spawn(move || {
        let _ = result.set(request(params, &data));
        ctx.request_repaint();
    }) {
        let _ = task.set(Err(err.to_string()));
    }
    task
}

fn request<T: serde::de::DeserializeOwned>(params: Value, data: &str) -> Result<T, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?.with_file_name("AKSCadPrint.exe");
    let mut child = Command::new(exe)
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW, native print dialog remains visible
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|e| format!("Cannot start AKSCadPrint.exe. Extract the complete ZIP. {e}"))?;
    let write = child.stdin.take().ok_or_else(|| "No printer input stream".to_owned()).and_then(|mut input| {
        writeln!(input, "{params}").and_then(|_| input.write_all(data.as_bytes())).map_err(|e| e.to_string())
    });
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let reply: Value = serde_json::from_slice(&out.stdout).map_err(|_| "Windows printing did not respond. Check the printer driver.")?;
    if let Some(message) = reply["error"].as_str() { return Err(message.to_owned()); }
    write?;
    if !out.status.success() { return Err("Windows printing failed".to_owned()); }
    serde_json::from_value(reply).map_err(|e| format!("Unexpected printer response: {e}"))
}

#[derive(Clone)]
struct Selection {
    name: String,
    original: PageSetup,
    requested: String,
    sheet: Task<Sheet>,
    ready: bool,
}

#[derive(Clone, Default)]
pub(super) struct Printers {
    queues: Option<Task<Queues>>,
    selection: Option<Selection>,
    error: Option<String>,
}

fn query(ctx: &egui::Context, name: &str, paper: &str, page: &PageSetup) -> Task<Sheet> {
    start(ctx, json!({"op":"sheet", "printer":name, "paper":paper,
        "width":page.width_mm, "height":page.height_mm, "landscape":page.landscape}), String::new())
}

impl Printers {
    pub(super) fn failed(&mut self, error: String) { self.error = Some(error); }

    pub(super) fn update(&mut self, ctx: &egui::Context, page: &mut PageSetup) {
        if self.queues.is_none() {
            self.queues = Some(start(ctx, json!({"op":"list"}), String::new()));
        }
        if let Some(sel) = &mut self.selection && !sel.ready && let Some(result) = sel.sheet.get() {
            match result.as_ref().map_err(Clone::clone).and_then(|s| s.apply(page)) {
                Ok(()) => {
                    sel.ready = true;
                    if let Ok(sheet) = result { sel.requested.clone_from(&sheet.selected); }
                }
                Err(e) => self.error = Some(e),
            }
        }
    }

    pub(super) fn name(&self) -> Option<&str> {
        self.selection.as_ref().map(|s| s.name.as_str())
    }

    pub(super) fn ready(&self) -> bool {
        self.selection.as_ref().is_none_or(|s| s.ready)
    }

    pub(super) fn menu(&self, ui: &mut egui::Ui) -> Option<(&'static str, Value)> {
        ui.separator();
        ui.strong("Windows printers");
        match self.queues.as_ref().and_then(|q| q.get()) {
            Some(Ok(list)) => {
                if list.names.is_empty() { ui.label("No installed printers"); }
                for name in &list.names {
                    let label = if name == &list.preferred { format!("{name} (default)") } else { name.clone() };
                    if ui.selectable_label(self.name() == Some(name.as_str()), label).clicked() {
                        ui.close();
                        return Some(("winQueue", json!(name)));
                    }
                }
            }
            Some(Err(e)) => { ui.label(e.as_str()); }
            None => { ui.label("Finding printers…"); }
        }
        if ui.button("Refresh printers").clicked() {
            ui.close();
            return Some(("winRefresh", Value::Null));
        }
        None
    }

    pub(super) fn paper_row(&self, ui: &mut egui::Ui, salt: egui::Id) -> Option<(&'static str, Value)> {
        let sel = self.selection.as_ref()?;
        ui.label("Paper size");
        let mut change = None;
        if let Some(Ok(sheet)) = sel.sheet.get() {
            let label = sheet.paper().map(|p| p.name.as_str()).unwrap_or("Unavailable");
            egui::ComboBox::from_id_salt(salt.with("driver_paper")).width(190.).truncate().selected_text(label).show_ui(ui, |ui| {
                for p in &sheet.papers {
                    let label = format!("{}  ·  {:.1} × {:.1} mm", p.name, p.width, p.height);
                    if ui.selectable_label(p.id == sheet.selected, label).clicked() && p.id != sheet.selected {
                        change = Some(("winPaper", json!(p.id)));
                        ui.close();
                    }
                }
            });
        } else {
            ui.label(if sel.sheet.get().is_none() { "Reading printer…" } else { "Unavailable" });
        }
        ui.end_row();
        change
    }

    // Only the paper/device fields are restored. Keep scale, plot style and window edits.
    fn clear(&mut self, page: &mut PageSetup) {
        if let Some(s) = self.selection.take() {
            page.device = s.original.device;
            page.paper = s.original.paper;
            page.width_mm = s.original.width_mm;
            page.height_mm = s.original.height_mm;
            page.margins_mm = s.original.margins_mm;
            page.landscape = s.original.landscape;
        }
        self.error = None;
    }

    pub(super) fn change(&mut self, ctx: &egui::Context, page: &mut PageSetup, key: &str, v: &Value) {
        match key {
            "winRefresh" => {
                self.clear(page);
                self.queues = None;
            }
            "winQueue" => {
                let Some(name) = v.as_str() else { return };
                let original = self.selection.take().map(|s| s.original).unwrap_or_else(|| page.clone());
                self.error = None;
                self.selection = Some(Selection {
                    name: name.into(), original, requested: String::new(),
                    sheet: query(ctx, name, "", page), ready: false,
                });
            }
            "winPaper" | "landscape" if self.selection.is_some() => {
                if let Some(sel) = &mut self.selection {
                    if let Some(id) = v.as_str() { sel.requested = id.to_owned(); }
                    if let Some(landscape) = v.as_bool() { page.landscape = landscape; }
                    sel.sheet = query(ctx, &sel.name, &sel.requested, page);
                    sel.ready = false;
                    self.error = None;
                }
            }
            _ => {
                if key == "device" { self.clear(page); }
                super::apply_page_change(page, key, v);
            }
        }
    }

    pub(super) fn status(&self, ui: &mut egui::Ui) {
        if let Some(e) = &self.error {
            ui.colored_label(crate::theme::Tokens::get().warn, e.as_str());
        } else if let Some(s) = &self.selection {
            ui.label(s.name.as_str());
            ui.small("Print… opens Windows printer properties and copy settings.");
        }
    }
}

// Use a full-sheet raster, with a bounded pixel budget for large-format plotters.
// Physical page dimensions are fixed independently of the render resolution.
fn dpi(w: f64, h: f64) -> Result<f64, String> {
    let d = (24_000_000.0 / (w * h)).sqrt() * 25.4;
    let d = d.min(8000. * 25.4 / w.max(h)).min(300.).floor();
    if d < 50. { return Err("Sheet too large for Windows raster printing. Use PDF.".into()); }
    Ok(d)
}

#[derive(Deserialize)]
struct Printed { sent: bool }

#[derive(Clone)]
struct Job { printer: String, result: Task<Printed>, generation: u32 }

const JOB: &str = "aks_windows_print_job";

pub(super) fn busy(ctx: &egui::Context) -> bool {
    temp::<Option<Job>>(ctx, JOB).flatten().is_some()
}

pub(super) fn submit(app: &mut CadApp, ctx: &egui::Context, st: &PlotState) -> Result<(), String> {
    if busy(ctx) { return Err("Finish the open Windows print dialog first.".into()); }
    let sel = st.printers.selection.as_ref().filter(|s| s.ready).ok_or("Printer is not ready")?;
    let sheet = sel.sheet.get().and_then(|r| r.as_ref().ok()).ok_or("Paper is not ready")?;
    let page = &st.page;
    let params = plot_params(st, Some(dpi(page.width_mm, page.height_mm)?));
    let mut result = app.session.execute("plot", &params).map_err(|e| e.to_string())?;
    let Value::String(png) = result["data"].take() else { return Err("Plot did not return a printable image".into()) };
    let request = json!({"op":"print", "printer":sel.name, "paper":sheet.selected, "landscape":page.landscape,
        "width":page.width_mm, "height":page.height_mm, "margins":page.margins_mm});
    let job = Job { printer: sel.name.clone(), result: start(ctx, request, png), generation: st.generation };
    set_temp(ctx, JOB, Some(job));
    Ok(())
}

pub(super) fn finish(app: &mut CadApp, ctx: &egui::Context) {
    let Some(job) = temp::<Option<Job>>(ctx, JOB).flatten() else { return };
    let Some(result) = job.result.get() else { return };
    set_temp(ctx, JOB, None::<Job>);
    let same = app.ui.dialog.as_deref() == Some("plot") &&
        super::PLOT_GEN.load(std::sync::atomic::Ordering::Relaxed) == job.generation;
    let message = match result {
        Ok(p) if p.sent => {
            if same { app.ui.dialog = None; }
            format!("Submitted to {}", job.printer)
        }
        Ok(_) => "Printing cancelled".into(),
        Err(e) => {
            if same && let Some(mut st) = temp::<PlotState>(ctx, "plot_state") {
                st.printers.error = Some(e.clone());
                set_temp(ctx, "plot_state", st);
            }
            format!("Print failed: {e}")
        }
    };
    app.session.echo(message);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn printer_size_and_margins_follow_orientation() {
        let mut sheet = Sheet { selected: "a".into(), papers: vec![Paper { id: "a".into(), name: "A4".into(),
            width: 210., height: 297. }], margins: [5., 6., 7., 8.] };
        let mut page = PageSetup { landscape: true, ..Default::default() };
        sheet.apply(&mut page).unwrap();
        assert_eq!(page.margins_mm, sheet.margins);
        sheet.margins[1] = 210.;
        assert!(sheet.apply(&mut page).is_err());
        page.landscape = false;
        assert!(sheet.apply(&mut page).is_ok());
    }
    #[test]
    fn leaving_a_queue_restores_file_media_and_preserves_plot_edits() {
        let original = PageSetup { paper: "A3".into(), width_mm: 297., height_mm: 420.,
            device: "CADCraft PDF".into(), ..Default::default() };
        let mut page = original.clone();
        let mut printers = Printers::default();
        printers.selection = Some(Selection { name: "Office".into(), original, requested: String::new(),
            sheet: Arc::new(OnceLock::new()), ready: false });
        page.width_mm = 200.;
        page.paper = "Driver only".into();
        page.device = "None".into();
        page.scale = 0.02;
        page.plot_style_table = "monochrome.ctb".into();
        assert!(!printers.ready());
        printers.clear(&mut page);
        assert!(printers.name().is_none() && printers.ready());
        assert_eq!(page.paper, "A3");
        assert_eq!(page.device, "CADCraft PDF");
        assert_eq!(page.width_mm, 297.);
        assert_eq!(page.scale, 0.02);
        assert_eq!(page.plot_style_table, "monochrome.ctb");
    }

    #[test]
    fn large_sheets_reduce_resolution_without_resizing_paper() {
        let a4 = dpi(210., 297.).unwrap();
        let a0 = dpi(841., 1189.).unwrap();
        assert!(a4 > a0 && a0 >= 50.);
        assert!(841. * 1189. * (a0 / 25.4).powi(2) <= 24_000_000.);
        assert!(dpi(5000., 5000.).is_err());
    }
}
