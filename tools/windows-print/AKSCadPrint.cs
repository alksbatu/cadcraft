// Local Windows spooler adapter for AKSCad. Built with the inbox .NET Framework
// compiler. One request per process. All data travels over redirected standard
// streams, never via a shell, network listener or intermediate drawing file.
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Printing;
using System.IO;
using System.Linq;
using System.Text;
using System.Web.Script.Serialization;
using System.Windows.Forms;

internal static class AKSCadPrint
{
    public sealed class Request
    {
        public string op { get; set; }
        public string printer { get; set; }
        public string paper { get; set; }
        public double width { get; set; }
        public double height { get; set; }
        public bool landscape { get; set; }
        public double[] margins { get; set; }
    }

    const double Mm = 0.254; // PageSettings uses hundredths of an inch.
    static readonly JavaScriptSerializer Json = new JavaScriptSerializer();
    static string Key(PaperSize p)
    {
        return p.RawKind + ":" + p.Width + ":" + p.Height + ":" + p.PaperName;
    }

    static double[] Margins(PageSettings page)
    {
        var area = page.PrintableArea;
        var bounds = page.Bounds;
        if (area.Width <= 0 || area.Height <= 0 || bounds.Width <= 0 || bounds.Height <= 0)
            throw new InvalidOperationException("The driver returned an empty printable area.");
        // The engine expects left, bottom, right, top in the oriented page.
        return new double[] { Math.Max(0, area.Left) * Mm, Math.Max(0, bounds.Height - area.Bottom) * Mm,
                              Math.Max(0, bounds.Width - area.Right) * Mm, Math.Max(0, area.Top) * Mm };
    }

    static bool SameSize(PaperSize p, Request r)
    {
        return Math.Abs(p.Width * Mm - r.width) < 0.55 && Math.Abs(p.Height * Mm - r.height) < 0.55;
    }

    static object Run(Request r, StreamReader input)
    {
        if (r.op == "list")
        {
            var names = PrinterSettings.InstalledPrinters.Cast<string>()
                .Where(n => !String.IsNullOrWhiteSpace(n)).OrderBy(n => n, StringComparer.CurrentCultureIgnoreCase).ToArray();
            return new { names = names, preferred = names.Length == 0 ? "" : new PrinterSettings().PrinterName };
        }
        if (r.op != "sheet" && r.op != "print") throw new ArgumentException("Invalid print operation.");
        if (String.IsNullOrWhiteSpace(r.printer) || !PrinterSettings.InstalledPrinters.Cast<string>().Contains(r.printer))
            throw new InvalidOperationException("This printer is no longer installed. Refresh the printer list.");
        using (var doc = new PrintDocument())
        {
            doc.PrinterSettings.PrinterName = r.printer;
            var settings = doc.PrinterSettings;
            if (!settings.IsValid) throw new InvalidOperationException("Windows cannot open this printer.");
            var page = settings.DefaultPageSettings;
            var papers = settings.PaperSizes.Cast<PaperSize>().Where(p => p.Width > 0 && p.Height > 0).ToList();
            if (papers.Count == 0 && page.PaperSize.Width > 0 && page.PaperSize.Height > 0) papers.Add(page.PaperSize);
            if (papers.Count == 0) throw new InvalidOperationException("This printer did not report a paper size.");
            var chosen = papers.Find(p => Key(p) == r.paper);
            if (chosen == null && !String.IsNullOrEmpty(r.paper))
                throw new InvalidOperationException("Paper is no longer available. Select the printer again.");
            chosen = chosen ?? papers.Find(p => SameSize(p, r)) ?? papers.Find(p => Key(p) == Key(page.PaperSize)) ?? papers[0];
            page.PaperSize = chosen;
            page.Landscape = r.landscape;
            doc.DefaultPageSettings = page;
            if (r.op == "sheet")
            {
                return new { papers = papers.Select(p => new { id = Key(p), name = p.PaperName, width = p.Width * Mm, height = p.Height * Mm }).ToArray(),
                             selected = Key(chosen), margins = Margins(page) };
            }

            // Preserve the exact sheet for the preview, hard margins and drawing scale.
            if (!SameSize(chosen, r) || r.margins == null || r.margins.Length != 4)
                throw new InvalidOperationException("Paper has changed. Refresh and preview the sheet.");
            var data = Convert.FromBase64String(input.ReadToEnd());
            using (var stream = new MemoryStream(data, false))
            using (var bitmap = Image.FromStream(stream, false, true))
            using (var dialog = new PrintDialog())
            {
                dialog.Document = doc;
                dialog.UseEXDialog = true;
                dialog.AllowPrintToFile = false;
                dialog.AllowSelection = false;
                dialog.AllowSomePages = false;
                dialog.AllowCurrentPage = false;
                if (dialog.ShowDialog() != DialogResult.OK) return new { sent = false };
                var final = doc.DefaultPageSettings;
                if (!String.Equals(doc.PrinterSettings.PrinterName, r.printer, StringComparison.OrdinalIgnoreCase)
                    || !SameSize(final.PaperSize, r) || final.Landscape != r.landscape
                    || Margins(final).Where((value, i) => Math.Abs(value - r.margins[i]) > 0.55).Any())
                    throw new InvalidOperationException("Printer, paper or printable area changed. Set these in Plot and preview again.");
                doc.DocumentName = "AKSCad";
                doc.OriginAtMargins = false;
                doc.PrintController = new StandardPrintController();
                doc.PrintPage += delegate(object sender, PrintPageEventArgs e)
                {
                    // Graphics starts at the driver's printable origin, not the physical corner.
                    var area = e.PageSettings.PrintableArea;
                    e.Graphics.PageUnit = GraphicsUnit.Display;
                    Paint(e.Graphics, bitmap, e.PageBounds, area);
                    e.HasMorePages = false;
                };
                doc.Print();
                return new { sent = true };
            }
        }
    }

    static void Paint(Graphics g, Image image, Rectangle bounds, RectangleF printable)
    {
        var rect = new RectangleF(-printable.X, -printable.Y, bounds.Width, bounds.Height);
        if (Math.Abs((double)image.Width * bounds.Height / (image.Height * (double)bounds.Width) - 1) > 0.01)
            throw new InvalidOperationException("Rendered page does not match the selected orientation.");
        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
        g.DrawImage(image, rect, new RectangleF(0, 0, image.Width, image.Height), GraphicsUnit.Pixel);
    }

    // No print jobs in CI. Exercise actual GDI+ drawing on a clipped in-memory surface.
    static void TestPlacement()
    {
        using (var source = new Bitmap(200, 100))
        using (var target = new Bitmap(85, 40))
        using (var g = Graphics.FromImage(target))
        {
            using (var draw = Graphics.FromImage(source))
            {
                draw.Clear(Color.White);
                draw.FillRectangle(Brushes.Black, 100, 40, 20, 20);
            }
            Paint(g, source, new Rectangle(0, 0, 100, 50), new RectangleF(10, 5, 85, 40));
            if (target.GetPixel(42, 18).R > 20 || target.GetPixel(52, 18).R < 230)
                throw new InvalidOperationException("Unexpected hard-margin offset or scaling.");
        }
    }

    [STAThread]
    public static int Main(string[] args)
    {
        using (var output = new StreamWriter(Console.OpenStandardOutput(), new UTF8Encoding(false)))
        using (var input = new StreamReader(Console.OpenStandardInput(), Encoding.UTF8))
        {
            try
            {
                if (args.Length == 1 && args[0] == "--self-test") { TestPlacement(); output.WriteLine("GDI+ placement OK"); return 0; }
                var r = Json.Deserialize<Request>(input.ReadLine());
                output.WriteLine(Json.Serialize(Run(r, input)));
                return 0;
            }
            catch (Exception e)
            {
                output.WriteLine(Json.Serialize(new { error = e.Message }));
                return 1;
            }
        }
    }
}
