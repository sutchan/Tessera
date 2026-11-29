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
            return Err(format!(
                "At most {} tags — remove one first.",
                tags::MAX_TAGS
            ));
        }
        let tag = Tag::new(dialog.label.trim(), dialog.color, &dialog.rule);
        if dialog.label.trim().is_empty() {
            return Err("Give the tag a short name.".to_string());
        }
        if tag.rule().is_empty() {
            return Err("A tag needs a filter rule, e.g. name:cache or type:video.".to_string());
        }
        if !self.tags.add(tag) {
            return Err("That tag could not be added.".to_string());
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
            self.set_status(format!("Could not save tags: {err}"));
        }
    }
}
