//! Paths stored in a drawing: xref paths and table data links.
//!
//! Such a path reaches the file system only through [`resolve`]: a relative path is taken from
//! the drawing's folder, and only files on this computer, or on the network share the drawing
//! itself is on, are opened (see `craft_docpath`). A refused path is handled like a missing file,
//! with the reason in its status. Paths the user gives a command (XATTACH, -XREF Path, DATALINK)
//! are their own choice and are used as given.
//!
//! A data link copies its file's text into the drawing, where the next save keeps it. So a data
//! link the drawing itself names is read only from the drawing's folder or a folder below it, once
//! `..` and links are followed ([`drawing_folder`]), unless the user linked that file with
//! DATALINK since the drawing was opened. Otherwise a drawing could copy any file it names into
//! itself for whoever made it.

use std::path::{Path, PathBuf};

pub use craft_docpath::Refused;

/// The file to open for `stored`, a path or `file:` URL stored in the drawing saved at
/// `document` (`None` for a drawing without a file).
///
/// A result that isn't absolute is refused as [`Refused::Invalid`]: without a document a
/// relative path would depend on the working directory, and a Windows drive path names no file
/// on other platforms.
pub fn resolve(stored: &str, document: Option<&Path>) -> Result<PathBuf, Refused> {
    let document = document.filter(|d| !d.as_os_str().is_empty()).map(|d| std::path::absolute(d).unwrap_or_else(|_| d.to_path_buf()));
    craft_docpath::resolve_absolute(stored.trim(), document.as_deref())
}

/// The folder of the drawing saved at `document` as the file system resolves it
/// ([`std::fs::canonicalize`]: absolute, with `..` and links followed), to compare files resolved
/// the same way with. `None` for a drawing without a file, and when its folder can't be resolved.
pub fn drawing_folder(document: Option<&Path>) -> Option<PathBuf> {
    let document = document.filter(|d| !d.as_os_str().is_empty())?;
    let folder = std::path::absolute(document).ok()?.parent()?.to_path_buf();
    std::fs::canonicalize(folder).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_paths_resolve_beside_the_drawing_and_other_computers_are_refused() {
        let doc = std::env::temp_dir().join("plans").join("host.dxf");
        assert_eq!(resolve("parts/a.dxf", Some(&doc)), Ok(std::env::temp_dir().join("plans").join("parts").join("a.dxf")));
        assert_eq!(resolve("a.dxf", None), Err(Refused::Invalid));
        assert_eq!(resolve(r"\\192.0.2.1\share\a.dxf", Some(&doc)), Err(Refused::Network));
        assert_eq!(resolve("file://192.0.2.1/s/a.dxf", Some(&doc)), Err(Refused::Network));
        assert_eq!(resolve("//192.0.2.1/s/a.dxf", None), Err(Refused::Network));
    }
}

/// Inspect a plain, absolute Windows drawing reference without contacting the server.
/// Only server/share is a trust boundary. Never accept a device, URL, traversal,
/// alternate stream or an ambiguous Windows name as a share or file component.
pub fn xref_share(stored: &str) -> Option<String> {
    let path = stored.trim().replace('/', "\\");
    let mut parts = path.strip_prefix(r"\\")?.split('\\');
    let server = parts.next()?;
    let share = parts.next()?;
    let valid = |s: &str| {
        !s.is_empty() && !s.ends_with([' ', '.']) && !s.starts_with(' ')
            && !s.contains([':', '*', '?', '"', '<', '>', '|'])
            && !s.chars().any(|c| c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
    };
    if !valid(server) || !valid(share) || !server.chars().all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_'))
        || server.starts_with('.') || server.contains("..") || share.eq_ignore_ascii_case("IPC$")
        || share.eq_ignore_ascii_case("pipe") || !parts.all(valid)
    {
        return None;
    }
    let (_, ext) = path.rsplit_once('.')?;
    if !(ext.eq_ignore_ascii_case("dwg") || ext.eq_ignore_ascii_case("dxf")) || path.matches('\\').count() < 4 {
        return None;
    }
    Some(format!(r"\\{server}\{share}"))
}

/// Only the Xref loader calls this after ordinary resolution refused a network path.
/// Automation remains confined and the normal per-file read checks still apply.
pub(crate) fn approved_xref(stored: &str, trusted: &[String]) -> Option<PathBuf> {
    if !cfg!(windows) || trusted.is_empty() || crate::file_access::current().is_some() { return None; }
    let share = xref_share(stored)?;
    trusted.iter().any(|s| s.eq_ignore_ascii_case(&share)).then(|| PathBuf::from(stored.trim().replace('/', "\\")))
}

#[cfg(test)]
mod unc_xref_tests {
    use super::*;

    #[test]
    fn unc_xref_parses_only_file_paths_on_normal_shares() {
        assert_eq!(xref_share(r"\\draft\Çizimler\Antet\A4 Portrait.dwg").as_deref(), Some(r"\\draft\Çizimler"));
        assert_eq!(xref_share("//files.office/team/Site Plan.DXF").as_deref(), Some(r"\\files.office\team"));
        for path in [r"\\.\pipe\x.dwg", r"\\?\UNC\files\team\x.dwg", r"\\files\team\..\alt\x.dwg",
                     r"\\files\team\a:stream.dwg", r"\\files\team\file.jpg", r"\\files\team.dwg",
                     r"\\files\IPC$\x.dwg", "file://files/team/x.dwg", r"\\files\team\\x.dwg"] {
            assert_eq!(xref_share(path), None, "{path}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn unc_xref_permissions_are_exact_and_do_not_affect_automation_or_data_links() {
        let shares = vec![r"\\files\team".to_owned()];
        let file = r"\\FILES\Team\A4 Portrait.dwg";
        assert_eq!(approved_xref(file, &shares), Some(PathBuf::from(file)));
        assert_eq!(approved_xref(file, &[]), None);
        assert_eq!(approved_xref(r"\\files\team2\x.dwg", &shares), None);
        assert_eq!(approved_xref(r"\\other\team\x.dwg", &shares), None);
        assert_eq!(resolve(file, None), Err(Refused::Network));
        let roots = crate::file_access::AutomationRoots::none();
        crate::file_access::confine(Some(&roots), || assert_eq!(approved_xref(file, &shares), None));
    }
}
