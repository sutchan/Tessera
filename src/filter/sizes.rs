use super::Filter;
use crate::model::{NodeKind, Tree};

pub fn filtered_sizes(tree: &Tree, filter: &Filter) -> Vec<u64> {
    let mut sizes = vec![0u64; tree.nodes.len()];
    let mut stack: Vec<(u32, bool)> = vec![(tree.root, false)];
    while let Some((id, visited)) = stack.pop() {
        if visited {
            let node = tree.node(id);
            if node.is_dir() {
                let total = if filter.kind == Some(NodeKind::Dir) && filter.matches(node) {
                    node.size
                } else {
                    tree.children(id)
                        .iter()
                        .map(|child| sizes[*child as usize])
                        .sum()
                };
                sizes[id as usize] = total;
            }
        } else if tree.node(id).is_dir() {
            stack.push((id, true));
            for child in tree.children(id) {
                stack.push((*child, false));
            }
        } else {
            sizes[id as usize] = if filter.matches(tree.node(id)) {
                tree.node(id).size
            } else {
                0
            };
        }
    }
    sizes
}
