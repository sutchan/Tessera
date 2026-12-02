use super::*;

use tessera::tags::{self, Tag};

use crate::ui::dialogs::TagDialog;

impl App {
    // ----- tags ---------------------------------------------------------

    pub fn recompute_tags(&mut self) {
        self.tag_hits = match &self.tree {
            Some(tree) => self.tags.hits(tree),
            None => Vec::new(),
        };
    }

    pub fn add_tag(&mut self, dialog: &TagDialog) -> Result<(), String> {
        if self.tags.full() {
            return Err(match self.lang {
                tessera::i18n::Lang::En => {
                    format!("At most {} tags — remove one first.", tags::MAX_TAGS)
                }
                tessera::i18n::Lang::ZhCn => {
                    format!("最多 {} 个标签 — 请先删除一个。", tags::MAX_TAGS)
                }
            });
        }
        let tag = Tag::new(dialog.label.trim(), dialog.color, &dialog.rule);
        if dialog.label.trim().is_empty() {
            return Err(self
                .lang
                .t("Give the tag a short name.", "请给标签起一个简短名称。")
                .to_string());
        }
        if tag.rule().is_empty() {
            return Err(self
                .lang
                .t(
                    "A tag needs a filter rule, e.g. name:cache or type:video.",
                    "标签需要过滤规则，例如 name:cache 或 type:video。",
                )
                .to_string());
        }
        // Persist first, then publish. A failed write leaves the old set intact
        // and the dialog reports the real error instead of "tag added".
        let mut next = self.tags.clone();
        if !next.add(tag) {
            return Err(self
                .lang
                .t("That tag could not be added.", "无法添加该标签。")
                .to_string());
        }
        next.save(&tags::config_path())
            .map_err(|err| self.tag_save_error(err))?;
        self.tags = next;
        self.recompute_tags();
        Ok(())
    }

    pub fn remove_tag(&mut self, index: usize) {
        let mut next = self.tags.clone();
        next.remove(index);
        match next.save(&tags::config_path()) {
            Ok(()) => {
                self.tags = next;
                self.recompute_tags();
            }
            Err(err) => {
                let message = self.tag_save_error(err);
                self.set_status(message);
            }
        }
    }

    fn tag_save_error(&self, err: std::io::Error) -> String {
        match self.lang {
            tessera::i18n::Lang::En => format!("Could not save tags: {err}"),
            tessera::i18n::Lang::ZhCn => format!("无法保存标签：{err}"),
        }
    }
}
