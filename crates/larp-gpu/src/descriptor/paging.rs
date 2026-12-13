// SPDX-License-Identifier: GPL-3.0-or-later
// © 2026 worldsmith by worldsmithh — see NOTICE.md. Credit kept per §7(b).
//
//! Descriptor paging (patch 07, step 2): the dry run.
//!
//! The title asks for more view slots than one shader-visible heap holds
//! (`1,245,184` against `1,000,000`; see `patches-05`/`patches-07`), and a
//! second heap cannot exist beside the first on this driver (5a–5e). So the
//! plan is a window: the layer keeps the title's descriptors in a shadow store,
//! and binds each table into a page of the one visible heap, copying on miss.
//!
//! Before anything is copied, this module answers the only question that
//! decides whether that works: **does the working set fit?** With
//! `LARP_DESC_PAGING=1` every table bind names a page, a page cache of the size
//! the visible heap allows is driven by the same LRU the real pager would use,
//! and the misses are counted. No device call is made; nothing changes.
//!
//! Pages are [`PAGE_SLOTS`] slots, the size of one copy in `fill_null`'s terms
//! (4,096 × 32 B = 128 KB).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

/// Slots a page holds: one `CopyDescriptorsSimple` of 128 KB.
pub(crate) const PAGE_SLOTS: u32 = 4_096;

/// Counters of the dry run.
#[derive(Default)]
struct Stats {
    /// Binds that named a page already resident.
    hits: u64,
    /// Binds that named a page the cache had to make room for.
    misses: u64,
    /// Pages thrown out to make room.
    evicted: u64,
    /// Binds whose table crossed a page boundary (a real pager must copy two).
    split: u64,
    /// The most pages resident at once since the last report.
    high_water: u64,
}

/// The page cache: an LRU over page identities, sized by the visible heap.
struct Pager {
    /// Pages the visible heap can hold, `visible / PAGE_SLOTS`.
    capacity: usize,
    /// Least recently used first.
    order: Vec<u32>,
    /// Where each resident page sits in `order`.
    at: std::collections::HashMap<u32, usize>,
    stats: Stats,
}

impl Pager {
    fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            order: Vec::with_capacity(capacity.max(1)),
            at: std::collections::HashMap::new(),
            stats: Stats::default(),
        }
    }

    /// One table bind naming `pages`: the first and last page its slots cover.
    fn touch(&mut self, first: u32, last: u32) {
        if first != last {
            self.stats.split += 1;
        }
        for page in first..=last {
            if let Some(&i) = self.at.get(&page) {
                // Resident: move to the back.
                self.order.remove(i);
                for v in &mut self.at {
                    if *v.1 > i {
                        *v.1 -= 1;
                    }
                }
                self.at.insert(page, self.order.len());
                self.order.push(page);
                self.stats.hits += 1;
            } else {
                self.stats.misses += 1;
                if self.order.len() >= self.capacity {
                    let out = self.order.remove(0);
                    self.at.remove(&out);
                    for v in self.at.values_mut() {
                        *v -= 1;
                    }
                    self.stats.evicted += 1;
                }
                self.at.insert(page, self.order.len());
                self.order.push(page);
                self.stats.high_water = self.stats.high_water.max(self.order.len() as u64);
            }
        }
    }
}

static PAGER: OnceLock<Mutex<Pager>> = OnceLock::new();

/// Whether the dry run is wanted (`LARP_DESC_PAGING` set at all).
pub(crate) fn on() -> bool {
    static V: OnceLock<bool> = OnceLock::new();
    *V.get_or_init(|| std::env::var_os("LARP_DESC_PAGING").is_some())
}

fn pager() -> &'static Mutex<Pager> {
    PAGER.get_or_init(|| Mutex::new(Pager::new(1)))
}

/// Sizes the cache from the visible heap: the pages it could hold.
pub(crate) fn size_to(visible_slots: u32) {
    if !on() {
        return;
    }
    let capacity = usize::try_from(visible_slots / PAGE_SLOTS).unwrap_or(1);
    if let Ok(mut p) = pager().lock() {
        *p = Pager::new(capacity);
    }
    tracing::info!(
        visible_slots,
        capacity,
        page_slots = PAGE_SLOTS,
        "descriptor paging (LARP_DESC_PAGING, dry run): the page cache is sized to the visible heap, \
         nothing is copied and no device call is made"
    );
}

/// One table bind at a slot index: what the real pager would have to hold.
pub(crate) fn touch(index: u32, slots: u32) {
    if !on() {
        return;
    }
    let last = index.saturating_add(slots.saturating_sub(1));
    let (first, last) = (index / PAGE_SLOTS, last / PAGE_SLOTS);
    if let Ok(mut p) = pager().lock() {
        p.touch(first, last);
    }
}

/// Prints the dry run's counts and clears the interval.
pub(crate) fn report() {
    if !on() {
        return;
    }
    let Ok(mut p) = pager().lock() else { return };
    let s = std::mem::take(&mut p.stats);
    let binds = s.hits + s.misses;
    let rate = if binds == 0 {
        0.0
    } else {
        100.0 * s.hits as f64 / binds as f64
    };
    tracing::info!(
        binds,
        hits = s.hits,
        misses = s.misses,
        evicted = s.evicted,
        split = s.split,
        resident = p.order.len(),
        capacity = p.capacity,
        high_water = s.high_water,
        hit_rate_percent = format_args!("{rate:.1}"),
        "descriptor paging (dry run): page cache of the visible heap against the pages a session names"
    );
}

/// Keeps the interval honest: the reporter's own counter of binds a second.
pub(crate) static TOUCHED: AtomicU64 = AtomicU64::new(0);

/// Counts one touch, cheaply, for the reporter's sanity check.
pub(crate) fn tick() {
    TOUCHED.fetch_add(1, Ordering::Relaxed);
}

/// One bind given its GPU handle: a view descriptor is 32 bytes and a page is
/// `PAGE_SLOTS` of them, so the page identity follows from the handle.
pub(crate) fn touch_handle(handle: u64, slots: u32) {
    const STEP: u64 = 32;
    let index = u32::try_from(handle / STEP).unwrap_or(0);
    touch(index, slots);
}
