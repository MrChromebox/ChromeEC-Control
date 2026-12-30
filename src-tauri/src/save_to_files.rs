use std::fs;
use std::path::Path;
use tauri_plugin_dialog::DialogExt;

pub async fn select_path(
    app: tauri::AppHandle,
    file_name: String,
    content: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(file) = app
            .dialog()
            .file()
            .set_file_name(file_name)
            .add_filter("File Extension", &["txt"])
            .blocking_save_file()
        else {
            return Ok(());
        };
        let path = file.into_path().map_err(|error| error.to_string())?;
        write_export(&path, &content)
    })
    .await
    .map_err(|error| error.to_string())?
}

fn write_export(path: &Path, content: &str) -> Result<(), String> {
    fs::write(path, content).map_err(|error| format!("Unable to write {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_export_reports_a_failed_write() {
        let dir = std::env::temp_dir().join(format!(
            "chrome-ec-control-export-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let err = write_export(&dir, "report").unwrap_err();
        assert!(err.contains("Unable to write"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn write_export_saves_the_report() {
        let dir = std::env::temp_dir().join(format!(
            "chrome-ec-control-export-ok-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("report.txt");
        write_export(&path, "report").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "report");
        fs::remove_dir_all(dir).unwrap();
    }
}
