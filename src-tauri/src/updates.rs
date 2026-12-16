use serde::Serialize;
use std::process::{Command, Stdio};

const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/huayodogo19-web/carnotaurus-audio/releases/latest";
const ALLOWED_RELEASE_PREFIX: &str =
    "https://github.com/huayodogo19-web/carnotaurus-audio/releases";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, Serialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub release_url: String,
    pub update_available: bool,
}

pub(crate) fn normalize_version(raw: &str) -> String {
    let mut s = raw.trim();
    while let Some(rest) = s.strip_prefix("v").or_else(|| s.strip_prefix("V")) {
        s = rest;
    }
    s.to_string()
}

pub(crate) fn parse_semver_tuple(raw: &str) -> Option<(u64, u64, u64)> {
    let clean = normalize_version(raw);
    let core = clean.split("-").next()?.split("+").next()?;
    let mut parts = core.split(".");
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub(crate) fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver_tuple(current), parse_semver_tuple(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

pub(crate) fn is_allowed_release_url(url: &str) -> bool {
    let u = url.trim();
    u.starts_with(ALLOWED_RELEASE_PREFIX)
        && !u.starts_with("-")
        && u.len() <= 256
        && !u.chars().any(|c| c.is_control() || c.is_whitespace())
}

pub(crate) fn evaluate_release(
    current: &str,
    latest_tag: &str,
    release_url: &str,
) -> UpdateCheckResult {
    let cur = normalize_version(current);
    let lat = normalize_version(latest_tag);
    let newer = is_newer_version(&cur, &lat);
    let safe_url = if is_allowed_release_url(release_url) {
        release_url.trim().to_string()
    } else {
        ALLOWED_RELEASE_PREFIX.to_string()
    };
    UpdateCheckResult {
        current_version: cur,
        latest_version: lat,
        release_url: safe_url,
        update_available: newer,
    }
}

fn fetch_latest_release() -> Result<(String, String), String> {
    #[cfg(windows)]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("curl.exe");
        c.creation_flags(0x0800_0000);
        c
    };
    #[cfg(not(windows))]
    let mut cmd = Command::new("curl");

    let out = cmd
        .args([
            "-sS",
            "-L",
            "--proto",
            "=https",
            "--tlsv1.2",
            "--max-time",
            "6",
            "--max-redirs",
            "3",
            "--max-filesize",
            "1048576",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: carnotaurus-audio",
            "-w",
            "
%{http_code}",
            LATEST_RELEASE_API,
        ])
        .output()
        .map_err(|e| format!("No se pudo ejecutar curl: {}", e))?;

    if !out.status.success() {
        return Err("No se pudo conectar con GitHub Releases.".to_string());
    }

    let full = String::from_utf8_lossy(&out.stdout);
    let (body_str, code_str) = full
        .rsplit_once("
")
        .ok_or_else(|| "Respuesta incompleta de GitHub.".to_string())?;
    let http_code: u16 = code_str.trim().parse().unwrap_or(0);

    match http_code {
        200 => {}
        404 => return Err("Aún no hay un Release publicado en GitHub.".to_string()),
        403 | 429 => {
            return Err("Límite de consultas de GitHub alcanzado. Intenta más tarde.".to_string())
        }
        _ => return Err(format!("GitHub devolvió código HTTP {}.", http_code)),
    }

    let body: serde_json::Value = serde_json::from_str(body_str)
        .map_err(|e| format!("Respuesta JSON inválida de GitHub: {}", e))?;

    let tag = body
        .get("tag_name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "GitHub no devolvió tag_name.".to_string())?
        .to_string();

    let url = body
        .get("html_url")
        .and_then(|v| v.as_str())
        .filter(|u| is_allowed_release_url(u))
        .unwrap_or(ALLOWED_RELEASE_PREFIX)
        .to_string();

    Ok((tag, url))
}

#[tauri::command]
pub async fn check_for_updates() -> Result<UpdateCheckResult, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let (tag, url) = fetch_latest_release()?;
        Ok(evaluate_release(CURRENT_VERSION, &tag, &url))
    })
    .await
    .map_err(|e| format!("Error interno al revisar actualizaciones: {}", e))?
}

#[tauri::command]
pub fn open_release_url(url: String) -> Result<(), String> {
    let target = if is_allowed_release_url(&url) {
        url.trim()
    } else {
        ALLOWED_RELEASE_PREFIX
    };
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        Command::new("cmd")
            .creation_flags(0x0800_0000)
            .args(["/C", "start", "", target])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("No se pudo abrir el navegador: {}", e))?;
    }
    #[cfg(not(windows))]
    {
        Command::new("xdg-open")
            .arg(target)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("No se pudo abrir el navegador: {}", e))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compara_semver_correctamente() {
        assert!(is_newer_version("1.1.0", "v1.1.1"));
        assert!(is_newer_version("1.1.0", "v1.2.0"));
        assert!(!is_newer_version("1.1.0", "v1.1.0"));
        assert!(!is_newer_version("1.1.0", "v1.0.9"));
        assert_eq!(parse_semver_tuple("v1.2.3-rc.1"), Some((1, 2, 3)));
    }

    #[test]
    fn valida_prefijo_url_y_evalua_release() {
        assert!(is_allowed_release_url(
            "https://github.com/huayodogo19-web/carnotaurus-audio/releases/tag/v1.2.0"
        ));
        assert!(!is_allowed_release_url("https://example.com/malicious"));
        let res = evaluate_release("1.1.0", "v1.2.0", "https://example.com/bad");
        assert!(res.update_available);
        assert_eq!(res.latest_version, "1.2.0");
        assert_eq!(res.release_url, ALLOWED_RELEASE_PREFIX);
    }
}
