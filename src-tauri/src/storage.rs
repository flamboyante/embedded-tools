use serde::Deserialize;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, Deserialize)]
pub struct ExportLogRequest {
    pub content: String,
    pub filename: Option<String>,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct ExportLogResponse {
    pub path: String,
}

#[tauri::command]
pub fn export_log(request: ExportLogRequest) -> Result<ExportLogResponse, String> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_secs();
    let filename = sanitize_filename(request.filename.unwrap_or_else(|| {
        format!("serial-log-{}.txt", timestamp)
    }));
    let path = std::env::temp_dir().join(filename);

    fs::write(&path, request.content).map_err(|error| error.to_string())?;

    Ok(ExportLogResponse {
        path: path.to_string_lossy().to_string(),
    })
}

fn sanitize_filename(name: String) -> String {
    let mut output = String::with_capacity(name.len());
    for ch in name.chars() {
        if matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
            output.push('_');
        } else if ch.is_control() {
            output.push('_');
        } else {
            output.push(ch);
        }
    }

    if output.trim().is_empty() {
        "serial-log.txt".to_string()
    } else {
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_filename_replaces_invalid() {
        let name = "a:b*c?.txt".to_string();
        assert_eq!(sanitize_filename(name), "a_b_c_.txt");
    }

    #[test]
    fn sanitize_filename_defaults_when_empty() {
        assert_eq!(sanitize_filename("".to_string()), "serial-log.txt");
    }
}
