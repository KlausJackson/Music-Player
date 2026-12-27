//! Play queue: order, shuffle and repeat. Pure logic, no audio.

use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Repeat {
    #[default]
    Off,
    All,
    One,
}

#[derive(Clone, Debug)]
pub struct Entry<T> {
    /// Unique per queue slot, so the same song can be queued twice.
    pub uid: u64,
    pub item: T,
}

pub struct Queue<T> {
    entries: Vec<Entry<T>>,
    /// uids in unshuffled order.
    natural: Vec<u64>,
    index: usize,
    next_uid: u64,
    pub shuffle: bool,
    pub repeat: Repeat,
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self {
            entries: vec![],
            natural: vec![],
            index: 0,
            next_uid: 1,
            shuffle: false,
            repeat: Repeat::Off,
        }
    }
}

impl<T> Queue<T> {
    pub fn entries(&self) -> &[Entry<T>] {
        &self.entries
    }
    pub fn index(&self) -> usize {
        self.index
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn current(&self) -> Option<&T> {
        self.entries.get(self.index).map(|e| &e.item)
    }

    fn wrap(&mut self, items: Vec<T>) -> Vec<Entry<T>> {
        items
            .into_iter()
            .map(|item| {
                self.next_uid += 1;
                Entry { uid: self.next_uid, item }
            })
            .collect()
    }

    pub fn set(&mut self, items: Vec<T>, start: usize) {
        self.entries = self.wrap(items);
        self.natural = self.entries.iter().map(|e| e.uid).collect();
        self.index = start.min(self.entries.len().saturating_sub(1));
        if self.shuffle {
            self.shuffle_rest();
        }
    }

    /// Current song first, everything else in random order.
    fn shuffle_rest(&mut self) {
        if self.entries.is_empty() {
            return;
        }
        self.entries.swap(0, self.index);
        self.index = 0;
        self.entries[1..].shuffle(&mut rand::rng());
    }

    pub fn set_shuffle(&mut self, on: bool) {
        if on == self.shuffle {
            return;
        }
        self.shuffle = on;
        if on {
            self.shuffle_rest();
        } else if let Some(uid) = self.entries.get(self.index).map(|e| e.uid) {
            let natural = &self.natural;
            self.entries
                .sort_by_key(|e| natural.iter().position(|u| *u == e.uid).unwrap_or(usize::MAX));
            self.index = self.entries.iter().position(|e| e.uid == uid).unwrap_or(0);
        }
    }

    pub fn append(&mut self, items: Vec<T>) {
        let new = self.wrap(items);
        self.natural.extend(new.iter().map(|e| e.uid));
        self.entries.extend(new);
    }

    pub fn play_next(&mut self, items: Vec<T>) {
        if self.entries.is_empty() {
            return self.append(items);
        }
        let new = self.wrap(items);
        let uid = self.entries[self.index].uid;
        let at = self.natural.iter().position(|u| *u == uid).map_or(self.natural.len(), |p| p + 1);
        self.natural.splice(at..at, new.iter().map(|e| e.uid));
        let at = self.index + 1;
        self.entries.splice(at..at, new);
    }

    /// Returns true if the current song was the one removed.
    pub fn remove(&mut self, uid: u64) -> bool {
        let Some(i) = self.entries.iter().position(|e| e.uid == uid) else {
            return false;
        };
        self.entries.remove(i);
        self.natural.retain(|u| *u != uid);
        let was_current = i == self.index;
        if i < self.index || self.index >= self.entries.len() {
            self.index = self.index.saturating_sub(1);
        }
        was_current
    }

    pub fn move_to(&mut self, uid: u64, to: usize) {
        let Some(from) = self.entries.iter().position(|e| e.uid == uid) else {
            return;
        };
        let current = self.entries[self.index].uid;
        let e = self.entries.remove(from);
        self.entries.insert(to.min(self.entries.len()), e);
        self.index = self.entries.iter().position(|e| e.uid == current).unwrap_or(0);
        if !self.shuffle {
            self.natural = self.entries.iter().map(|e| e.uid).collect();
        }
    }

    pub fn jump(&mut self, uid: u64) -> bool {
        match self.entries.iter().position(|e| e.uid == uid) {
            Some(i) => {
                self.index = i;
                true
            }
            None => false,
        }
    }

    /// Moves forward. `auto` means the song ended by itself, which is the only case where
    /// repeat-one replays it. Returns false at the end of the queue.
    pub fn advance(&mut self, auto: bool) -> bool {
        if self.entries.is_empty() {
            return false;
        }
        if auto && self.repeat == Repeat::One {
            return true;
        }
        if self.index + 1 < self.entries.len() {
            self.index += 1;
            return true;
        }
        if self.repeat != Repeat::Off {
            self.index = 0;
            return true;
        }
        false
    }

    pub fn back(&mut self) {
        if self.index > 0 {
            self.index -= 1;
        } else if self.repeat == Repeat::All {
            self.index = self.entries.len().saturating_sub(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(n: usize, start: usize) -> Queue<usize> {
        let mut q = Queue::default();
        q.set((0..n).collect(), start);
        q
    }
    fn items(q: &Queue<usize>) -> Vec<usize> {
        q.entries().iter().map(|e| e.item).collect()
    }

    #[test]
    fn shuffle_keeps_current_and_restores_order() {
        let mut q = q(50, 20);
        q.set_shuffle(true);
        assert_eq!((q.current(), q.index()), (Some(&20), 0));
        assert_ne!(items(&q), (0..50).collect::<Vec<_>>());
        q.advance(false);
        let now = *q.current().unwrap();
        q.set_shuffle(false);
        assert_eq!(items(&q), (0..50).collect::<Vec<_>>());
        assert_eq!(*q.current().unwrap(), now);
    }

    #[test]
    fn repeat_modes() {
        let mut q = q(2, 1);
        assert!(!q.advance(true));
        q.repeat = Repeat::One;
        assert!(q.advance(true));
        assert_eq!(q.current(), Some(&1));
        assert!(q.advance(false), "skip leaves a repeated song");
        assert_eq!(q.current(), Some(&0));
        q.repeat = Repeat::All;
        q.back();
        assert_eq!(q.current(), Some(&1));
        assert!(q.advance(true));
        assert_eq!(q.current(), Some(&0));
    }

    #[test]
    fn editing_never_changes_the_current_song() {
        let mut q = q(5, 2);
        q.play_next(vec![9]);
        assert_eq!(items(&q), [0, 1, 2, 9, 3, 4]);
        let first = q.entries()[0].uid;
        assert!(!q.remove(first));
        assert_eq!(q.current(), Some(&2));
        let last = q.entries()[4].uid;
        q.move_to(last, 0);
        assert_eq!(items(&q), [4, 1, 2, 9, 3]);
        assert_eq!(q.current(), Some(&2));
        let cur = q.entries()[q.index()].uid;
        assert!(q.remove(cur));
        assert_eq!(q.current(), Some(&9));
    }

    #[test]
    fn removing_last_and_empty() {
        let mut q = q(1, 0);
        let uid = q.entries()[0].uid;
        assert!(q.remove(uid));
        assert_eq!(q.current(), None);
        assert!(!q.advance(true));
        q.back();
        q.set_shuffle(true);
        q.play_next(vec![1]);
        assert_eq!(q.current(), Some(&1));
    }
}
