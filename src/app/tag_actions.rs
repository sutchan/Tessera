use super::*;

use spacehound::tags::{self, Tag};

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
                spacehound::i18n::Lang::En => {
                    format!("At most {} tags — remove one first.", tags::MAX_TAGS)
                }
                spacehound::i18n::Lang::ZhCn => {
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
        if !self.tags.add(tag) {
            return Err(self
                .lang
                .t("That tag could not be added.", "无法添加该标签。")
                .to_string());
        }
        self.persist_tags();
        self.recompute_tags();
        Ok(())
    }

    pub fn remove_tag(&mut self, index: usize) {
        self.tags.remove(index);
        self.persist_tags();
        self.recompute_tags();
    }

    pub(crate) fn persist_tags(&mut self) {
        if let Err(err) = self.tags.save(&tags::config_path()) {
            let message = match self.lang {
                spacehound::i18n::Lang::En => format!("Could not save tags: {err}"),
                spacehound::i18n::Lang::ZhCn => format!("无法保存标签：{err}"),
            };
            self.set_status(message);
        }
    }
}
