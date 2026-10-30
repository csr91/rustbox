mod csv_analyzer;
mod files;
mod runner;

use serde::Serialize;
use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::Emitter;

#[derive(Serialize)]
struct RunOutput {
    stdout: String,
    stderr: String,
    success: bool,
}

#[derive(Serialize)]
struct CsvAnalysisOutput {
    path: String,
    filename: String,
    headers: Vec<String>,
    row_count: usize,
    sample: Vec<Vec<String>>,
}

#[tauri::command]
fn analyze_csv() -> Result<Option<CsvAnalysisOutput>, String> {
    let result = csv_analyzer::analyze()?;
    Ok(result.map(|a| CsvAnalysisOutput {
        path: a.path,
        filename: a.filename,
        headers: a.headers,
        row_count: a.row_count,
        sample: a.sample,
    }))
}

#[derive(Serialize)]
struct OpenOutput {
    code: String,
    deps: String,
    path: String,
}

#[tauri::command]
fn run_snippet(code: String, deps: String) -> Result<RunOutput, String> {
    let result = runner::run_snippet(&code, &deps)?;
    Ok(RunOutput {
        stdout: result.stdout,
        stderr: result.stderr,
        success: result.success,
    })
}

#[tauri::command]
fn open_file() -> Result<Option<OpenOutput>, String> {
    let content = files::open()?;
    Ok(content.map(|f| OpenOutput {
        code: f.code,
        deps: f.deps,
        path: f.path,
    }))
}

#[tauri::command]
fn save_file(code: String, deps: String, path: Option<String>) -> Result<String, String> {
    files::save(&code, &deps, path.as_deref())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            let nuevo      = MenuItemBuilder::new("Nuevo").id("nuevo").accelerator("CmdOrCtrl+N").build(app)?;
            let abrir      = MenuItemBuilder::new("Abrir...").id("abrir").accelerator("CmdOrCtrl+O").build(app)?;
            let guardar    = MenuItemBuilder::new("Guardar").id("guardar").accelerator("CmdOrCtrl+S").build(app)?;
            let guardar_como = MenuItemBuilder::new("Guardar como...").id("guardar_como").accelerator("CmdOrCtrl+Shift+S").build(app)?;

            let archivo = SubmenuBuilder::new(app, "Archivo")
                .item(&nuevo)
                .item(&abrir)
                .separator()
                .item(&guardar)
                .item(&guardar_como)
                .build()?;

            let menu = MenuBuilder::new(app).item(&archivo).build()?;
            app.set_menu(menu)?;

            app.on_menu_event(|app, event| {
                let emit = |name: &str| { let _ = app.emit(name, ()); };
                match event.id().as_ref() {
                    "nuevo"       => emit("menu:nuevo"),
                    "abrir"       => emit("menu:abrir"),
                    "guardar"     => emit("menu:guardar"),
                    "guardar_como" => emit("menu:guardar-como"),
                    _ => {}
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![run_snippet, open_file, save_file, analyze_csv])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
