//! Motion that follows layout: an indicator that slides between choices (the tabs, the segmented
//! controls, the settings sections) and a card body that opens and closes to its measured height.
//!
//! A [`Track`] remembers where a row of choices was laid out in the last frame, from probes painted
//! inside the row and each choice; the indicator then moves toward the chosen one's place with a
//! gpui-base transition, which also honours reduced motion.

use gpui_kit::base::motion::{MotionReveal, Presence, TransitionId, transition};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Bounds, ElementId, Entity, Pixels, Window, canvas, point};

use crate::theme::{self, NORMAL, SLOW};

/// Where a row of choices and each choice were in the last frame, in window coordinates.
#[derive(Default)]
pub(crate) struct Track {
    row: Option<Bounds<Pixels>>,
    items: Vec<Option<Bounds<Pixels>>>,
}

impl Track {
    /// The track of the row `id`, kept while the row is drawn in consecutive frames.
    pub(crate) fn of(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Entity<Track> {
        window.use_keyed_state(id, cx, |_, _| Track::default())
    }

    /// The row's width when it was last laid out.
    pub(crate) fn width(&self) -> Option<Pixels> {
        self.row.map(|row| row.size.width)
    }

    fn record(&mut self, slot: Option<usize>, bounds: Bounds<Pixels>) -> bool {
        let place = match slot {
            None => &mut self.row,
            Some(index) => {
                if self.items.len() <= index {
                    self.items.resize(index + 1, None);
                }
                &mut self.items[index]
            }
        };
        let changed = *place != Some(bounds);
        *place = Some(bounds);
        changed
    }
}

/// An invisible probe filling its parent that records the parent's bounds: the row's own when
/// `slot` is `None`, otherwise choice `slot`'s. A change redraws the view once more, so the
/// indicator follows a window resize within a frame.
pub(crate) fn probe(track: &Entity<Track>, slot: Option<usize>) -> impl IntoElement + use<> {
    let track = track.clone();
    canvas(
        move |bounds, _, cx| {
            track.update(cx, |track, cx| {
                if track.record(slot, bounds) {
                    cx.notify();
                }
            })
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

/// Where choice `index` sits within the row, moving there from wherever it was shown last.
/// `None` until both have been laid out once; callers then mark the choice itself.
pub(crate) fn mark(
    track: &Entity<Track>,
    index: usize,
    id: impl Into<TransitionId>,
    window: &mut Window,
    cx: &mut App,
) -> Option<Bounds<Pixels>> {
    let state = track.read(cx);
    let row = state.row?;
    let item = state.items.get(index).copied().flatten()?;
    let target = Bounds::new(point(item.origin.x - row.origin.x, item.origin.y - row.origin.y), item.size);
    Some(transition(id, target, theme::transition(SLOW, theme::ease_move), window, cx))
}

/// `child` revealed to its measured height while `open`, closing to nothing otherwise, on the
/// Fluent move curve; the cards around it follow its height.
pub(crate) fn reveal(
    id: impl Into<ElementId>,
    open: bool,
    child: impl IntoElement,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let id = id.into();
    let sample =
        Presence::new(id.clone(), open).transition(theme::transition(NORMAL, theme::ease_move)).sample(window, cx);
    sample.should_render().then(|| MotionReveal::new(id, sample.progress, child.into_any_element()).into_any_element())
}
