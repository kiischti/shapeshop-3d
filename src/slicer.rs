//! Opening an exported file directly in PrusaSlicer.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Tries to open `file` in PrusaSlicer. `custom` is a location the person chose.
/// Returns true when PrusaSlicer was started.
pub fn open_in_prusaslicer(file: &Path, custom: Option<&Path>) -> bool {
    if let Some(p) = custom {
        if launch(p, file) {
            return true;
        }
    }
    for p in candidates() {
        if p.exists() && launch(&p, file) {
            return true;
        }
    }
    #[cfg(target_os = "macos")]
    {
        // Let macOS find the app wherever it is installed.
        if Command::new("open").arg("-a").arg("PrusaSlicer").arg(file).status().map_or(false, |s| s.success()) {
            return true;
        }
    }
    #[cfg(target_os = "linux")]
    {
        for exe in ["prusa-slicer", "PrusaSlicer", "prusaslicer"] {
            if Command::new(exe).arg(file).spawn().is_ok() {
                return true;
            }
        }
        let has_flatpak = Command::new("flatpak")
            .args(["info", "com.prusa3d.PrusaSlicer"])
            .output()
            .map_or(false, |o| o.status.success());
        if has_flatpak
            && Command::new("flatpak")
                .args(["run", "--file-forwarding", "com.prusa3d.PrusaSlicer", "@@"])
                .arg(file)
                .arg("@@")
                .spawn()
                .is_ok()
        {
            return true;
        }
    }
    #[cfg(target_os = "windows")]
    {
        if Command::new("prusa-slicer.exe").arg(file).spawn().is_ok() {
            return true;
        }
    }
    false
}

fn launch(app: &Path, file: &Path) -> bool {
    #[cfg(target_os = "macos")]
    {
        if app.extension().map_or(false, |e| e == "app") {
            return Command::new("open").arg("-a").arg(app).arg(file).status().map_or(false, |s| s.success());
        }
    }
    Command::new(app).arg(file).spawn().is_ok()
}

/// Usual install places.
fn candidates() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    #[cfg(target_os = "macos")]
    {
        out.push("/Applications/PrusaSlicer.app".into());
        out.push("/Applications/Original Prusa Drivers/PrusaSlicer.app".into());
        if let Some(home) = std::env::var_os("HOME") {
            out.push(PathBuf::from(home).join("Applications/PrusaSlicer.app"));
        }
    }
    #[cfg(target_os = "windows")]
    {
        for var in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"] {
            if let Some(pf) = std::env::var_os(var) {
                let base = PathBuf::from(pf).join("Prusa3D");
                out.push(base.join("PrusaSlicer").join("prusa-slicer.exe"));
                if let Ok(rd) = std::fs::read_dir(&base) {
                    for e in rd.flatten() {
                        out.push(e.path().join("prusa-slicer.exe"));
                    }
                }
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        out.push("/usr/bin/prusa-slicer".into());
        out.push("/usr/local/bin/prusa-slicer".into());
    }
    out
}
