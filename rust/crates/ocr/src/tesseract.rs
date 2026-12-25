//! Tesseract, a program of the system.

use crate::{OcrError, tsv};
use model::pdf::TextLine;
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::LazyLock,
};

/// Installed languages, joined the way Tesseract expects. `None` without Tesseract.
static LANGUAGES: LazyLock<Option<String>> = LazyLock::new(|| {
    let output = Command::new("tesseract").arg("--list-langs").output().ok()?;
    let listed = String::from_utf8_lossy(&output.stdout).into_owned();
    // "osd" detects page orientation and is not a language.
    let installed: Vec<&str> = listed.lines().skip(1).map(str::trim).filter(|l| !l.is_empty() && *l != "osd").collect();
    (!installed.is_empty()).then(|| installed.join("+"))
});

pub fn is_available() -> bool {
    LANGUAGES.is_some()
}

pub fn read(image: &[u8], scale: f64, dpi: f64) -> Result<Vec<TextLine>, OcrError> {
    let languages = LANGUAGES.as_deref().ok_or(OcrError::NotInstalled)?;
    let mut child = Command::new("tesseract")
        .args(["stdin", "stdout", "-l", languages, "--dpi", &format!("{dpi:.0}"), "tsv"])
        // Pages are already processed in parallel.
        .env("OMP_THREAD_LIMIT", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| OcrError::NotInstalled)?;
    let failed = |error: std::io::Error| OcrError::Failed(error.to_string());
    // Tesseract reads all of its input before it writes, so this cannot deadlock.
    child.stdin.take().expect("stdin is piped").write_all(image).map_err(failed)?;
    let output = child.wait_with_output().map_err(failed)?;
    if !output.status.success() {
        return Err(OcrError::Failed(String::from_utf8_lossy(&output.stderr).trim().to_owned()));
    }
    Ok(tsv::parse(&String::from_utf8_lossy(&output.stdout), scale))
}
