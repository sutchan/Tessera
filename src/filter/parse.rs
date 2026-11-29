pub(super) fn split_comparison(token: &str) -> Option<(&'static str, &str)> {
    for op in [">=", "<=", ">", "<"] {
        if let Some(rest) = token.strip_prefix(op) {
            return Some((
                match op {
                    ">=" => ">=",
                    ">" => ">",
                    "<=" => "<=",
                    _ => "<",
                },
                rest.trim(),
            ));
        }
    }
    None
}

pub(super) fn contains_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let hay = haystack.to_ascii_lowercase();
    hay.contains(&needle.to_ascii_lowercase())
}

pub(super) fn tokenize(raw: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for ch in raw.chars() {
        match ch {
            '"' => {
                quoted = !quoted;
            }
            c if c.is_whitespace() && !quoted => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}
