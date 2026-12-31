//! Play order: normal or shuffled, with or without repeat.
//!
//! Shuffle works like a shuffled deck of cards: the playlist is shuffled once and then played
//! in that order. This way every track is played exactly once, and "Previous" leads to the
//! track that was really played before. With "Repeat: all" the deck is reshuffled after the
//! last track.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

/// Repeat mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RepeatMode {
    /// Stop at the end of the playlist.
    #[default]
    Off,
    /// Start over after the last track.
    All,
    /// Keep playing the current track.
    One,
}

pub struct PlayOrder {
    order: Vec<usize>,
    shuffle: bool,
    rng: fastrand::Rng,
}

impl PlayOrder {
    pub fn new() -> Self {
        Self { order: Vec::new(), shuffle: false, rng: fastrand::Rng::new() }
    }

    #[cfg(test)]
    fn with_seed(seed: u64) -> Self {
        Self { order: Vec::new(), shuffle: false, rng: fastrand::Rng::with_seed(seed) }
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    pub fn shuffle(&self) -> bool {
        self.shuffle
    }

    /// New playlist with `len` tracks.
    pub fn reset(&mut self, len: usize) {
        self.order = (0..len).collect();
        if self.shuffle {
            self.rng.shuffle(&mut self.order);
        }
    }

    /// Shuffle on/off. The current track is moved to the front so that all others follow it in
    /// a new order.
    pub fn set_shuffle(&mut self, on: bool, current: Option<usize>) {
        self.shuffle = on;
        let len = self.order.len();
        self.order = (0..len).collect();
        if on {
            self.rng.shuffle(&mut self.order);
            if let Some(cur) = current {
                self.move_to_front(cur);
            }
        }
    }

    /// With shuffle: move a track chosen by hand to the front so that all others still get
    /// their turn afterwards.
    pub fn chosen(&mut self, index: usize) {
        if self.shuffle {
            self.move_to_front(index);
        }
    }

    /// The playlist was edited. `mapping` translates old into new positions (None = removed).
    /// The existing shuffle order is kept; new tracks are inserted randomly after `current`.
    pub fn remap(&mut self, mapping: impl Fn(usize) -> Option<usize>, new_len: usize, current: Option<usize>) {
        if !self.shuffle {
            self.order = (0..new_len).collect();
            return;
        }
        let mut seen = vec![false; new_len];
        let mut order: Vec<usize> = Vec::with_capacity(new_len);
        for &old in &self.order {
            if let Some(new) = mapping(old).filter(|&n| n < new_len && !seen[n]) {
                seen[new] = true;
                order.push(new);
            }
        }
        let mut fresh: Vec<usize> = (0..new_len).filter(|&n| !seen[n]).collect();
        self.rng.shuffle(&mut fresh);
        let start = current.and_then(|c| order.iter().position(|&i| i == c)).map_or(0, |p| p + 1);
        for n in fresh {
            let at = self.rng.usize(start..=order.len());
            order.insert(at, n);
        }
        self.order = order;
    }

    /// First track of the order.
    pub fn first(&self) -> Option<usize> {
        self.order.first().copied()
    }

    /// Track after `current`. `wrap`: start over at the end (reshuffled with shuffle).
    pub fn next(&mut self, current: usize, wrap: bool) -> Option<usize> {
        let pos = self.position(current)?;
        if pos + 1 < self.order.len() {
            return Some(self.order[pos + 1]);
        }
        if !wrap {
            return None;
        }
        if self.shuffle && self.order.len() > 1 {
            self.rng.shuffle(&mut self.order);
            // Not the same track twice in a row.
            if self.order[0] == current {
                let last = self.order.len() - 1;
                self.order.swap(0, last);
            }
        }
        self.first()
    }

    /// Track before `current`. `wrap`: jump to the last one at the beginning.
    pub fn previous(&self, current: usize, wrap: bool) -> Option<usize> {
        let pos = self.position(current)?;
        if pos > 0 {
            Some(self.order[pos - 1])
        } else if wrap {
            self.order.last().copied()
        } else {
            None
        }
    }

    fn position(&self, index: usize) -> Option<usize> {
        self.order.iter().position(|&i| i == index)
    }

    fn move_to_front(&mut self, index: usize) {
        if let Some(pos) = self.position(index) {
            let item = self.order.remove(pos);
            self.order.insert(0, item);
        }
    }
}

impl Default for PlayOrder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walk(order: &mut PlayOrder, wrap: bool) -> Vec<usize> {
        let mut out = vec![order.first().unwrap()];
        while let Some(n) = order.next(*out.last().unwrap(), wrap) {
            out.push(n);
            if out.len() > order.len() * 3 {
                break;
            }
        }
        out
    }

    #[test]
    fn normal_order_runs_through_and_stops() {
        let mut o = PlayOrder::new();
        o.reset(4);
        assert_eq!(walk(&mut o, false), vec![0, 1, 2, 3]);
        assert_eq!(o.previous(0, false), None);
        assert_eq!(o.previous(0, true), Some(3));
        assert_eq!(o.next(3, true), Some(0));
    }

    #[test]
    fn shuffle_plays_every_track_once() {
        let mut o = PlayOrder::with_seed(7);
        o.reset(20);
        o.set_shuffle(true, Some(5));
        let played = walk(&mut o, false);
        assert_eq!(played[0], 5, "laufender Titel bleibt vorn");
        let mut sorted = played.clone();
        sorted.sort();
        assert_eq!(sorted, (0..20).collect::<Vec<_>>());
        assert_ne!(played, (0..20).collect::<Vec<_>>(), "should be shuffled");
        // Previous leads to the track played before.
        assert_eq!(o.previous(played[3], false), Some(played[2]));
    }

    #[test]
    fn shuffle_with_repeat_reshuffles_without_direct_repeat() {
        let mut o = PlayOrder::with_seed(1);
        o.reset(5);
        o.set_shuffle(true, None);
        for _ in 0..50 {
            let last = *walk(&mut o, false).last().unwrap();
            let next = o.next(last, true).unwrap();
            assert_ne!(next, last);
        }
    }

    #[test]
    fn chosen_track_is_followed_by_all_others() {
        let mut o = PlayOrder::with_seed(9);
        o.reset(8);
        o.set_shuffle(true, None);
        o.chosen(4);
        let played = walk(&mut o, false);
        assert_eq!(played[0], 4);
        assert_eq!(played.len(), 8);
    }

    #[test]
    fn remap_keeps_shuffle_order_and_adds_new_tracks_later() {
        let mut o = PlayOrder::with_seed(4);
        o.reset(5);
        o.set_shuffle(true, Some(2));
        let before = walk(&mut o, false);
        // Track at old position 4 removed, two new ones (5, 6) at the end
        let map = |i: usize| if i == 4 { None } else { Some(i) };
        o.remap(map, 6, Some(2));
        let after = walk(&mut o, false);
        assert_eq!(after.len(), 6);
        let kept: Vec<usize> = after.iter().copied().filter(|&i| i < 4).collect();
        let expected: Vec<usize> = before.iter().copied().filter(|&i| i < 4).collect();
        assert_eq!(kept, expected, "alte Reihenfolge bleibt");
        assert_eq!(after[0], 2, "laufender Titel bleibt vorn");
    }

    #[test]
    fn shuffle_off_returns_to_normal_order() {
        let mut o = PlayOrder::with_seed(3);
        o.reset(6);
        o.set_shuffle(true, Some(2));
        o.set_shuffle(false, Some(2));
        assert_eq!(o.next(2, false), Some(3));
    }
}
