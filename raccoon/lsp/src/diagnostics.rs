use regex::Regex;
use tower_lsp::lsp_types::*;

pub fn generate_diagnostics(content: &str) -> Vec<Diagnostic> {
    let var_regex = Regex::new(r"^(var|const)\s+(\w+)\s*:\s*(\w+)\s*=\s*(.+);$").unwrap();
    let partial_var_regex = Regex::new(r"^(\w+)\s+(\w+)\s*:\s*(\w+)\s*=\s*(.+);$").unwrap();

    content
        .lines()
        .enumerate()
        .filter_map(|(line_num, line)| {
            let trimmed_line = line.trim();
            if let Some(captures) = var_regex.captures(trimmed_line) {
                let type_name = captures.get(3).unwrap().as_str();
                let value = captures.get(4).unwrap().as_str();

                match (type_name, value) {
                    ("int", v) if v.parse::<i32>().is_ok() => None,
                    ("bigint", v) if v.parse::<i64>().is_ok() => None,
                    ("uint", v) if v.parse::<u32>().is_ok() => None,
                    ("biguint", v) if v.parse::<u64>().is_ok() => None,
                    ("bool", v) if v == "true" || v == "false" => None,
                    ("float", v) if v.parse::<f32>().is_ok() => None,
                    ("double", v) if v.parse::<f64>().is_ok() => None,
                    ("char", v) if v.len() == 3 && v.starts_with("'") && v.ends_with("'") => None,
                    ("string", v) if v.starts_with("\"") && v.ends_with("\"") => None,
                    _ => Some(create_diagnostic(
                        line_num,
                        line,
                        "type ou valeur de variable invalide",
                    )),
                }
            } else if partial_var_regex.is_match(trimmed_line) {
                Some(create_diagnostic(
                    line_num,
                    line,
                    "mot-clé de déclaration invalide (utilisez 'var' ou 'const')",
                ))
            } else if trimmed_line.starts_with("var") || trimmed_line.starts_with("const") {
                Some(create_diagnostic(
                    line_num,
                    line,
                    "déclaration de variable invalide",
                ))
            } else {
                None
            }
        })
        .collect()
}

fn create_diagnostic(line_num: usize, line: &str, message: &str) -> Diagnostic {
    Diagnostic {
        range: Range::new(
            Position::new(line_num as u32, 0),
            Position::new(line_num as u32, line.len() as u32),
        ),
        severity: Some(DiagnosticSeverity::ERROR),
        message: message.to_string(),
        source: Some("mon-lsp".to_string()),
        ..Default::default()
    }
}
