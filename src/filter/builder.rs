use crate::model::{Category, NodeKind};

use super::parse::{split_comparison, tokenize};
use super::Filter;

impl Filter {
    pub fn parse(raw: &str) -> Self {
        let mut filter = Filter {
            raw: raw.trim().to_string(),
            ..Filter::default()
        };
        for token in tokenize(raw) {
            let lower = token.to_ascii_lowercase();
            if let Some(rest) = lower.strip_prefix("type:") {
                let mut matched = false;
                // 同一 token 只在 unknown 中登记一次，避免状态栏重复展示。
                let mut reported = false;
                for part in rest.split(',') {
                    match Category::from_key(part) {
                        Some(category) => {
                            filter.categories.push(category);
                            matched = true;
                        }
                        None if !reported => {
                            filter.unknown.push(token.clone());
                            reported = true;
                        }
                        None => {}
                    }
                }
                if !matched && !reported {
                    filter.unknown.push(token.clone());
                }
            } else if let Some(rest) = lower.strip_prefix("ext:") {
                let mut matched = false;
                for part in rest.split(',') {
                    let ext = part.trim().trim_start_matches('.').trim_start_matches("*.");
                    if !ext.is_empty() {
                        filter.exts.push(ext.to_string());
                        matched = true;
                    }
                }
                if !matched {
                    filter.unknown.push(token.clone());
                }
            } else if lower.starts_with("name:") {
                // 关键字大小写不敏感，但保留用户输入的值原样用于展示与匹配。
                let rest = token.get("name:".len()..).unwrap_or_default();
                if !rest.is_empty() {
                    filter.name = Some(rest.to_string());
                }
            } else if lower == "dir" || lower == "folder" {
                filter.kind = Some(NodeKind::Dir);
            } else if lower == "file" {
                filter.kind = Some(NodeKind::File);
            } else if let Some((op, size_text)) = split_comparison(&token) {
                match crate::format::parse_size(size_text) {
                    Some(size) => match op {
                        ">" | ">=" => {
                            filter.min_size = Some(size);
                            filter.min_inclusive = op == ">=";
                        }
                        "<" | "<=" => {
                            filter.max_size = Some(size);
                            filter.max_inclusive = op == "<=";
                        }
                        _ => filter.unknown.push(token.clone()),
                    },
                    None => filter.unknown.push(token.clone()),
                }
            } else if token.starts_with("*.") || token.starts_with('.') {
                let ext = token
                    .trim_start_matches('*')
                    .trim_start_matches('.')
                    .trim_start_matches("*.");
                if !ext.is_empty() {
                    filter.exts.push(ext.to_ascii_lowercase());
                }
            } else if token.split_once(':').is_some_and(|(prefix, rest)| {
                !prefix.is_empty()
                    && !rest.contains('\\')
                    && !rest.contains('/')
                    && prefix
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_')
            }) {
                // Looks like a query operator with an unknown prefix, e.g.
                // `typo:video`; surface it instead of silently matching all.
                filter.unknown.push(token.clone());
            } else if !token.is_empty() {
                filter.name = Some(token);
            }
        }
        filter
    }
}
