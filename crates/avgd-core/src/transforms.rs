use regex::Regex;

/// Applies a pipeline of simple, declarative string transforms.
/// Unknown transforms are ignored (keeps old sources forward-compatible).
pub fn apply_transforms(value: String, transforms: &[String]) -> String {
    apply_transforms_with_base(value, transforms, None)
}

/// Same as [`apply_transforms`], with a base URL enabling the `abs_url` transform.
pub fn apply_transforms_with_base(mut value: String, transforms: &[String], base_url: Option<&str>) -> String {
    for raw in transforms {
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }
        if t == "trim" {
            value = value.trim().to_string();
        } else if t == "collapse_ws" {
            value = value.split_whitespace().collect::<Vec<_>>().join(" ");
        } else if t == "abs_url" {
            if let Some(base) = base_url {
                let v = value.trim();
                if !v.is_empty() && !v.starts_with('#') && !v.to_ascii_lowercase().starts_with("javascript:") && !v.to_ascii_lowercase().starts_with("data:") && !v.to_ascii_lowercase().starts_with("mailto:") {
                    if let Ok(u) = url::Url::parse(base).and_then(|b| b.join(v)) {
                        value = u.to_string();
                    }
                }
            }
        } else if t == "digits_only" {
            value = value.chars().filter(|c| c.is_ascii_digit()).collect();
        } else if t == "lower" {
            value = value.to_lowercase();
        } else if t == "upper" {
            value = value.to_uppercase();
        } else if let Some(rest) = t.strip_prefix("strip_prefix:") {
            if let Some(v) = value.trim_start().strip_prefix(rest) {
                value = v.trim_start().to_string();
            }
        } else if let Some(rest) = t.strip_prefix("strip_suffix:") {
            if let Some(v) = value.trim_end().strip_suffix(rest) {
                value = v.trim_end().to_string();
            }
        } else if let Some(rest) = t.strip_prefix("default:") {
            if value.trim().is_empty() {
                value = rest.to_string();
            }
        } else if let Some(rest) = t.strip_prefix("truncate:") {
            if let Ok(n) = rest.trim().parse::<usize>() {
                value = value.chars().take(n).collect();
            }
        } else if let Some(fmt) = t.strip_prefix("date_iso:") {
            if let Some(iso) = parse_date_to_iso(&value, fmt) {
                value = iso;
            }
        } else if let Some(rest) = t.strip_prefix("regex_replace:") {
            let mut parts = rest.splitn(3, ':');
            if let (Some(pat), Some(repl)) = (parts.next(), parts.next()) {
                if let Ok(re) = Regex::new(pat) {
                    value = re.replace_all(&value, repl).to_string();
                }
            }
        }
    }
    value
}

fn escape_regex_char(c: char) -> String {
    if "\\.^$|?()[]{}+*".contains(c) {
        format!("\\{c}")
    } else {
        c.to_string()
    }
}

/// Parses `value` according to `fmt` (tokens yyyy/YYYY, MM/M, dd/d) and returns ISO yyyy-MM-dd.
pub fn parse_date_to_iso(value: &str, fmt: &str) -> Option<String> {
    let mut re = String::from(r"^\s*");
    let chars: Vec<char> = fmt.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let rest: String = chars[i..].iter().collect();
        if rest.starts_with("yyyy") || rest.starts_with("YYYY") {
            re.push_str("(?P<y>\\d{4})");
            i += 4;
        } else if rest.starts_with("MM") {
            re.push_str("(?P<m>\\d{2})");
            i += 2;
        } else if rest.starts_with("dd") {
            re.push_str("(?P<d>\\d{2})");
            i += 2;
        } else if rest.starts_with('M') {
            re.push_str("(?P<m>\\d{1,2})");
            i += 1;
        } else if rest.starts_with('d') {
            re.push_str("(?P<d>\\d{1,2})");
            i += 1;
        } else {
            re.push_str(&escape_regex_char(chars[i]));
            i += 1;
        }
    }
    re.push_str(r"(?:[T\s].*)?$");
    let rx = Regex::new(&re).ok()?;
    let caps = rx.captures(value)?;
    let y: u32 = caps.name("y")?.as_str().parse().ok()?;
    let m: u32 = caps.name("m")?.as_str().parse().ok()?;
    let d: u32 = caps.name("d")?.as_str().parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || !(1900..=2100).contains(&y) {
        return None;
    }
    Some(format!("{y:04}-{m:02}-{d:02}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(parse_date_to_iso("14.03.1987", "dd.MM.yyyy").as_deref(), Some("1987-03-14"));
        assert_eq!(parse_date_to_iso("1987-03-14", "yyyy-MM-dd").as_deref(), Some("1987-03-14"));
        assert_eq!(parse_date_to_iso("1987-03-14T10:00:00Z", "yyyy-MM-dd").as_deref(), Some("1987-03-14"));
        assert_eq!(parse_date_to_iso("5.3.1990", "d.M.yyyy").as_deref(), Some("1990-03-05"));
        assert_eq!(parse_date_to_iso("32.13.1990", "dd.MM.yyyy"), None);
        assert_eq!(parse_date_to_iso("abc", "dd.MM.yyyy"), None);
    }

    #[test]
    fn pipeline() {
        let t = vec!["collapse_ws".to_string(), "digits_only".to_string()];
        assert_eq!(apply_transforms(" 0123 456 789 ".into(), &t), "0123456789");
        let t = vec!["trim".to_string(), "regex_replace:\\s+:-".to_string()];
        assert_eq!(apply_transforms(" a  b ".into(), &t), "a-b");
    }
}
