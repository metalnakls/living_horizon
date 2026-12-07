//! Assemble paged offline-player lists without displaying a partial update.
use std::collections::BTreeMap;

pub struct Pages<T> {
    total: usize,
    parts: BTreeMap<usize, Vec<T>>,
}

impl<T> Default for Pages<T> {
    fn default() -> Self {
        Self {
            total: 0,
            parts: BTreeMap::new(),
        }
    }
}

impl<T> Pages<T> {
    /// A first page starts a list. A missing or out-of-order page discards it.
    pub fn push(&mut self, index: usize, total: usize, values: Vec<T>) -> Option<Vec<T>> {
        if total == 0 || total > 4096 || index >= total {
            return None;
        }
        if index == 0 {
            self.parts.clear();
            self.total = total;
        } else if self.total != total || index != self.parts.len() {
            self.parts.clear();
            self.total = 0;
            return None;
        }
        self.parts.insert(index, values);
        if self.parts.len() != total {
            return None;
        }
        let values = std::mem::take(&mut self.parts)
            .into_values()
            .flatten()
            .collect();
        self.total = 0;
        Some(values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publishes_only_complete_list_and_replaces_old_session() {
        let mut pages = Pages::default();
        assert_eq!(pages.push(0, 3, vec![1]), None);
        assert_eq!(pages.push(2, 3, vec![3]), None);
        assert_eq!(pages.push(1, 3, vec![2]), None);
        assert_eq!(pages.push(0, 3, vec![1]), None);
        assert_eq!(pages.push(1, 3, vec![2]), None);
        assert_eq!(pages.push(2, 3, vec![3]), Some(vec![1, 2, 3]));
        assert_eq!(pages.push(0, 2, vec![9]), None);
        assert_eq!(pages.push(0, 2, vec![4]), None);
        assert_eq!(pages.push(1, 2, vec![5]), Some(vec![4, 5]));
        assert_eq!(pages.push(0, 0, vec![8]), None);
    }
}
