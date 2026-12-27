use std::collections::HashMap;

#[derive(Debug, Default, Clone)]
pub struct CategoryIndex {
    names: Vec<String>,
    slots: HashMap<String, usize>,
}

impl CategoryIndex {
    pub fn first_seen<'a, I>(items: I) -> Self
    where
        I: IntoIterator<Item = &'a str>,
    {
        let mut index = CategoryIndex::default();

        for item in items {
            index.insert(item);
        }

        index
    }

    pub fn first_seen_non_empty<'a, I>(items: I) -> Self
    where
        I: IntoIterator<Item = &'a str>,
    {
        Self::first_seen(items.into_iter().filter(|item| !item.is_empty()))
    }

    pub fn assign<I>(items: I) -> (Self, Vec<usize>)
    where
        I: IntoIterator,
        I::Item: AsRef<str>,
    {
        let mut index = CategoryIndex::default();

        let slots = items
            .into_iter()
            .map(|item| index.insert(item.as_ref()))
            .collect();

        (index, slots)
    }

    pub fn members(&self, slots: &[usize]) -> Vec<Vec<usize>> {
        let mut members = vec![Vec::new(); self.len()];

        for (item, &slot) in slots.iter().enumerate() {
            members[slot].push(item);
        }

        members
    }

    pub fn insert(&mut self, item: &str) -> usize {
        if let Some(&slot) = self.slots.get(item) {
            return slot;
        }

        let slot = self.names.len();

        self.names.push(item.to_string());
        self.slots.insert(item.to_string(), slot);

        slot
    }

    pub fn slot(&self, item: &str) -> Option<usize> {
        self.slots.get(item).copied()
    }

    pub fn slot_or_first(&self, item: &str) -> usize {
        self.slot(item).unwrap_or(0)
    }

    pub fn names(&self) -> &[String] {
        &self.names
    }

    pub fn into_names(self) -> Vec<String> {
        self.names
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_first_seen_order_and_finds_each_slot() {
        let index = CategoryIndex::first_seen(["b", "a", "b", "c", "a"]);

        assert_eq!(index.names(), ["b", "a", "c"]);
        assert_eq!(index.slot("c"), Some(2));
        assert_eq!(index.slot_or_first("zzz"), 0);
    }

    #[test]
    fn assign_gives_every_item_its_slot_and_members_lists_them_back() {
        let (index, slots) = CategoryIndex::assign(["b", "a", "b"]);

        assert_eq!(slots, [0, 1, 0]);
        assert_eq!(index.members(&slots), [vec![0, 2], vec![1]]);
        assert_eq!(index.into_names(), ["b", "a"]);
    }

    #[test]
    fn the_non_empty_variant_skips_blank_categories() {
        let index = CategoryIndex::first_seen_non_empty(["", "x", "", "y"]);

        assert_eq!(index.names(), ["x", "y"]);
        assert_eq!(index.slot(""), None);
    }
}
