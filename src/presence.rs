//! Keyed exit retention. Hosts own actual subtrees and call `complete` after all exit tracks.
use crate::Error;
use std::collections::{BTreeMap, BTreeSet};
mod group;
pub use group::{ExitGroup, ExitLease, ExitToken};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PresenceMode {
    #[default]
    Sync,
    Wait,
    PopLayout,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Child<K> {
    pub key: K,
    pub present: bool,
    pub pop_layout: bool,
    pub generation: u64,
}
#[derive(Clone, Debug)]
pub struct Presence<K: Ord + Clone> {
    mode: PresenceMode,
    children: Vec<Child<K>>,
    requested: Vec<K>,
    next: u64,
}
impl<K: Ord + Clone> Presence<K> {
    pub fn new(mode: PresenceMode) -> Self {
        Self {
            mode,
            children: Vec::new(),
            requested: Vec::new(),
            next: 0,
        }
    }
    pub fn reconcile(&mut self, keys: impl IntoIterator<Item = K>) -> Result<&[Child<K>], Error> {
        let keys: Vec<_> = keys.into_iter().collect();
        if self.mode == PresenceMode::Wait && keys.len() > 1 {
            return Err(Error::WaitRequiresSingleChild);
        }
        let unique: BTreeSet<_> = keys.iter().cloned().collect();
        if unique.len() != keys.len() {
            return Err(Error::DuplicateKey);
        }
        self.requested = keys;
        for child in &mut self.children {
            // Reopening keeps the subtree/key, but retires the old exit completion.
            // A later second exit must not accept a callback from the first exit.
            if !child.present && unique.contains(&child.key) {
                child.generation = self.next;
                self.next = self
                    .next
                    .checked_add(1)
                    .expect("presence generation exhausted");
            }
            child.present = unique.contains(&child.key);
            child.pop_layout = !child.present && self.mode == PresenceMode::PopLayout;
        }
        self.insert_pending();
        Ok(&self.children)
    }
    fn insert_pending(&mut self) {
        if self.mode == PresenceMode::Wait && self.children.iter().any(|child| !child.present) {
            return;
        }
        let order: Vec<_> = self
            .children
            .iter()
            .map(|child| child.key.clone())
            .collect();
        let mut existing: BTreeMap<_, _> = self
            .children
            .drain(..)
            .map(|child| (child.key.clone(), child))
            .collect();
        for key in &self.requested {
            if let Some(child) = existing.remove(key) {
                self.children.push(child);
            } else {
                let generation = self.next;
                self.next = self
                    .next
                    .checked_add(1)
                    .expect("presence generation exhausted");
                self.children.push(Child {
                    key: key.clone(),
                    present: true,
                    pop_layout: false,
                    generation,
                });
            }
        }
        // Exiting children retain their old painter positions while present children
        // follow the requested order. Appending all exits changes overlap and pop layout.
        for (index, key) in order.into_iter().enumerate() {
            if let Some(child) = existing.remove(&key) {
                self.children.insert(index.min(self.children.len()), child);
            }
        }
    }
    /// A completion for an obsolete generation or a reopened key cannot remove its new subtree.
    pub fn complete(&mut self, key: &K, generation: u64) -> bool {
        let len = self.children.len();
        self.children
            .retain(|child| &child.key != key || child.generation != generation || child.present);
        let removed = len != self.children.len();
        if removed {
            self.insert_pending();
        }
        removed
    }
    pub fn children(&self) -> &[Child<K>] {
        &self.children
    }
}
