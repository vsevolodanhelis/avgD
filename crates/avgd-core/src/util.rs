use url::Url;

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Case-insensitive glob match supporting `*` and `?`.
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    let t: Vec<char> = text.to_lowercase().chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star, mut mark) = (usize::MAX, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = pi;
            mark = ti;
            pi += 1;
        } else if star != usize::MAX {
            pi = star + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// Parses user input as an http(s) URL. Bare hosts like `bank.gov.ua` get https://.
pub fn normalize_url(input: &str) -> Result<Url, String> {
    let s = input.trim();
    if s.is_empty() || s.chars().any(|c| c.is_whitespace()) {
        return Err("not a url".into());
    }
    let candidate = if s.contains("://") {
        s.to_string()
    } else {
        format!("https://{}", s.trim_start_matches("//"))
    };
    let url = Url::parse(&candidate).map_err(|e| e.to_string())?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err("unsupported scheme".into());
    }
    match url.host_str() {
        Some(h) if h.contains('.') || h == "localhost" => {}
        _ => return Err("not a url".into()),
    }
    Ok(url)
}

pub fn looks_like_url(input: &str) -> bool {
    normalize_url(input).is_ok()
}

/// Normalizes a match pattern: ensures a scheme so it compares with normalized URLs.
pub fn normalize_pattern(pattern: &str) -> String {
    let p = pattern.trim();
    if p.contains("://") {
        p.to_string()
    } else {
        format!("https://{}", p.trim_start_matches("//"))
    }
}

/// URL used as origin identifier for provenance.
pub fn host_of(url: &str) -> Option<String> {
    Url::parse(url).ok().and_then(|u| u.host_str().map(|h| h.to_string()))
}

pub fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max).collect();
        out.push('…');
        out
    }
}

pub fn percent_encode_query(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globs() {
        assert!(glob_match("https://bank.gov.ua/ua/about/structure*", "https://bank.gov.ua/ua/about/structure"));
        assert!(glob_match("https://bank.gov.ua/*", "https://bank.gov.ua/ua/x?y=1"));
        assert!(!glob_match("https://bank.gov.ua/ua/about/*", "https://bank.gov.ua/"));
        assert!(glob_match("*example*", "https://EXAMPLE.com/a"));
    }

    #[test]
    fn urls() {
        assert!(normalize_url("bank.gov.ua").is_ok());
        assert!(normalize_url("https://bank.gov.ua/ua/about/structure").is_ok());
        assert!(normalize_url("Іваненко").is_err());
        assert!(normalize_url("Шевченко Т.Г.").is_err());
        assert!(normalize_url("https://www.rada.gov.ua/structure_parlam").is_ok());
        assert_eq!(normalize_url("bank.gov.ua").unwrap().host_str(), Some("bank.gov.ua"));
    }
}
