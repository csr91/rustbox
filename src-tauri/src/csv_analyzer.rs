use rfd::FileDialog;
use std::fs;

pub struct CsvAnalysis {
    pub path: String,
    pub filename: String,
    pub headers: Vec<String>,
    pub row_count: usize,
    pub sample: Vec<Vec<String>>,
}

pub fn analyze() -> Result<Option<CsvAnalysis>, String> {
    let path = FileDialog::new()
        .add_filter("CSV", &["csv"][..])
        .pick_file();

    let path = match path {
        Some(p) => p,
        None => return Ok(None),
    };

    let filename = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();

    let raw = fs::read(&path).map_err(|e| e.to_string())?;
    let content = decode(&raw);
    let delimiter = detect_delimiter(&content);

    parse(&content, delimiter, path.to_string_lossy().as_ref(), &filename)
}

// UTF-8 con fallback a Latin-1 (común en archivos de bancos argentinos)
fn decode(raw: &[u8]) -> String {
    match std::str::from_utf8(raw) {
        Ok(s) => s.to_string(),
        Err(_) => raw.iter().map(|&b| b as char).collect(),
    }
}

// Detecta ';' vs ',' contando ocurrencias en las primeras líneas
fn detect_delimiter(content: &str) -> u8 {
    let sample: String = content.lines().take(5).collect::<Vec<_>>().join("\n");
    let semicolons = sample.matches(';').count();
    let commas = sample.matches(',').count();
    if semicolons >= commas { b';' } else { b',' }
}

// Encuentra la primera fila con el mayor número de campos (saltea metadata)
fn find_header_row(lines: &[&str], delimiter: char) -> usize {
    let counts: Vec<usize> = lines.iter().map(|l| l.split(delimiter).count()).collect();
    let max = *counts.iter().max().unwrap_or(&0);
    counts.iter().position(|&c| c == max).unwrap_or(0)
}

fn parse(content: &str, delimiter: u8, path: &str, filename: &str) -> Result<Option<CsvAnalysis>, String> {
    let lines: Vec<&str> = content.lines().filter(|l| !l.trim().is_empty()).collect();

    if lines.is_empty() {
        return Err("El archivo está vacío".to_string());
    }

    let header_idx = find_header_row(&lines, delimiter as char);
    let content_from_header = lines[header_idx..].join("\n");

    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(true)
        .from_reader(content_from_header.as_bytes());

    let headers: Vec<String> = rdr
        .headers()
        .map_err(|e| format!("No se pudieron leer los headers: {}", e))?
        .iter()
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty())
        .collect();

    if headers.is_empty() {
        return Err("No se encontraron columnas".to_string());
    }

    let mut sample: Vec<Vec<String>> = Vec::new();
    let mut row_count: usize = 0;

    for result in rdr.records() {
        let record = result.map_err(|e| e.to_string())?;
        if sample.len() < 3 {
            sample.push(record.iter().map(|f| f.trim().to_string()).collect());
        }
        row_count += 1;
    }

    Ok(Some(CsvAnalysis {
        path: path.to_string(),
        filename: filename.to_string(),
        headers,
        row_count,
        sample,
    }))
}
