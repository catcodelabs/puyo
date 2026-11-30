use std::fs;
use std::path::PathBuf;

#[derive(Default, Debug)]
pub struct PuyoConfig {
    pub post_upgrade_hooks: Vec<String>,
}

impl PuyoConfig {
    pub fn load() -> Self {
        let mut config = PuyoConfig::default();

        let Some(config_path) = dirs_config_path() else {
            return config;
        };

        if !config_path.exists() {
            return config;
        }

        let Ok(content) = fs::read_to_string(&config_path) else {
            return config;
        };

        let mut in_hooks_section = false;
        let mut in_post_upgrade_array = false;
        let mut array_buf = String::new();

        for raw_line in content.lines() {
            let line = strip_toml_comment(raw_line).trim();
            if line.is_empty() {
                continue;
            }

            if !in_post_upgrade_array && line.starts_with('[') && line.ends_with(']') {
                in_hooks_section = line == "[hooks]";
                continue;
            }

            if !in_hooks_section {
                continue;
            }

            if in_post_upgrade_array {
                array_buf.push(' ');
                array_buf.push_str(line);
                if line.ends_with(']') {
                    config.post_upgrade_hooks = parse_toml_string_array(&array_buf);
                    array_buf.clear();
                    in_post_upgrade_array = false;
                }
                continue;
            }

            if let Some((key, val)) = line.split_once('=') {
                if key.trim() == "post_upgrade" {
                    let val = val.trim();
                    if val.starts_with('[') && val.ends_with(']') {
                        config.post_upgrade_hooks = parse_toml_string_array(val);
                    } else if val.starts_with('[') {
                        in_post_upgrade_array = true;
                        array_buf.clear();
                        array_buf.push_str(val);
                    }
                }
            }
        }

        config
    }
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;

    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_double => escaped = true,
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            '#' if !in_single && !in_double => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn dirs_config_path() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .map(|p| p.join("puyo").join("config.toml"))
}

fn parse_toml_string_array(val: &str) -> Vec<String> {
    let mut results = Vec::new();
    let trimmed = val.trim();
    if !(trimmed.starts_with('[') && trimmed.ends_with(']')) {
        return results;
    }

    let inner = &trimmed[1..trimmed.len() - 1];
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;

    for ch in inner.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            continue;
        }
        match ch {
            '\\' if quote == Some('"') => {
                escaped = true;
                current.push(ch);
            }
            '"' | '\'' => {
                if quote == Some(ch) {
                    quote = None;
                } else if quote.is_none() {
                    quote = Some(ch);
                }
                current.push(ch);
            }
            ',' if quote.is_none() => {
                push_cleaned_item(&mut results, &current);
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    push_cleaned_item(&mut results, &current);
    results
}

fn push_cleaned_item(results: &mut Vec<String>, raw: &str) {
    let s = raw.trim();
    if s.is_empty() {
        return;
    }
    let unquoted = if (s.starts_with('"') && s.ends_with('"') && s.len() >= 2)
        || (s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2)
    {
        &s[1..s.len() - 1]
    } else {
        s
    };
    if !unquoted.is_empty() {
        results.push(unquoted.to_string());
    }
}