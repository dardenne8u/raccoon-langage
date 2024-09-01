use regex::Regex;
use std::collections::HashMap;
use tower_lsp::lsp_types::*;

#[derive(Debug)]
enum Identifier {
    CLASS(String),
    FUNCTION(String, Vec<String>, Option<String>),
    IF(String),
    ELSE,
    ELSEIF(String),
    WHILE(String),
    SWITCH(String),
    FOR(String, String),
    Error(String),
}

fn create_regex(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap()
}

lazy_static::lazy_static! {
    static ref CLASS_REGEX: Regex = create_regex(r"^\}*\s*class\s+\w+\s*(\{\s*(//[\s\w]*)?)\s*\{*\s*$");
    static ref FUNCTION_REGEX: Regex = create_regex(r"^\}*\s*(static\s+)?f\s+\w+\s*\(([\s\w:,\[\]]*)\)\s*(:\s*[\w\[\]]+)?\s*\{*\s*");
    static ref IF_REGEX: Regex = create_regex(r"^(\}*\s*if)\s*\(\s*(\w+|\w+\(.*\))(\s*(==|!=|\|\||&&)\s*(\w+|\w+\([\w\d]*\))\s*)*\s*\)\s*\{*\s*$");
    static ref ELSEIF_REGEX: Regex = create_regex(r"^\}*\s*(else)\s+(if)\s*\(\s*(\w+|\w+\(.*\))(\s*(==|!=|\|\||&&)\s*(\w+|\w+\([\w\d]*\))\s*)*\s*\)\s*\{*\s*$");
    static ref ELSE_REGEX: Regex = create_regex(r"^\}*\s*else\s*\{*\s*$");
    static ref FOR_REGEX: Regex = create_regex(r"^\}*\s*for\s*\(var\s+(\w+)\s+in\s+(\w+|\w+\(.*\))\s*\)\s*\{*\s*$");
    static ref WHILE_REGEX: Regex = create_regex(r"^\}*\s*(while)\s*\(\s*(\w+|\w+\(.*\))(\s*(==|!=|\|\||&&)\s*(\w+|\w+\(.*\))\s*)*\)\s*\{*\s*$");
    static ref SWITCH_REGEX: Regex = create_regex(r"^\}*\s*(switch)\s*\(\s*(\w+|\w+\(.*\))\s*\)\s*\{*\s*$");
    static ref VAR_REGEX: Regex = create_regex(r"^((static\s+)?(var|const))\s+(\w+)\s*:\s*(\w+)\s*=\s*(.+);$");
    static ref PARTIAL_VAR_REGEX: Regex = create_regex(r"^(\w+)\s+(\w+)\s*:\s*(\w+)\s*=\s*(.+);$");
    static ref KEYWORD_REGEX: Regex = create_regex(r"^\s*(((static)?\s+(f\s+|var|const))|(class|f\s+|if|(else\s+if)|else|for|while|switch))");
}

fn get_identifier(line: &str) -> Option<Identifier> {
    if let Some(captures) = KEYWORD_REGEX.captures(line) {
        let keyword = captures.get(1).unwrap().as_str();
        match keyword {
            "class" => {
                if let Some(caps) = CLASS_REGEX.captures(line) {
                    caps.get(1)
                        .map(|m| Identifier::CLASS(m.as_str().trim().to_string()))
                } else {
                    Some(Identifier::Error("Invalid class declaration".to_string()))
                }
            }
            "f" => {
                if let Some(caps) = FUNCTION_REGEX.captures(line) {
                    let name = caps.get(2).map_or("", |m| m.as_str()).to_string();
                    let params = caps.get(3).map_or(vec![], |m| {
                        m.as_str()
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .collect()
                    });
                    let return_type = caps.get(4).map(|m| m.as_str().trim().to_string());
                    Some(Identifier::FUNCTION(name, params, return_type))
                } else {
                    Some(Identifier::Error(
                        "Invalid function declaration".to_string(),
                    ))
                }
            }
            "if" => {
                if let Some(caps) = IF_REGEX.captures(line) {
                    caps.get(2).map(|m| Identifier::IF(m.as_str().to_string()))
                } else {
                    Some(Identifier::Error("Invalid if statement".to_string()))
                }
            }
            "else if" => {
                if let Some(caps) = ELSEIF_REGEX.captures(line) {
                    caps.get(3)
                        .map(|m| Identifier::ELSEIF(m.as_str().to_string()))
                } else {
                    Some(Identifier::Error("Invalid else if statement".to_string()))
                }
            }
            "else" => {
                if ELSE_REGEX.is_match(line) {
                    Some(Identifier::ELSE)
                } else {
                    Some(Identifier::Error("Invalid else statement".to_string()))
                }
            }
            "for" => {
                if let Some(caps) = FOR_REGEX.captures(line) {
                    let var = caps.get(1).map_or("", |m| m.as_str()).to_string();
                    let iterable = caps.get(2).map_or("", |m| m.as_str()).to_string();
                    Some(Identifier::FOR(var, iterable))
                } else {
                    Some(Identifier::Error("Invalid for loop".to_string()))
                }
            }
            "while" => {
                if let Some(caps) = WHILE_REGEX.captures(line) {
                    caps.get(2)
                        .map(|m| Identifier::WHILE(m.as_str().to_string()))
                } else {
                    Some(Identifier::Error("Invalid while loop".to_string()))
                }
            }
            "switch" => {
                if let Some(caps) = SWITCH_REGEX.captures(line) {
                    caps.get(2)
                        .map(|m| Identifier::SWITCH(m.as_str().to_string()))
                } else {
                    Some(Identifier::Error("Invalid switch statement".to_string()))
                }
            }
            _ => None,
        }
    } else {
        None
    }
}

fn validate_int(value: &str) -> bool {
    value.parse::<i32>().is_ok()
}

fn validate_bigint(value: &str) -> bool {
    value.parse::<i64>().is_ok()
}

fn validate_uint(value: &str) -> bool {
    value.parse::<u32>().is_ok()
}

fn validate_biguint(value: &str) -> bool {
    value.parse::<u64>().is_ok()
}

fn validate_bool(value: &str) -> bool {
    value == "true" || value == "false"
}

fn validate_float(value: &str) -> bool {
    value.parse::<f32>().is_ok()
}

fn validate_double(value: &str) -> bool {
    value.parse::<f64>().is_ok()
}

fn validate_char(value: &str) -> bool {
    value.len() == 3 && value.starts_with('\'') && value.ends_with('\'')
}

fn validate_string(value: &str) -> bool {
    value.starts_with('"') && value.ends_with('"')
}

fn def_var_verify(line_num: usize, line: &str) -> Option<Diagnostic> {
    let trimmed_line = line.trim();
    if let Some(captures) = VAR_REGEX.captures(trimmed_line) {
        let type_name = captures.get(5).unwrap().as_str();
        let value = captures.get(6).unwrap().as_str();
        let is_valid = match type_name {
            "int" => validate_int(value),
            "bigint" => validate_bigint(value),
            "uint" => validate_uint(value),
            "biguint" => validate_biguint(value),
            "bool" => validate_bool(value),
            "float" => validate_float(value),
            "double" => validate_double(value),
            "char" => validate_char(value),
            "string" => validate_string(value),
            _ => false,
        };

        if !is_valid {
            Some(create_diagnostic(
                line_num,
                line,
                &format!("Type ou valeur de variable invalide pour {}", type_name),
            ))
        } else {
            None
        }
    } else if PARTIAL_VAR_REGEX.is_match(trimmed_line) {
        Some(create_diagnostic(
            line_num,
            line,
            "Mot-clé de déclaration invalide (utilisez 'var' ou 'const')",
        ))
    } else if trimmed_line.starts_with("var") || trimmed_line.starts_with("const") {
        Some(create_diagnostic(
            line_num,
            line,
            "Déclaration de variable invalide",
        ))
    } else {
        None
    }
}

pub fn generate_diagnostics(content: &str) -> Vec<Diagnostic> {
    let mut bracket_stack: Vec<usize> = Vec::new();
    let mut diagnostics = Vec::new();
    let mut identifier_dict: HashMap<String, HashMap<String, Vec<String>>> = HashMap::new();

    for (index, line) in content.lines().enumerate() {
        let line_num = index + 1;

        if let Some(diagnostic) = def_var_verify(line_num, line) {
            diagnostics.push(diagnostic);
        }

        for (_col, item) in line.chars().enumerate() {
            match item {
                '{' => bracket_stack.push(index),
                '}' => {
                    if bracket_stack.is_empty() {
                        diagnostics.push(create_diagnostic(
                            index + 1,
                            line,
                            "unexpected closing delimiter",
                        ));
                    } else {
                        bracket_stack.pop();
                    }
                }
                _ => {}
            }
        }

        if let Some(identifier) = get_identifier(line) {
            match identifier {
                Identifier::CLASS(name) => {
                    identifier_dict
                        .entry("CLASS".to_string())
                        .or_insert_with(HashMap::new)
                        .insert(name, vec![]);
                }
                Identifier::FUNCTION(name, params, return_type) => {
                    let mut param_info = params;
                    if let Some(rt) = return_type {
                        param_info.push(rt);
                    }
                    identifier_dict
                        .entry("FONCTION".to_string())
                        .or_insert_with(HashMap::new)
                        .insert(name, param_info);
                }
                Identifier::IF(condition) => {
                    identifier_dict
                        .entry("IF".to_string())
                        .or_insert_with(HashMap::new)
                        .insert(format!("if_{}", index), vec![condition]);
                }
                Identifier::ELSE => {
                    identifier_dict
                        .entry("ELSE".to_string())
                        .or_insert_with(HashMap::new)
                        .insert(format!("else_{}", index), vec![]);
                }
                Identifier::ELSEIF(condition) => {
                    identifier_dict
                        .entry("ELSEIF".to_string())
                        .or_insert_with(HashMap::new)
                        .insert(format!("elseif_{}", index), vec![condition]);
                }
                Identifier::WHILE(condition) => {
                    identifier_dict
                        .entry("WHILE".to_string())
                        .or_insert_with(HashMap::new)
                        .insert(format!("while_{}", index), vec![condition]);
                }
                Identifier::SWITCH(expression) => {
                    identifier_dict
                        .entry("SWITCH".to_string())
                        .or_insert_with(HashMap::new)
                        .insert(format!("switch_{}", index), vec![expression]);
                }
                Identifier::FOR(var, iterable) => {
                    identifier_dict
                        .entry("FOR".to_string())
                        .or_insert_with(HashMap::new)
                        .insert(format!("for_{}", index), vec![var, iterable]);
                }
                Identifier::Error(message) => {
                    diagnostics.push(create_diagnostic(line_num, line, &message));
                }
            }
        }
    }

    while let Some(line_num) = bracket_stack.pop() {
        let line = content.lines().nth(line_num).unwrap_or("");
        let diagnostic = create_diagnostic(
            line_num + 1,
            line,
            "this delimiter might not be properly closed...",
        );
        diagnostics.push(diagnostic);
    }

    diagnostics
}

fn create_diagnostic(line_num: usize, line: &str, message: &str) -> Diagnostic {
    Diagnostic {
        range: Range::new(
            Position::new((line_num - 1) as u32, 0),
            Position::new((line_num - 1) as u32, line.len() as u32),
        ),
        severity: Some(DiagnosticSeverity::ERROR),
        message: message.to_string(),
        source: Some("raccoon-lsp".to_string()),
        ..Default::default()
    }
}
