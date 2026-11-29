use std::path::Path;

use super::kinds::Category;

pub fn category_index(category: Category) -> usize {
    match category {
        Category::Image => 0,
        Category::Video => 1,
        Category::Audio => 2,
        Category::Archive => 3,
        Category::Code => 4,
        Category::Document => 5,
        Category::Data => 6,
        Category::Executable => 7,
        Category::Other => 8,
    }
}

pub fn category_from_index(index: usize) -> Category {
    Category::ALL[index.min(Category::ALL.len() - 1)]
}

/// True when the file extension should be treated as "code-ish" for coloring.
pub fn extension_of(name: &str) -> String {
    Path::new(name)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}
