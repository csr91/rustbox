use std::fs;
use rfd::FileDialog;

pub struct FileContent {
    pub code: String,
    pub deps: String,
    pub path: String,
}

pub fn open() -> Result<Option<FileContent>, String> {
    let path = FileDialog::new()
        .add_filter("Rust", &["rs"])
        .pick_file();

    let path = match path {
        Some(p) => p,
        None => return Ok(None),
    };

    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let (code, deps) = parse(&raw);

    Ok(Some(FileContent {
        code,
        deps,
        path: path.to_string_lossy().into_owned(),
    }))
}

pub fn save(code: &str, deps: &str, path: Option<&str>) -> Result<String, String> {
    let path = match path {
        Some(p) => std::path::PathBuf::from(p),
        None => {
            FileDialog::new()
                .add_filter("Rust", &["rs"])
                .set_file_name("snippet.rs")
                .save_file()
                .ok_or("Cancelado")?
        }
    };

    let content = serialize(code, deps);
    fs::write(&path, content).map_err(|e| e.to_string())?;

    Ok(path.to_string_lossy().into_owned())
}

fn serialize(code: &str, deps: &str) -> String {
    let deps = deps.trim();
    if deps.is_empty() {
        return code.to_string();
    }

    let mut out = String::from("// [deps]\n");
    for line in deps.lines() {
        out.push_str("// ");
        out.push_str(line);
        out.push('\n');
    }
    out.push_str("// [/deps]\n\n");
    out.push_str(code);
    out
}

fn parse(raw: &str) -> (String, String) {
    let mut deps = String::new();
    let mut code_lines: Vec<&str> = Vec::new();
    let mut in_deps = false;
    let mut deps_done = false;

    for line in raw.lines() {
        if !deps_done && line.trim() == "// [deps]" {
            in_deps = true;
            continue;
        }
        if in_deps && line.trim() == "// [/deps]" {
            in_deps = false;
            deps_done = true;
            continue;
        }
        if in_deps {
            let content = line.strip_prefix("// ").unwrap_or(line.strip_prefix("//").unwrap_or(line));
            deps.push_str(content);
            deps.push('\n');
            continue;
        }
        code_lines.push(line);
    }

    let code = code_lines.join("\n").trim_start_matches('\n').to_string();
    (code, deps.trim_end().to_string())
}
