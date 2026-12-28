//! Human-readable full official position titles.
//!
//! The NACP snapshot often stores a bare role ("Голова", "Керівник", "Суддя")
//! in the position field and the institution separately. For display (registry
//! list, person card, export) those are combined into a full title:
//! `Голова` + `Національний банк України` → `Голова Національного банку України`.
//!
//! The Ukrainian genitive of an institution name is built with a light
//! rule-based inflector: only the leading adjectives and the head noun decline
//! (everything after the head noun is already a complement and stays as-is).
//! When a confident form cannot be produced, callers fall back to
//! `Посада — Організація`, so the result is always grammatical and readable.

use crate::registry::db::collapse_ws;

fn fold_apostrophes(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\u{2019}' | '\u{2018}' | '\u{02bc}' | '\u{201b}' | '`' => '\'',
            _ => c,
        })
        .collect()
}

/// First words of position titles that need the institution to be complete.
const ROLE_HEADS: &[&str] = &[
    "голова", "керівник", "керуючий", "директор", "генеральний", "виконавчий", "президент",
    "віце-президент", "перший", "заступник", "суддя", "член", "секретар", "міністр", "державний",
    "начальник", "завідувач", "прокурор", "радник", "помічник", "уповноважений", "представник",
    "постійний", "тимчасово", "в.о.", "в.о", "т.в.о.", "головний", "старший", "інспектор",
    "аудитор", "ревізор", "арбітр", "розпорядник", "регіональний",
];

/// Legal-form abbreviations: institution names starting with these are left
/// indeclinable (`Голова правління АТ Ощадбанк`).
const ABBREVS: &[&str] = &[
    "ат", "пат", "прат", "тов", "дп", "кп", "пп", "фоп", "по", "го", "бо", "оо", "тдв", "дк",
    "нбу", "кму", "вру", "опв", "рнбо", "назк", "сбу", "дбр", "набу", "сап", "врп", "вккс", "ксу",
    "мвс", "мзс", "мо", "зсу", "дснс", "дпс", "дмс", "моз", "мон", "мкіп", "міу", "дка", "дарт",
    "фдму", "амку", "нкрекп", "нп", "пдп", "вч", "дпт", "дпі", "мсу", "ат", "укр", "аб", "абу", "ват", "вату", "кб",
];

/// Institution-type words that do not make a title "already complete".
const GENERIC_ORG_WORDS: &[&str] = &[
    "банк", "банку", "суд", "суду", "рада", "ради", "партія", "партії", "політична", "політичної",
    "політичне", "політичний", "комісія", "комісії", "служба", "служби", "агентство", "агентства",
    "міністерство", "міністерства", "підприємство", "підприємства", "товариство", "товариства",
    "установа", "установи", "організація", "організації", "фонд", "фонду", "офіс", "офісу",
    "комітет", "комітету", "адміністрація", "адміністрації", "управління", "департамент",
    "департаменту", "палата", "палати", "інспекція", "інспекції", "академія", "академії",
    "університет", "університету", "інститут", "інституту", "центр", "центру", "коледж",
    "училище", "ліцей", "компанія", "компанії", "корпорація", "корпорації", "об'єднання", "спілка",
    "союз", "союзу", "рух", "посольство", "представництво", "консульство", "відомство",
    "відомства", "асамблея", "федерація", "конгрес", "заклад", "закладу", "апарат", "апарату",
    "секретаріат", "секретаріату", "дирекція", "дирекції", "головне", "головного", "обласна",
    "обласної", "обласне", "обласного", "міська", "міської", "міське", "районна", "районної",
    "державна", "державної", "державне", "державного", "державний", "апеляційний", "апеляційного", "касаційний",
    "касаційного", "господарський", "господарського", "адміністративний", "адміністративного",
    "цивільний", "цивільного", "кримінальний", "кримінального", "вищий", "вищого", "верховний",
    "верховного", "виконавча", "виконавчої", "виконавчий", "виконавчого", "законодавчий",
    "судовий", "судова", "судової", "судове", "місцевий", "місцева", "місцевої", "селищна",
    "сільська", "районний", "міський", "україна", "україни", "україні",
];

const STOP_WORDS: &[&str] = &["та", "і", "й", "з", "у", "в", "на", "для", "при", "по", "до", "від", "про", "або", "чи", "ім", "імені", "№", "the", "of", "and"];

fn is_cyrillic_word(s: &str) -> bool {
    s.chars().any(|c| c.is_alphabetic() && !c.is_ascii())
        && s.chars().all(|c| (c.is_alphabetic() && !c.is_ascii()) || c == '-' || c == '\'' || c == '’' || c == '\u{2019}')
}

fn first_clean_word(s: &str) -> &str {
    s.split(|c: char| c.is_whitespace() || c == ',').next().unwrap_or("")
}

/// Core of a word token without surrounding punctuation.
fn core_of(token: &str) -> &str {
    token.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’' && c != '\u{2019}')
}

fn has_quote(token: &str) -> bool {
    token.chars().any(|c| matches!(c, '"' | '«' | '»' | '“' | '”' | '„'))
}

fn is_abbrev(word: &str) -> bool {
    let w = fold_apostrophes(word).to_lowercase();
    if ABBREVS.contains(&w.as_str()) {
        return true;
    }
    let letters: Vec<char> = word.chars().filter(|c| c.is_alphabetic()).collect();
    letters.len() >= 2
        && letters.len() <= 4
        && letters.iter().all(|c| c.is_uppercase())
        && !letters.iter().any(|c| "аеєиіїоуюяАЕЄИІЇОУЮЯ".contains(*c))
}

/// Words that already look genitive/indeclinable when they open a phrase.
fn already_genitive_first(lower: &str) -> bool {
    ["ого", "ього", "ої", "ьої", "их", "іх", "ства", "цтва", "ії"]
        .iter()
        .any(|e| lower.ends_with(e))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Adj,
    Noun,
}

fn inflect_lower(lower: &str) -> Option<(String, Kind)> {
    if matches!(lower, "бюро" | "депо" | "метро" | "кіно" | "радіо" | "ательє" | "кафе" | "інтерв'ю") {
        return Some((lower.to_string(), Kind::Noun));
    }
    if !is_cyrillic_word(lower) {
        return None;
    }
    // --- adjectives ---
    if let Some(stem) = lower.strip_suffix("ий") {
        return Some((format!("{stem}ого"), Kind::Adj));
    }
    if let Some(stem) = lower.strip_suffix("ій") {
        return Some((format!("{stem}ього"), Kind::Adj));
    }
    if let Some(stem) = lower.strip_suffix("а") {
        const FEM_ADJ_SUFFIXES: &[&str] = &[
            "льна", "овна", "евна", "євна", "асна", "існа", "озна", "чна", "йна", "нна", "жна",
            "шна", "щна", "тна", "вна", "дна", "рна", "ська", "цька", "зька", "ова", "ева", "єва",
            "ча", "ша", "ща",
        ];
        if FEM_ADJ_SUFFIXES.iter().any(|suf| lower.ends_with(suf)) {
            return Some((format!("{stem}ої"), Kind::Adj));
        }
    }
    if lower.ends_with("я") && lower.ends_with("ня") && !lower.ends_with("ння") {
        if let Some(stem) = lower.strip_suffix("я") {
            return Some((format!("{stem}ьої"), Kind::Adj));
        }
    }
    if lower.ends_with("е") {
        let stem = lower.strip_suffix('е').unwrap_or(lower);
        if lower.ends_with("ище") || lower.ends_with("лище") || lower.ends_with("це") {
            return Some((format!("{stem}а"), Kind::Noun));
        }
        return Some((format!("{stem}ого"), Kind::Adj));
    }
    if let Some(stem) = lower.strip_suffix("є") {
        return Some((format!("{stem}ього"), Kind::Adj));
    }
    if let Some(stem) = lower.strip_suffix("і") {
        return Some((format!("{stem}их"), Kind::Adj));
    }
    // --- nouns ---
    if let Some(stem) = lower.strip_suffix("ія") {
        return Some((format!("{stem}ії"), Kind::Noun));
    }
    if let Some(stem) = lower.strip_suffix("ість") {
        return Some((format!("{stem}ості"), Kind::Noun));
    }
    if let Some(stem) = lower.strip_suffix('ь') {
        return Some((format!("{stem}і"), Kind::Noun));
    }
    if let Some(stem) = lower.strip_suffix('а') {
        return Some((format!("{stem}и"), Kind::Noun));
    }
    if let Some(stem) = lower.strip_suffix('я') {
        if lower.ends_with("ння") || lower.ends_with("ддя") || lower.ends_with("лля") || lower.ends_with("сся") {
            return Some((lower.to_string(), Kind::Noun));
        }
        let prev = stem.chars().last().unwrap_or(' ');
        if prev == '\'' || "аеєиіїоуюя".contains(prev) {
            return Some((format!("{stem}ї"), Kind::Noun));
        }
        return Some((format!("{stem}і"), Kind::Noun));
    }
    if let Some(stem) = lower.strip_suffix('о') {
        return Some((format!("{stem}а"), Kind::Noun));
    }
    if let Some(stem) = lower.strip_suffix('й') {
        return Some((format!("{stem}ю"), Kind::Noun));
    }
    if let Some(last) = lower.chars().last() {
        if is_cyrillic_word(lower) && last.is_alphabetic() && !matches!(last, 'ь' | 'й' | 'а' | 'я' | 'о' | 'е' | 'є' | 'і' | 'и' | 'у' | 'ю' | 'ї') {
            return Some((format!("{lower}у"), Kind::Noun));
        }
    }
    None
}

/// Case style of an original word: ALL CAPS keeps capitals, Capitalized gets
/// sentence case with only the first letter upper.
fn apply_case(original: &str, lower_result: &str) -> String {
    let has_lower = original.chars().any(|c| c.is_lowercase());
    let has_upper = original.chars().any(|c| c.is_uppercase());
    if has_upper && !has_lower {
        return lower_result.to_uppercase();
    }
    if original.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) {
        let mut chars = lower_result.chars();
        return match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            None => String::new(),
        };
    }
    lower_result.to_string()
}

/// Ukrainian genitive of an institution name (only leading adjectives and the
/// head noun decline). Returns `None` when the name is not confidently
/// declinable; callers then display the nominative name after an em dash.
pub fn genitive_org(org: &str) -> Option<String> {
    let org = collapse_ws(org);
    if org.is_empty() {
        return None;
    }
    let tokens: Vec<&str> = org.split(' ').collect();
    let mut out: Vec<String> = Vec::with_capacity(tokens.len());
    let mut transformed = false;
    let mut hit_head = false;
    for (i, &tok) in tokens.iter().enumerate() {
        if has_quote(tok) {
            if i == 0 {
                return Some(org.clone());
            }
            out.extend(tokens[i..].iter().map(|s| s.to_string()));
            break;
        }
        if hit_head {
            out.push(tok.to_string());
            continue;
        }
        let core = core_of(tok);
        if core.is_empty() {
            out.push(tok.to_string());
            continue;
        }
        let lead = &tok[..tok.find(core).unwrap_or(0)];
        let tail = &tok[tok.find(core).map(|p| p + core.len()).unwrap_or(tok.len())..];
        let lower = fold_apostrophes(core).to_lowercase();
        if i == 0 {
            if is_abbrev(core) || already_genitive_first(&lower) {
                return Some(org.clone());
            }
        }
        let Some((infl, kind)) = inflect_lower(&lower) else {
            // Unknown ending: if nothing has been declined yet, the phrase is
            // already genitive/indeclinable — keep it unchanged.
            if !transformed {
                return Some(org.clone());
            }
            out.extend(tokens[i..].iter().map(|s| s.to_string()));
            break;
        };
        let cased = apply_case(core, &infl);
        out.push(format!("{lead}{cased}{tail}"));
        transformed = true;
        if kind == Kind::Noun {
            hit_head = true;
        }
        if i + 1 == tokens.len() {
            break;
        }
    }
    if !transformed {
        return Some(org);
    }
    Some(out.join(" "))
}

fn strip_quotes(s: &str) -> String {
    s.chars().filter(|c| !matches!(c, '"' | '«' | '»' | '“' | '”' | '„' | '(' | ')' | ',' | '.' | ';' | ':')).collect()
}

fn stem_of(word: &str) -> String {
    let w: String = fold_apostrophes(word).to_lowercase().chars().filter(|c| c.is_alphabetic()).collect();
    w.chars().take(5).collect()
}

/// Distinctive (non-generic, non-stop) words of an institution name.
fn distinctive_org_tokens(org: &str) -> Vec<String> {
    let mut out = Vec::new();
    for tok in org.split_whitespace() {
        let clean = strip_quotes(tok);
        let lower = fold_apostrophes(&clean).to_lowercase();
        if clean.chars().count() < 4 || STOP_WORDS.contains(&lower.as_str()) || GENERIC_ORG_WORDS.contains(&lower.as_str()) {
            continue;
        }
        if is_abbrev(&clean) {
            continue;
        }
        out.push(stem_of(&clean));
    }
    out
}

/// Head noun stem of the institution name (for avoiding double declension).
fn org_head_stem(org: &str) -> Option<String> {
    for (i, tok) in org.split_whitespace().enumerate() {
        if has_quote(tok) {
            break;
        }
        let core = core_of(tok);
        if core.is_empty() {
            continue;
        }
        let lower = fold_apostrophes(core).to_lowercase();
        if i == 0 && (is_abbrev(core) || already_genitive_first(&lower)) {
            continue;
        }
        if let Some((_, Kind::Noun)) = inflect_lower(&lower) {
            let stem = stem_of(&lower);
            if stem.len() >= 3 {
                return Some(stem);
            }
        }
    }
    None
}

fn norm_title(s: &str) -> String {
    fold_apostrophes(s).to_lowercase()
}

fn is_minister_title(tl: &str) -> bool {
    tl == "міністр"
        || tl.starts_with("міністр ")
        || tl == "заступник міністра"
        || tl.starts_with("заступник міністра ")
        || tl == "перший заступник міністра"
        || tl.starts_with("перший заступник міністра ")
}

/// Combines the position title and institution into a full official title.
pub fn full_position_title(title: &str, organization: &str) -> String {
    let title = collapse_ws(title);
    let org = collapse_ws(organization);
    if title.is_empty() {
        return org;
    }
    if org.is_empty() {
        return title;
    }
    let tl = norm_title(&title);
    let first = first_clean_word(&tl).to_string();
    let first = first.trim_start_matches('(').to_string();
    if !ROLE_HEADS.contains(&first.as_str()) {
        return title;
    }
    let org_l = norm_title(&org);

    // "Міністр" + "Міністерство економіки України" → "Міністр економіки України".
    if is_minister_title(&tl) && org_l.starts_with("міністерство ") {
        let rest_clean = strip_ws_prefix(&org, "міністерство");
        if !rest_clean.is_empty() {
            let mut parts: Vec<String> = title.split_whitespace().map(str::to_string).collect();
            let seen: Vec<String> = parts.iter().map(|w| stem_of(w)).collect();
            for w in rest_clean.split_whitespace() {
                let st = stem_of(w);
                if st.is_empty() || seen.contains(&st) {
                    continue;
                }
                parts.push(w.to_string());
            }
            return parts.join(" ");
        }
    }

    if tl.contains("україн") {
        return title;
    }

    // Title already names the institution ("Голова Національного банку"):
    // reuse the genitive form to append only the missing trailing words
    // ("України", "з питань …") instead of repeating the institution.
    let distinctive = distinctive_org_tokens(&org);
    if !distinctive.is_empty() && distinctive.iter().any(|st| tl.contains(st.as_str())) {
        if let Some(g) = genitive_org(&org) {
            let norm_word = |w: &str| -> String {
                fold_apostrophes(w)
                    .to_lowercase()
                    .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
                    .to_string()
            };
            let gen_words: Vec<&str> = g.split_whitespace().collect();
            let gen_norm: Vec<String> = gen_words.iter().map(|w| norm_word(w)).filter(|w| !w.is_empty()).collect();
            // Compare against the title word by word (punctuation-insensitive).
            let title_norm: Vec<String> = tl
                .split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')' | '"' | '«' | '»'))
                .map(norm_word)
                .filter(|w| !w.is_empty())
                .collect();
            let mut best_end = 0usize;
            for start in 0..gen_norm.len() {
                for tstart in 0..title_norm.len() {
                    let mut k = 0usize;
                    while start + k < gen_norm.len() && tstart + k < title_norm.len() && gen_norm[start + k] == title_norm[tstart + k] {
                        k += 1;
                    }
                    if k > 0 && start + k > best_end {
                        best_end = start + k;
                    }
                }
            }
            // Map back to the original-cased genitive tokens (gen_norm dropped
            // nothing because empty punctuation tokens were removed).
            let gen_kept: Vec<&str> = gen_words
                .iter()
                .copied()
                .filter(|w| !norm_word(w).is_empty())
                .collect();
            if best_end > 0 && best_end < gen_kept.len() {
                return format!("{title} {}", gen_kept[best_end..].join(" "));
            }
            return title;
        }
        return title;
    }

    // The title already names the institution type → avoid double declension.
    if let Some(head_stem) = org_head_stem(&org) {
        if title_has_head_noun(&tl, &head_stem) {
            return format!("{title} — {org}");
        }
    }

    match genitive_org(&org) {
        Some(g) => format!("{title} {g}"),
        None => format!("{title} — {org}"),
    }
}

/// Whether the title contains a word form of the institution's head noun
/// ("суду" matches stem "суд", but "суддя" does not).
fn title_has_head_noun(tl: &str, stem: &str) -> bool {
    for word in tl.split(|c: char| !(c.is_alphabetic() || c == '\'' || c == '’')) {
        if word.is_empty() {
            continue;
        }
        if let Some(rest) = word.strip_prefix(stem) {
            if rest.is_empty() || rest.chars().next().map(|c| "аеєиіїоуюяь".contains(c)).unwrap_or(false) {
                return true;
            }
        }
    }
    false
}

/// Text after the first word of `s` (if it matches `word`, case-insensitive),
/// preserving the original casing of the remainder.
fn strip_ws_prefix<'a>(s: &'a str, word: &str) -> &'a str {
    let trimmed = s.trim_start();
    let mut it = trimmed.splitn(2, char::is_whitespace);
    let first = it.next().unwrap_or("");
    if first.to_lowercase() == word.to_lowercase() {
        it.next().map(str::trim_start).unwrap_or("")
    } else {
        trimmed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gen(s: &str) -> String {
        genitive_org(s).unwrap_or_else(|| format!("<none:{s}>"))
    }

    #[test]
    fn genitive_examples() {
        assert_eq!(gen("Національний банк України"), "Національного банку України");
        assert_eq!(gen("Верховна Рада України"), "Верховної Ради України");
        assert_eq!(gen("Кабінет Міністрів України"), "Кабінету Міністрів України");
        assert_eq!(gen("Офіс Президента України"), "Офісу Президента України");
        assert_eq!(gen("Рада національної безпеки і оборони України"), "Ради національної безпеки і оборони України");
        assert_eq!(gen("Міністерство економіки України"), "Міністерства економіки України");
        assert_eq!(gen("Міністерство внутрішніх справ України"), "Міністерства внутрішніх справ України");
        assert_eq!(gen("Національне агентство з питань запобігання корупції (НАЗК)"), "Національного агентства з питань запобігання корупції (НАЗК)");
        assert_eq!(gen("Державне агентство лісових ресурсів України"), "Державного агентства лісових ресурсів України");
        assert_eq!(gen("Київський апеляційний господарський суд"), "Київського апеляційного господарського суду");
        assert_eq!(gen("Апеляційний суд Донецької області"), "Апеляційного суду Донецької області");
        assert_eq!(gen("Апеляційний суд Автономної Республіки Крим"), "Апеляційного суду Автономної Республіки Крим");
        assert_eq!(gen("Верховний Суд України"), "Верховного Суду України");
        assert_eq!(gen("Вищий спеціалізований суд України з розгляду цивільних і кримінальних справ"), "Вищого спеціалізованого суду України з розгляду цивільних і кримінальних справ");
        assert_eq!(gen("Політична партія \"Європейська Солідарність\""), "Політичної партії \"Європейська Солідарність\"");
        assert_eq!(gen("ПОЛІТИЧНА ПАРТІЯ \"СЛУГА НАРОДУ\""), "ПОЛІТИЧНОЇ ПАРТІЇ \"СЛУГА НАРОДУ\"");
        assert_eq!(gen("ДЕРЖАВНЕ ПІДПРИЄМСТВО \"СЕЛИДІВВУГІЛЛЯ\""), "ДЕРЖАВНОГО ПІДПРИЄМСТВА \"СЕЛИДІВВУГІЛЛЯ\"");
        assert_eq!(gen("ТОВАРИСТВО З ОБМЕЖЕНОЮ ВІДПОВІДАЛЬНІСТЮ \"ПРИКЛАД\""), "ТОВАРИСТВА З ОБМЕЖЕНОЮ ВІДПОВІДАЛЬНІСТЮ \"ПРИКЛАД\"");
        assert_eq!(gen("Фонд державного майна України"), "Фонду державного майна України");
        assert_eq!(gen("Національне антикорупційне бюро України"), "Національного антикорупційного бюро України");
        assert_eq!(gen("Державне бюро розслідувань"), "Державного бюро розслідувань");
        assert_eq!(gen("Національна служба посередництва і примирення"), "Національної служби посередництва і примирення");
        assert_eq!(gen("Головне управління Державної казначейської служби України в Харківській області"), "Головного управління Державної казначейської служби України в Харківській області");
        assert_eq!(gen("Обласна державна адміністрація"), "Обласної державної адміністрації");
        assert_eq!(gen("Народно-Демократична партія"), "Народно-демократичної партії");
    }

    #[test]
    fn genitive_already_genitive_and_abbrev() {
        assert_eq!(gen("Національного банку України"), "Національного банку України");
        assert_eq!(gen("Київського апеляційного суду"), "Київського апеляційного суду");
        assert_eq!(gen("Ради національної безпеки і оборони України"), "Ради національної безпеки і оборони України");
        assert_eq!(gen("АТ Ощадбанк"), "АТ Ощадбанк");
        assert_eq!(gen("ПАТ \"Укрнафта\""), "ПАТ \"Укрнафта\"");
        assert_eq!(gen("ТОВ \"Приклад\""), "ТОВ \"Приклад\"");
        assert_eq!(gen("Україна"), "України");
        assert_eq!(genitive_org(""), None);
    }

    #[test]
    fn full_titles() {
        assert_eq!(full_position_title("Голова", "Національний банк України"), "Голова Національного банку України");
        assert_eq!(full_position_title("Керівник", "ПОЛІТИЧНА ПАРТІЯ \"СЛУГА НАРОДУ\""), "Керівник ПОЛІТИЧНОЇ ПАРТІЇ \"СЛУГА НАРОДУ\"");
        assert_eq!(full_position_title("Директор", "ДЕРЖАВНЕ ПІДПРИЄМСТВО \"СЕЛИДІВВУГІЛЛЯ\""), "Директор ДЕРЖАВНОГО ПІДПРИЄМСТВА \"СЕЛИДІВВУГІЛЛЯ\"");
        assert_eq!(full_position_title("Суддя", "Київський апеляційний господарський суд"), "Суддя Київського апеляційного господарського суду");
        assert_eq!(full_position_title("Суддя", "Київського апеляційного суду"), "Суддя Київського апеляційного суду");
        assert_eq!(full_position_title("Суддя Касаційного адміністративного суду", "Верховний Суд"), "Суддя Касаційного адміністративного суду — Верховний Суд");
        assert_eq!(full_position_title("Суддя апеляційного суду", "Київський апеляційний суд"), "Суддя апеляційного суду — Київський апеляційний суд");
        assert_eq!(full_position_title("Голова Національного банку", "Національний банк України"), "Голова Національного банку України");
        assert_eq!(full_position_title("Голова Національного банку", "Національний Банк України"), "Голова Національного банку України");
        assert_eq!(full_position_title("Голова Національної ради", "Національна рада з питань антикорупційної політики"), "Голова Національної ради з питань антикорупційної політики");
        assert_eq!(full_position_title("Голова Національного банку України", "Національний банк України"), "Голова Національного банку України");
        assert_eq!(full_position_title("Міністр", "Міністерство економіки України"), "Міністр економіки України");
        assert_eq!(full_position_title("Міністр економіки", "Міністерство економіки України"), "Міністр економіки України");
        assert_eq!(full_position_title("Заступник міністра", "Міністерство внутрішніх справ України"), "Заступник міністра внутрішніх справ України");
        assert_eq!(full_position_title("Міністр економіки України", "Міністерство економіки України"), "Міністр економіки України");
        assert_eq!(full_position_title("Народний депутат України VIII скликання", "Верховна Рада України"), "Народний депутат України VIII скликання");
        assert_eq!(full_position_title("Член керівного органу партії", "ПОЛІТИЧНА ПАРТІЯ \"СЛУГА НАРОДУ\""), "Член керівного органу партії — ПОЛІТИЧНА ПАРТІЯ \"СЛУГА НАРОДУ\"");
        assert_eq!(full_position_title("Член Ради", "Національний банк України"), "Член Ради Національного банку України");
        assert_eq!(full_position_title("Голова правління", "АТ Ощадбанк"), "Голова правління АТ Ощадбанк");
        assert_eq!(full_position_title("Голова", ""), "Голова");
        assert_eq!(full_position_title("", "Національний банк України"), "Національний банк України");
        assert_eq!(full_position_title("Member", "Parliament of Poland"), "Member");
        assert_eq!(full_position_title("Голова правління", "АТ \"Ощадбанк\""), "Голова правління АТ \"Ощадбанк\"");
    }
}
