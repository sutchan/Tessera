//! Node identifiers, kinds and file categories.

pub type NodeId = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Dir,
    File,
}

impl NodeKind {
    pub fn is_dir(self) -> bool {
        matches!(self, NodeKind::Dir)
    }

    pub fn label(self) -> &'static str {
        match self {
            NodeKind::Dir => "folder",
            NodeKind::File => "file",
        }
    }

    pub fn label_for(self, lang: crate::i18n::Lang) -> &'static str {
        match self {
            NodeKind::Dir => lang.t("folder", "文件夹"),
            NodeKind::File => lang.t("file", "文件"),
        }
    }
}

/// Coarse file families, used for coloring and for `type:` filters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Category {
    Image,
    Video,
    Audio,
    Archive,
    Code,
    Document,
    Data,
    Executable,
    #[default]
    Other,
}

impl Category {
    pub const ALL: [Category; 9] = [
        Category::Image,
        Category::Video,
        Category::Audio,
        Category::Archive,
        Category::Code,
        Category::Document,
        Category::Data,
        Category::Executable,
        Category::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::Image => "Images",
            Category::Video => "Video",
            Category::Audio => "Audio",
            Category::Archive => "Archives",
            Category::Code => "Code",
            Category::Document => "Documents",
            Category::Data => "Data",
            Category::Executable => "Programs",
            Category::Other => "Other",
        }
    }

    pub fn label_for(self, lang: crate::i18n::Lang) -> &'static str {
        match self {
            Category::Image => lang.t("Images", "图片"),
            Category::Video => lang.t("Video", "视频"),
            Category::Audio => lang.t("Audio", "音频"),
            Category::Archive => lang.t("Archives", "压缩包"),
            Category::Code => lang.t("Code", "代码"),
            Category::Document => lang.t("Documents", "文档"),
            Category::Data => lang.t("Data", "数据"),
            Category::Executable => lang.t("Programs", "程序"),
            Category::Other => lang.t("Other", "其他"),
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Category::Image => "image",
            Category::Video => "video",
            Category::Audio => "audio",
            Category::Archive => "archive",
            Category::Code => "code",
            Category::Document => "document",
            Category::Data => "data",
            Category::Executable => "exe",
            Category::Other => "other",
        }
    }

    pub fn from_key(key: &str) -> Option<Category> {
        let key = key.trim().to_ascii_lowercase();
        Category::ALL.into_iter().find(|c| c.key() == key)
    }

    pub fn from_ext(ext: &str) -> Category {
        match ext {
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "tif" | "tiff" | "heic" | "heif"
            | "avif" | "svg" | "ico" | "raw" | "cr2" | "nef" | "arw" | "dng" | "psd" => {
                Category::Image
            }
            "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v" | "mpg" | "mpeg"
            | "ts" | "m2ts" | "3gp" | "vob" | "rmvb" | "mts" => Category::Video,
            "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "wma" | "opus" | "ape" | "mid" => {
                Category::Audio
            }
            "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "zst" | "iso" | "dmg" | "cab"
            | "lz" | "lz4" | "tgz" | "txz" => Category::Archive,
            "rs" | "go" | "py" | "js" | "mjs" | "cjs" | "tsx" | "jsx" | "c" | "h" | "cc"
            | "cpp" | "cxx" | "hpp" | "java" | "kt" | "kts" | "swift" | "rb" | "php" | "cs"
            | "sh" | "bash" | "zsh" | "ps1" | "lua" | "scala" | "html" | "css" | "scss"
            | "less" | "sql" | "vue" | "svelte" | "dart" | "ex" | "exs" | "erl" | "hs" | "ml"
            | "clj" | "vim" | "toml" | "yaml" | "yml" | "ini" | "cfg" | "conf" | "gradle"
            | "cmake" | "makefile" | "dockerfile" => Category::Code,
            "pdf" | "doc" | "docx" | "rtf" | "odt" | "txt" | "md" | "markdown" | "epub"
            | "mobi" | "xls" | "xlsx" | "ods" | "ppt" | "pptx" | "odp" | "pages" | "key"
            | "numbers" | "tex" => Category::Document,
            "csv" | "tsv" | "db" | "sqlite" | "sqlite3" | "parquet" | "avro" | "orc" | "dat"
            | "bin" | "log" | "bak" | "dump" | "mdb" | "accdb" | "json" | "jsonl" | "xml" => {
                Category::Data
            }
            "exe" | "dll" | "so" | "dylib" | "app" | "msi" | "deb" | "rpm" | "apk" | "aab"
            | "jar" | "wasm" | "bat" | "cmd" | "com" | "scr" | "elf" | "ko" | "sys" => {
                Category::Executable
            }
            _ => Category::Other,
        }
    }
}
