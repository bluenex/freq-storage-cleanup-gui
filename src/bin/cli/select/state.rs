use std::path::PathBuf;

use freq_storage_cleanup::listing::group_items;
use freq_storage_cleanup::scan::Item;

pub enum Row {
    Header { name: String, size: u64 },
    Item(usize),
}

/// What the checklist shows and where the cursor is. `cursor` always points at an item row.
pub struct SelectState {
    pub items: Vec<Item>,
    pub rows: Vec<Row>,
    pub cursor: usize,
    /// First row on screen.
    pub offset: usize,
    pub hide_empty: bool,
    home: PathBuf,
}

impl SelectState {
    pub fn new(items: Vec<Item>, home: PathBuf) -> Self {
        let mut state = Self {
            items,
            rows: Vec::new(),
            cursor: 0,
            offset: 0,
            hide_empty: true,
            home,
        };
        state.rebuild();
        state
    }

    /// Recomputes rows after the hide 0 B filter changes.
    pub fn rebuild(&mut self) {
        self.rows.clear();
        for group in group_items(&self.items, &self.home, self.hide_empty) {
            self.rows.push(Row::Header {
                name: group.name,
                size: group.size,
            });
            self.rows.extend(group.indices.into_iter().map(Row::Item));
        }
        self.cursor = self.cursor.min(self.rows.len().saturating_sub(1));
        if !self.on_item(self.cursor) {
            self.step(1);
        }
    }

    fn on_item(&self, row: usize) -> bool {
        matches!(self.rows.get(row), Some(Row::Item(_)))
    }

    /// The item under the cursor, if the list isn't empty.
    pub fn current(&self) -> Option<usize> {
        match self.rows.get(self.cursor) {
            Some(Row::Item(i)) => Some(*i),
            _ => None,
        }
    }

    /// Moves the cursor by `by` item rows, skipping headers and stopping at the ends.
    pub fn step(&mut self, by: isize) {
        let dir = by.signum();
        let mut moved = 0;
        let mut row = self.cursor as isize;
        while moved < by.abs() {
            let next = row + dir;
            if next < 0 || next as usize >= self.rows.len() {
                break;
            }
            row = next;
            if self.on_item(row as usize) {
                self.cursor = row as usize;
                moved += 1;
            }
        }
    }

    pub fn toggle(&mut self) {
        if let Some(i) = self.current() {
            let item = &mut self.items[i];
            if item.keep_reason.is_none() {
                item.selected = !item.selected;
            }
        }
    }

    pub fn select_all(&mut self, on: bool) {
        let hide_empty = self.hide_empty;
        for item in &mut self.items {
            item.selected = on && item.keep_reason.is_none() && !(hide_empty && item.size == 0);
        }
    }

    pub fn toggle_hide_empty(&mut self) {
        self.hide_empty = !self.hide_empty;
        if self.hide_empty {
            // Hidden rows must not stay selected, or they'd be cleaned unseen.
            self.items
                .iter_mut()
                .filter(|i| i.size == 0)
                .for_each(|i| i.selected = false);
        }
        self.rebuild();
    }

    pub fn selected_size(&self) -> u64 {
        self.items
            .iter()
            .filter(|i| i.selected && i.keep_reason.is_none())
            .map(|i| i.size)
            .sum()
    }

    /// Scrolls so the cursor row, and the header right above it, are on screen.
    pub fn scroll_into_view(&mut self, height: usize) {
        let top = match self.cursor.checked_sub(1) {
            Some(above) if !self.on_item(above) => above,
            _ => self.cursor,
        };
        if top < self.offset {
            self.offset = top;
        } else if self.cursor >= self.offset + height {
            self.offset = self.cursor + 1 - height;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use freq_storage_cleanup::rules::RULES;

    fn item(rule: usize, size: u64) -> Item {
        Item {
            size,
            ..Item::new(&RULES[rule], "x", Vec::new())
        }
    }

    #[test]
    fn cursor_skips_headers_and_stops_at_ends() {
        // Two rules in different groups give header, item, header, item.
        let first = RULES.iter().position(|r| r.group != RULES[0].group).unwrap();
        let mut state = SelectState::new(vec![item(0, 10), item(first, 20)], PathBuf::from("/h"));
        assert_eq!(state.cursor, 1);
        state.step(1);
        assert_eq!(state.cursor, 3);
        state.step(5);
        assert_eq!(state.cursor, 3);
        state.step(-5);
        assert_eq!(state.cursor, 1);
    }

    #[test]
    fn hiding_empty_rows_deselects_them() {
        let mut state = SelectState::new(vec![item(2, 0), item(3, 5)], PathBuf::from("/h"));
        state.hide_empty = false;
        state.rebuild();
        state.select_all(true);
        state.toggle_hide_empty();
        assert!(!state.items[0].selected);
        assert!(state.items[1].selected);
    }
}
