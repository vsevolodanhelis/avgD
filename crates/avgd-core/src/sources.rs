use crate::util::{glob_match, normalize_pattern};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn default_kind() -> String {
    "html".to_string()
}
fn default_true() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct RowSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_pages: Option<u32>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct FieldSpec {
    pub key: String,
    #[serde(default)]
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_en: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transform: Vec<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub page: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub join: Option<String>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct RegistryMeta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

impl RegistryMeta {
    pub fn cleaned(&self) -> RegistryMeta {
        let clean = |v: &Option<String>| v.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(|s| s.to_string());
        RegistryMeta {
            category: clean(&self.category),
            organization: clean(&self.organization),
            country: clean(&self.country),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct RequestSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delay_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub headers: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cookie_file: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SourceDef {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_en: Option<String>,
    #[serde(default = "default_kind")]
    pub kind: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(rename = "match", default)]
    pub matches: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registry: Option<RegistryMeta>,
    #[serde(default)]
    pub row: RowSpec,
    #[serde(default)]
    pub fields: Vec<FieldSpec>,
    #[serde(default)]
    pub request: RequestSpec,
    #[serde(skip)]
    pub builtin: bool,
}

impl SourceDef {
    pub fn is_json(&self) -> bool {
        self.kind == "json"
    }

    /// Effective registry metadata: explicit `[registry]` values, with the
    /// source name used as the organization for custom sources without a block.
    pub fn registry_meta(&self) -> RegistryMeta {
        let meta = self.registry.as_ref().map(|m| m.cleaned()).unwrap_or_default();
        RegistryMeta {
            category: meta.category,
            organization: meta.organization.or_else(|| Some(self.name.trim().to_string()).filter(|s| !s.is_empty())),
            country: meta.country,
        }
    }

    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).unwrap_or_default()
    }

    pub fn validate(&self) -> Result<(), String> {
        let id = self.id.trim();
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') || id.len() > 60 {
            return Err("id: лише латиниця, цифри, «-» та «_» (до 60 символів)".into());
        }
        if self.name.trim().is_empty() {
            return Err("name: назва обов'язкова".into());
        }
        if self.kind != "html" && self.kind != "json" {
            return Err("kind: підтримуються лише «html» та «json»".into());
        }
        if self.matches.is_empty() && self.search_url.is_none() && self.url.is_none() {
            return Err("match: додайте хоча б один шаблон URL, або url/search_url".into());
        }
        for m in &self.matches {
            if m.trim().is_empty() || m.trim() == "*" && self.matches.len() > 1 {
                // '*' alone is technically valid but only meaningful as the single pattern
            }
        }
        if let Some(cf) = &self.request.cookie_file {
            if cf.contains('/') || cf.contains('\\') || cf.contains("..") || cf.trim().is_empty() {
                return Err("cookie_file: лише ім'я файлу в теці даних, без шляхів".into());
            }
        }
        if let Some(d) = self.request.delay_ms {
            if d > 60_000 {
                return Err("request.delay_ms: не більше 60000".into());
            }
        }
        if let Some(mp) = self.row.max_pages {
            if mp == 0 || mp > 200 {
                return Err("row.max_pages: від 1 до 200".into());
            }
        }
        if let Some(reg) = &self.registry {
            for (label, value) in [("category", &reg.category), ("organization", &reg.organization), ("country", &reg.country)] {
                if let Some(v) = value {
                    if v.trim().chars().count() > 200 {
                        return Err(format!("registry.{label}: не довше 200 символів"));
                    }
                }
            }
        }
        if self.is_json() {
            if let Some(p) = &self.row.pointer {
                if !p.is_empty() && !p.starts_with('/') {
                    return Err("row.pointer: JSON Pointer має починатися з «/»".into());
                }
            }
        } else if let Some(s) = &self.row.selector {
            if !s.trim().is_empty() {
                scraper::Selector::parse(s.trim()).map_err(|e| format!("row.selector: некоректний CSS-селектор ({e:?})"))?;
            }
        }
        if self.fields.is_empty() {
            return Err("fields: додайте хоча б одне поле".into());
        }
        let mut seen = std::collections::HashSet::new();
        for (i, f) in self.fields.iter().enumerate() {
            let n = i + 1;
            let key = f.key.trim();
            if key.is_empty() {
                return Err(format!("поле №{n}: key обов'язковий"));
            }
            if !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
                return Err(format!("поле «{key}»: key — лише латиниця, цифри, «_», «-»"));
            }
            if !seen.insert(key.to_string()) {
                return Err(format!("поле «{key}»: ключ повторюється"));
            }
            if f.label.trim().is_empty() {
                return Err(format!("поле «{key}»: label обов'язковий"));
            }
            // Empty pointer = the source does not publish this field; the column stays empty.
            if self.is_json() {
                let p = f.pointer.as_deref().unwrap_or("").trim();
                if !p.is_empty() && !p.starts_with('/') {
                    return Err(format!("поле «{key}»: pointer має починатися з «/»"));
                }
            } else if !f.selector.as_deref().unwrap_or("").trim().is_empty() {
                let s = f.selector.as_deref().unwrap_or("").trim();
                // A leading `+` or `~` addresses the row's next/following element siblings.
                let s = s.strip_prefix('+').or_else(|| s.strip_prefix('~')).unwrap_or(s).trim();
                let (css, _attr) = split_selector_attr(s);
                if css.trim().is_empty() {
                    return Err(format!("поле «{key}»: порожній CSS-селектор"));
                }
                scraper::Selector::parse(css.trim())
                    .map_err(|e| format!("поле «{key}»: некоректний CSS-селектор ({e:?})"))?;
            }
            for t in &f.transform {
                validate_transform(t.trim()).map_err(|e| format!("поле «{key}»: {e}"))?;
            }
        }
        Ok(())
    }
}

fn validate_transform(t: &str) -> Result<(), String> {
    if t.is_empty() {
        return Ok(());
    }
    let known = ["trim", "collapse_ws", "abs_url", "digits_only", "lower", "upper", "strip_prefix:", "strip_suffix:", "default:", "truncate:", "date_iso:", "regex_replace:"];
    if known.iter().any(|k| t == *k || (k.ends_with(':') && t.starts_with(k))) {
        if let Some(rest) = t.strip_prefix("regex_replace:") {
            let mut parts = rest.splitn(3, ':');
            let pat = parts.next().unwrap_or("");
            let repl = parts.next();
            if pat.is_empty() || repl.is_none() {
                return Err("regex_replace:<шаблон>:<заміна>".into());
            }
            regex::Regex::new(pat).map_err(|e| format!("regex_replace: некоректний regex ({e})"))?;
        }
        if let Some(rest) = t.strip_prefix("truncate:") {
            rest.trim().parse::<usize>().map_err(|_| "truncate:<число>".to_string())?;
        }
        if let Some(rest) = t.strip_prefix("date_iso:") {
            if rest.trim().is_empty() {
                return Err("date_iso:<формат>, напр. date_iso:dd.MM.yyyy".into());
            }
        }
        return Ok(());
    }
    Err(format!("невідома трансформація «{t}»"))
}

/// Splits "css@attr" into ("css", Some("attr")). Only a simple trailing @ident counts.
pub fn split_selector_attr(selector: &str) -> (&str, Option<&str>) {
    if let Some((css, attr)) = selector.rsplit_once('@') {
        let a = attr.trim();
        if !a.is_empty() && a.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ':') && !css.trim().is_empty() {
            return (css, Some(a));
        }
    }
    (selector, None)
}

#[derive(Serialize, Clone, Debug)]
pub struct SourceSummary {
    pub id: String,
    pub name: String,
    pub name_en: Option<String>,
    pub kind: String,
    pub enabled: bool,
    pub builtin: bool,
    #[serde(rename = "match")]
    pub matches: Vec<String>,
    pub url: Option<String>,
    pub search_url: Option<String>,
    pub description: Option<String>,
    pub registry: RegistryMeta,
    pub field_count: usize,
}

impl SourceDef {
    pub fn summary(&self) -> SourceSummary {
        SourceSummary {
            id: self.id.clone(),
            name: self.name.clone(),
            name_en: self.name_en.clone(),
            kind: self.kind.clone(),
            enabled: self.enabled,
            builtin: self.builtin,
            matches: self.matches.clone(),
            url: self.url.clone(),
            search_url: self.search_url.clone(),
            description: self.description.clone(),
            registry: self.registry_meta(),
            field_count: self.fields.len(),
        }
    }
}

pub struct Registry {
    pub data_dir: PathBuf,
    pub defs: Vec<SourceDef>,
    pub errors: Vec<String>,
}

pub fn custom_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("sources")
}

pub fn parse_def(text: &str) -> Result<SourceDef, String> {
    let mut def: SourceDef = toml::from_str(text).map_err(|e| format!("Помилка TOML: {e}"))?;
    def.builtin = false;
    def.validate()?;
    Ok(def)
}

pub fn write_custom(data_dir: &Path, text: &str) -> Result<SourceDef, String> {
    let def = parse_def(text)?;
    let dir = custom_dir(data_dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Не вдалося створити теку джерел: {e}"))?;
    std::fs::write(dir.join(format!("{}.toml", def.id)), text).map_err(|e| format!("Не вдалося зберегти джерело: {e}"))?;
    Ok(def)
}

pub fn delete_custom(data_dir: &Path, id: &str) -> Result<bool, String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err("Некоректний id".into());
    }
    let p = custom_dir(data_dir).join(format!("{id}.toml"));
    if p.exists() {
        std::fs::remove_file(p).map_err(|e| format!("Не вдалося видалити файл: {e}"))?;
        Ok(true)
    } else {
        Ok(false)
    }
}

impl Registry {
    pub fn load(data_dir: &Path, builtin: &[(&str, &str)]) -> Registry {
        let mut errors = Vec::new();
        let mut custom: Vec<SourceDef> = Vec::new();
        let mut builtin_defs: Vec<SourceDef> = Vec::new();

        for (_id, text) in builtin {
            match toml::from_str::<SourceDef>(text) {
                Ok(mut d) => {
                    d.builtin = true;
                    if let Err(e) = d.validate() {
                        errors.push(format!("Вбудоване джерело «{}» некоректне: {e}", d.id));
                    } else {
                        builtin_defs.push(d);
                    }
                }
                Err(e) => errors.push(format!("Вбудоване джерело не читається: {e}")),
            }
        }

        let dir = custom_dir(data_dir);
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(rd) = std::fs::read_dir(&dir) {
            let mut files: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().and_then(|s| s.to_str()) == Some("toml")).collect();
            files.sort();
            for f in files {
                let fname = f.file_name().and_then(|s| s.to_str()).unwrap_or("?").to_string();
                match std::fs::read_to_string(&f).map_err(|e| e.to_string()).and_then(|t| parse_def(&t)) {
                    Ok(d) => custom.push(d),
                    Err(e) => errors.push(format!("{fname}: {e}")),
                }
            }
        }

        custom.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        builtin_defs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

        let overridden: std::collections::HashSet<String> = custom.iter().map(|c| c.id.clone()).collect();
        let mut defs: Vec<SourceDef> = custom;
        for b in builtin_defs {
            if !overridden.contains(&b.id) {
                defs.push(b);
            }
        }

        Registry { data_dir: data_dir.to_path_buf(), defs, errors }
    }

    pub fn get(&self, id: &str) -> Option<&SourceDef> {
        self.defs.iter().find(|d| d.id == id)
    }

    pub fn summaries(&self) -> Vec<SourceSummary> {
        self.defs.iter().map(|d| d.summary()).collect()
    }

    /// First enabled source whose `match` globs cover the URL.
    pub fn match_url(&self, url: &str) -> Option<&SourceDef> {
        for d in self.defs.iter().filter(|d| d.enabled) {
            for p in &d.matches {
                let pat = normalize_pattern(p);
                if pat.is_empty() {
                    continue;
                }
                if glob_match(&pat, url) {
                    return Some(d);
                }
            }
        }
        None
    }

    /// Source whose entry URL lives on the same host (used when the user types a bare domain).
    pub fn find_by_host(&self, host: &str) -> Option<&SourceDef> {
        self.defs
            .iter()
            .filter(|d| d.enabled)
            .find(|d| d.url.as_deref().and_then(|u| url::Url::parse(u).ok()).and_then(|u| u.host_str().map(|h| h.eq_ignore_ascii_case(host))).unwrap_or(false))
    }

    pub fn search_candidates(&self) -> Vec<&SourceDef> {
        self.defs.iter().filter(|d| d.enabled && d.search_url.is_some()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOML_HTML: &str = r#"
id = "demo"
name = "Демо"
match = ["https://example.gov.ua/list*"]

[row]
selector = "table tr"
next = "a.next"

[[fields]]
key = "pib"
label = "ПІБ"
selector = "td:nth-child(1) @href"
transform = ["collapse_ws"]
"#;

    #[test]
    fn parses_and_validates() {
        let d = parse_def(TOML_HTML).unwrap();
        assert_eq!(d.fields.len(), 1);
        assert!(d.validate().is_ok());
        let (css, attr) = split_selector_attr("td:nth-child(1) @href");
        assert_eq!(css.trim(), "td:nth-child(1)");
        assert_eq!(attr, Some("href"));
        let round = d.to_toml();
        let d2 = parse_def(&round).unwrap();
        assert_eq!(d2.id, "demo");
        assert_eq!(d2.fields[0].selector.as_deref(), Some("td:nth-child(1) @href"));
    }

    #[test]
    fn catches_errors() {
        let bad = TOML_HTML.replace("selector = \"td:nth-child(1) @href\"", "selector = \"td[@href\"");
        assert!(parse_def(&bad).is_err());
        let bad2 = TOML_HTML.replace("transform = [\"collapse_ws\"]", "transform = [\"nope\"]");
        assert!(parse_def(&bad2).is_err());
    }
}
