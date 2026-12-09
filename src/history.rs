//! Pure-Rust bounded chat history buffer, paging, and search helpers.

use std::collections::VecDeque;

/// Default maximum number of stored chat messages.
pub const DEFAULT_CAPACITY: usize = 16_384;

/// A single captured chat entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatEntry {
    /// 1-based sequence number in the session.
    pub index: u64,
    /// Tag such as `"CHAT"` or `"SYSTEM"`.
    pub kind: &'static str,
    /// Plain text content of the message.
    pub text: String,
}

/// Bounded ring buffer of chat messages (oldest evicted when capacity is reached).
#[derive(Debug)]
pub struct ChatHistory {
    capacity: usize,
    next_index: u64,
    entries: VecDeque<ChatEntry>,
}

impl Default for ChatHistory {
    fn default() -> Self {
        Self::new(DEFAULT_CAPACITY)
    }
}

impl ChatHistory {
    /// Create a new history buffer with the given maximum message capacity (minimum 1).
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(1);
        Self {
            capacity: cap,
            next_index: 1,
            entries: VecDeque::with_capacity(cap.min(1024)),
        }
    }

    /// Update the maximum capacity, trimming oldest entries if needed.
    pub fn set_capacity(&mut self, capacity: usize) {
        self.capacity = capacity.max(1);
        while self.entries.len() > self.capacity {
            self.entries.pop_front();
        }
    }

    /// Configured maximum capacity.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Number of currently stored messages.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no messages are stored.
    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Append a message, evicting the oldest if at capacity.
    pub fn push(&mut self, kind: &'static str, text: impl Into<String>) {
        if self.entries.len() >= self.capacity {
            self.entries.pop_front();
        }
        let entry = ChatEntry {
            index: self.next_index,
            kind,
            text: text.into(),
        };
        self.next_index += 1;
        self.entries.push_back(entry);
    }

    /// Remove all stored entries.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Return the most recent `count` entries in chronological order (oldest -> newest).
    pub fn recent(&self, count: usize) -> Vec<&ChatEntry> {
        let n = count.min(self.entries.len());
        let start = self.entries.len() - n;
        self.entries.range(start..).collect()
    }

    /// Return a 1-based page of entries, ordered newest-first, along with total pages.
    pub fn page(&self, page_1_based: usize, page_size: usize) -> (Vec<&ChatEntry>, usize) {
        let size = page_size.max(1);
        if self.entries.is_empty() {
            return (Vec::new(), 0);
        }
        let total_pages = self.entries.len().div_ceil(size);
        let page = page_1_based.max(1).min(total_pages);
        let skip = (page - 1) * size;
        let items = self.entries.iter().rev().skip(skip).take(size).collect();
        (items, total_pages)
    }

    /// Case-insensitive substring search, returning up to `limit` newest matches.
    pub fn search(&self, query: &str, limit: usize) -> Vec<&ChatEntry> {
        let q = query.trim().to_lowercase();
        if q.is_empty() || limit == 0 {
            return Vec::new();
        }
        self.entries
            .iter()
            .rev()
            .filter(|e| e.text.to_lowercase().contains(&q))
            .take(limit)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_oldest_when_capacity_exceeded() {
        let mut h = ChatHistory::new(3);
        h.push("CHAT", "one");
        h.push("CHAT", "two");
        h.push("CHAT", "three");
        h.push("CHAT", "four");
        assert_eq!(h.len(), 3);
        let recent: Vec<&str> = h.recent(10).into_iter().map(|e| e.text.as_str()).collect();
        assert_eq!(recent, vec!["two", "three", "four"]);
    }

    #[test]
    fn set_capacity_trims_excess_entries() {
        let mut h = ChatHistory::new(10);
        for i in 1..=5 {
            h.push("CHAT", format!("msg {i}"));
        }
        h.set_capacity(2);
        assert_eq!(h.len(), 2);
        assert_eq!(h.recent(2)[0].text, "msg 4");
        assert_eq!(h.recent(2)[1].text, "msg 5");
    }

    #[test]
    fn paging_returns_newest_first() {
        let mut h = ChatHistory::new(10);
        for i in 1..=5 {
            h.push("CHAT", format!("m{i}"));
        }
        let (p1, total) = h.page(1, 2);
        assert_eq!(total, 3);
        assert_eq!(p1.iter().map(|e| e.text.as_str()).collect::<Vec<_>>(), vec!["m5", "m4"]);

        let (p3, _) = h.page(3, 2);
        assert_eq!(p3.iter().map(|e| e.text.as_str()).collect::<Vec<_>>(), vec!["m1"]);
    }

    #[test]
    fn search_is_case_insensitive_and_newest_first() {
        let mut h = ChatHistory::new(10);
        h.push("CHAT", "Hello World");
        h.push("SYSTEM", "Saved world");
        h.push("CHAT", "Unrelated");
        let hits = h.search("WORLD", 5);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].text, "Saved world");
        assert_eq!(hits[1].text, "Hello World");
    }
}
