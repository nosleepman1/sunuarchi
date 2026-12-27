//! Générateur natif de fichiers **PDF** (`.pdf`) via navigateur Chromium/Edge Headless
//! sans aucune dépendance externe Python/Node, avec ouverture OS native et fallback HTML imprimable.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::workspace_fs::validate_safe_workspace_path;

/// Résultat d'une génération PDF native sur disque.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativePdfResult {
    /// Chemin complet du fichier `.pdf` généré (ou du `.html` imprimable en mode fallback).
    pub pdf_path: String,
    /// Chemin du source `.html` utilisé pour le rendu.
    pub html_path: String,
    /// Moteur utilisé (`msedge-headless`, `chrome-headless`, ou `html-fallback`).
    pub engine: String,
    /// Taille du fichier généré en octets.
    pub size_bytes: u64,
    /// Indique si le fichier a été ouvert dans la visionneuse par défaut de l'OS.
    pub opened: bool,
}

/// Nettoie un nom de fichier PDF pour bloquer toute traversée de chemin ou caractère réservé.
pub fn sanitize_pdf_stem(raw: &str) -> String {
    let trimmed = raw.trim();
    let without_ext = trimmed
        .strip_suffix(".pdf")
        .or_else(|| trimmed.strip_suffix(".PDF"))
        .or_else(|| trimmed.strip_suffix(".html"))
        .unwrap_or(trimmed);
    let mut out = String::with_capacity(without_ext.len().min(80));
    for ch in without_ext.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_') {
            out.push(ch);
        } else if (ch.is_whitespace() || ch == '.') && !out.ends_with('_') {
            out.push('_');
        }
        if out.len() >= 72 {
            break;
        }
    }
    let cleaned = out.trim_matches(['_', '-']).to_string();
    if cleaned.is_empty() {
        "sunuarchi_document".to_string()
    } else {
        cleaned
    }
}

/// Recherche un binaire Chromium/Edge installé localement (Windows, macOS, Linux).
pub fn find_headless_browser() -> Option<(&'static str, PathBuf)> {
    #[cfg(windows)]
    {
        let candidates: [(&str, &str); 6] = [
            (
                "msedge-headless",
                r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            ),
            (
                "msedge-headless",
                r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
            ),
            (
                "chrome-headless",
                r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            ),
            (
                "chrome-headless",
                r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
            ),
            (
                "brave-headless",
                r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe",
            ),
            ("msedge-headless", "msedge.exe"),
        ];
        for (engine, path) in candidates {
            let pb = PathBuf::from(path);
            if pb.is_file() {
                return Some((engine, pb));
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        let candidates: [(&str, &str); 2] = [
            (
                "chrome-headless",
                "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            ),
            (
                "msedge-headless",
                "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
            ),
        ];
        for (engine, path) in candidates {
            let pb = PathBuf::from(path);
            if pb.is_file() {
                return Some((engine, pb));
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        for (engine, bin) in [
            ("chrome-headless", "google-chrome"),
            ("chromium-headless", "chromium"),
            ("chromium-headless", "chromium-browser"),
            ("msedge-headless", "microsoft-edge"),
        ] {
            if Command::new("which")
                .arg(bin)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|s| s.success())
            {
                return Some((engine, PathBuf::from(bin)));
            }
        }
    }

    None
}

fn path_to_file_url(path: &Path) -> String {
    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let raw = canonical.to_string_lossy();
    let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    let forward = stripped.replace('\\', "/");
    let encoded = forward.replace(' ', "%20").replace('#', "%23");
    if encoded.starts_with('/') {
        format!("file://{encoded}")
    } else {
        format!("file:///{encoded}")
    }
}

/// Ouvre un fichier ou un dossier local dans l'explorateur ou la visionneuse OS par défaut.
pub fn open_path_in_os(path: &Path) -> CoreResult<()> {
    let safe = validate_safe_workspace_path(path)?;
    if !safe.exists() {
        return Err(CoreError::NotFound(format!(
            "Chemin introuvable sur le disque : {}",
            safe.display()
        )));
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", "start", "", &safe.to_string_lossy()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW);
        let _ = cmd.spawn()?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open")
            .arg(&safe)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open")
            .arg(&safe)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(())
    }
}

/// Compile un document HTML en véritable fichier **`.pdf`** dans `output_dir` via Edge/Chrome Headless.
///
/// Vérifie la signature magique `%PDF-` et une taille minimale avant de confirmer le succès.
/// En absence de navigateur headless compatible, sauvegarde le `.html` imprimable en fallback propre.
pub fn generate_native_pdf_file(
    html: &str,
    filename_stem: &str,
    output_dir: &Path,
    open_after: bool,
) -> CoreResult<NativePdfResult> {
    if html.trim().len() < 32 {
        return Err(CoreError::InvalidInput(
            "Le contenu HTML du document PDF est vide ou incomplet.".to_string(),
        ));
    }

    let safe_dir = validate_safe_workspace_path(output_dir)?;
    std::fs::create_dir_all(&safe_dir)?;

    let stem = sanitize_pdf_stem(filename_stem);
    let html_path = safe_dir.join(format!("{stem}.html"));
    let pdf_path = safe_dir.join(format!("{stem}.pdf"));

    std::fs::write(&html_path, html)?;

    if let Some((engine, browser_bin)) = find_headless_browser() {
        let _ = std::fs::remove_file(&pdf_path);
        let file_url = path_to_file_url(&html_path);
        let pdf_arg = format!("--print-to-pdf={}", pdf_path.to_string_lossy());
        let mut cmd = Command::new(&browser_bin);
        cmd.args([
            "--headless=new",
            "--disable-gpu",
            "--no-first-run",
            "--disable-extensions",
            "--no-pdf-header-footer",
            &pdf_arg,
            &file_url,
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let status = cmd.status();
        if status.is_ok_and(|s| s.success()) && pdf_path.is_file() {
            let bytes = std::fs::read(&pdf_path)?;
            if bytes.len() > 512 && bytes.starts_with(b"%PDF-") {
                let opened = if open_after {
                    open_path_in_os(&pdf_path).is_ok()
                } else {
                    false
                };
                return Ok(NativePdfResult {
                    pdf_path: pdf_path.to_string_lossy().to_string(),
                    html_path: html_path.to_string_lossy().to_string(),
                    engine: engine.to_string(),
                    size_bytes: bytes.len() as u64,
                    opened,
                });
            }
        }
    }

    let size_bytes = std::fs::metadata(&html_path).map(|m| m.len()).unwrap_or(0);
    let opened = if open_after {
        open_path_in_os(&html_path).is_ok()
    } else {
        false
    };

    Ok(NativePdfResult {
        pdf_path: html_path.to_string_lossy().to_string(),
        html_path: html_path.to_string_lossy().to_string(),
        engine: "html-fallback".to_string(),
        size_bytes,
        opened,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_pdf_stem_blocks_traversal_and_special_chars() {
        assert_eq!(
            sanitize_pdf_stem("..\\..\\Devis Client 2026!.pdf"),
            "Devis_Client_2026"
        );
        assert_eq!(sanitize_pdf_stem("   "), "sunuarchi_document");
    }

    #[test]
    fn generates_real_pdf_with_headless_browser_when_available() {
        let temp_dir = std::env::temp_dir().join(format!(
            "sunuarchi_pdf_test_{}",
            uuid::Uuid::new_v4().simple()
        ));
        let html = r#"<!doctype html><html lang="fr"><head><meta charset="utf-8"><title>Devis Test</title></head><body><h1>Devis SunuArchi</h1><p>Test réel de génération PDF native sur Windows Edge Headless.</p></body></html>"#;

        let res = generate_native_pdf_file(html, "Devis_SunuArchi_Test", &temp_dir, false)
            .expect("generate pdf");

        if find_headless_browser().is_some() {
            assert!(
                res.engine.contains("headless"),
                "expected headless engine, got {}",
                res.engine
            );
            assert!(res.pdf_path.ends_with(".pdf"));
            assert!(res.size_bytes > 1000, "PDF too small: {}", res.size_bytes);
            let bytes = std::fs::read(&res.pdf_path).expect("read pdf");
            assert!(bytes.starts_with(b"%PDF-"), "missing PDF magic header");
        } else {
            assert_eq!(res.engine, "html-fallback");
        }

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
