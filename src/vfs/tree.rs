use super::{Node, paths::segments};
use crate::error::{Result, RunboxError};
use std::collections::BTreeMap;

pub(super) fn get<'a>(mut node: &'a Node, path: &str) -> Result<&'a Node> {
    for part in segments(path) {
        let Node::Dir(entries) = node else {
            return Err(RunboxError::Vfs("expected directory".into()));
        };
        node = entries
            .get(part)
            .ok_or_else(|| RunboxError::NotFound(part.into()))?;
    }
    Ok(node)
}

pub(super) fn directory<'a>(
    mut node: &'a mut Node,
    path: &str,
) -> Result<&'a mut BTreeMap<String, Node>> {
    for part in segments(path) {
        let Node::Dir(entries) = node else {
            return Err(RunboxError::Vfs("expected directory".into()));
        };
        node = entries
            .entry(part.into())
            .or_insert_with(|| Node::Dir(BTreeMap::new()));
    }
    match node {
        Node::Dir(entries) => Ok(entries),
        _ => Err(RunboxError::Vfs("expected directory".into())),
    }
}

pub(super) fn insert(root: &mut Node, path: &str, content: Vec<u8>) -> Result<()> {
    let (parent, name) = path
        .rsplit_once('/')
        .ok_or_else(|| RunboxError::Vfs("missing file name".into()))?;
    let entries = directory(root, parent)?;
    if matches!(entries.get(name), Some(Node::Dir(_))) {
        return Err(RunboxError::Vfs("cannot overwrite directory".into()));
    }
    entries.insert(name.into(), Node::File(content));
    Ok(())
}

pub(super) fn remove(mut node: &mut Node, path: &str) -> Result<()> {
    let (parent, name) = path
        .rsplit_once('/')
        .filter(|(_, name)| !name.is_empty())
        .ok_or_else(|| RunboxError::Vfs("cannot remove root".into()))?;
    for part in segments(parent) {
        let Node::Dir(entries) = node else {
            return Err(RunboxError::Vfs("expected directory".into()));
        };
        node = entries
            .get_mut(part)
            .ok_or_else(|| RunboxError::NotFound(part.into()))?;
    }
    let Node::Dir(entries) = node else {
        return Err(RunboxError::Vfs("expected directory".into()));
    };
    entries
        .remove(name)
        .ok_or_else(|| RunboxError::NotFound(name.into()))?;
    Ok(())
}

/// Recolecta todos los paths de archivos recursivamente.
pub(super) fn collect_paths(node: &Node, prefix: String, paths: &mut Vec<String>) {
    match node {
        Node::File(_) => {
            paths.push(format!("/{prefix}"));
        }
        Node::Dir(entries) => {
            for (name, child) in entries {
                let child_path = if prefix.is_empty() {
                    name.clone()
                } else {
                    format!("{prefix}/{name}")
                };
                collect_paths(child, child_path, paths);
            }
        }
    }
}
