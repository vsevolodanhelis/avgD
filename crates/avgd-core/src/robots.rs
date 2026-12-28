use crate::util::glob_match;

#[derive(Clone, Debug)]
struct Rule {
    allow: bool,
    pattern: String,
}

#[derive(Clone, Debug, Default)]
struct Group {
    agents: Vec<String>,
    rules: Vec<Rule>,
    delay: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct Robots {
    groups: Vec<Group>,
    /// When true (robots.txt absent / 404) everything is allowed.
    pub allow_all: bool,
}

#[derive(Clone, Debug)]
pub struct RobotsVerdict {
    pub allowed: bool,
    pub crawl_delay_ms: u64,
}

impl Robots {
    pub fn allow_all() -> Self {
        Self { groups: Vec::new(), allow_all: true }
    }

    pub fn parse(text: &str) -> Self {
        let mut groups: Vec<Group> = Vec::new();
        let mut current = Group::default();
        let mut in_rules = false;
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((k, v)) = line.split_once(':') else { continue };
            let key = k.trim().to_lowercase();
            let val = v.trim();
            match key.as_str() {
                "user-agent" => {
                    if in_rules {
                        groups.push(std::mem::take(&mut current));
                        in_rules = false;
                    }
                    current.agents.push(val.to_lowercase());
                }
                "allow" | "disallow" => {
                    in_rules = true;
                    if !val.is_empty() {
                        current.rules.push(Rule { allow: key == "allow", pattern: val.to_string() });
                    }
                }
                "crawl-delay" => {
                    in_rules = true;
                    if let Ok(secs) = val.parse::<f64>() {
                        if secs.is_finite() && secs >= 0.0 {
                            current.delay = Some(secs.ceil() as u64);
                        }
                    }
                }
                _ => {}
            }
        }
        if !current.agents.is_empty() {
            groups.push(current);
        }
        Self { groups, allow_all: false }
    }

    /// Checks `path_and_query` for our crawler token. Longest-match wins, Allow wins ties.
    pub fn check(&self, path_and_query: &str, agent_token: &str) -> RobotsVerdict {
        if self.allow_all || self.groups.is_empty() {
            return RobotsVerdict { allowed: true, crawl_delay_ms: 0 };
        }
        let token = agent_token.to_lowercase();
        let specific: Vec<&Group> = self.groups.iter().filter(|g| g.agents.iter().any(|a| a.contains(&token))).collect();
        let selected: Vec<&Group> = if !specific.is_empty() {
            specific
        } else {
            self.groups.iter().filter(|g| g.agents.iter().any(|a| a == "*")).collect()
        };
        if selected.is_empty() {
            return RobotsVerdict { allowed: true, crawl_delay_ms: 0 };
        }
        let path = if path_and_query.is_empty() { "/" } else { path_and_query };
        let mut best_len: usize = 0;
        let mut best_allow = true;
        let mut delay = 0u64;
        for g in &selected {
            if let Some(d) = g.delay {
                delay = delay.max(d);
            }
            for r in &g.rules {
                if rule_matches(&r.pattern, path) {
                    let len = r.pattern.len();
                    if len > best_len {
                        best_len = len;
                        best_allow = r.allow;
                    } else if len == best_len && r.allow {
                        best_allow = true;
                    }
                }
            }
        }
        RobotsVerdict { allowed: best_allow, crawl_delay_ms: delay * 1000 }
    }
}

fn rule_matches(pattern: &str, path: &str) -> bool {
    if pattern.is_empty() {
        return false;
    }
    if let Some(exact) = pattern.strip_suffix('$') {
        glob_match(exact, path)
    } else {
        glob_match(&format!("{pattern}*"), path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disallow_all() {
        let r = Robots::parse("User-agent: Googlebot\nAllow: /\n\nUser-Agent: *\nDisallow: /\n");
        assert!(!r.check("/go/vr-mps", "avgd").allowed);
        assert!(r.check("/go/vr-mps", "googlebot").allowed);
    }

    #[test]
    fn allows_and_delay() {
        let r = Robots::parse("User-agent: *\nCrawl-delay: 10\nDisallow: /admin/\nDisallow: /search/\nAllow: /search/public\n");
        let v = r.check("/page/sklad", "avgd");
        assert!(v.allowed);
        assert_eq!(v.crawl_delay_ms, 10_000);
        assert!(!r.check("/admin/x", "avgd").allowed);
        assert!(!r.check("/search/q", "avgd").allowed);
        assert!(r.check("/search/public/x", "avgd").allowed);
    }

    #[test]
    fn empty_disallow_allows() {
        let r = Robots::parse("User-agent: *\nDisallow:\n");
        assert!(r.check("/anything", "avgd").allowed);
    }
}
