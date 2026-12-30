//! Public expedition state. The lighting, overlays and route cards share one
//! snapshot for an action, including on the independent playback copy.
use super::*;
use serde_json::Value;
use std::{cell::RefCell, sync::Arc};

type Key = (usize, u64, u64, usize, usize, usize, usize, Option<usize>);
thread_local! {
    static SNAPSHOT: RefCell<Option<(Key, Arc<Value>)>> = const { RefCell::new(None) };
}
pub(crate) fn invalidate() {
    SNAPSHOT.with(|s| *s.borrow_mut() = None);
}
pub(crate) fn view(g: &Game) -> Arc<Value> {
    let Some(e) = g.data.expedition.as_deref() else {
        return Arc::new(Value::Null);
    };
    let key = (
        std::ptr::from_ref(e) as usize,
        g.action_id,
        g.turn,
        g.stage,
        g.current,
        g.step as usize,
        g.options.len(),
        g.result,
    );
    SNAPSHOT.with(|slot| {
        let mut memo = slot.borrow_mut();
        if let Some((k, v)) = memo.as_ref()
            && *k == key
        {
            return Arc::clone(v);
        }
        let value = Arc::new(g.expedition_view());
        *memo = Some((key, Arc::clone(&value)));
        value
    })
}

pub(crate) fn visible(g: &Game, i: usize) -> bool {
    if g.data.expedition.is_none() {
        g.units.get(i).is_some_and(|u| u.visible())
    } else {
        g.exposed(i)
    }
}

pub(crate) fn anonymous(g: &Game, i: usize) -> bool {
    i >= g.seats
        && g.data
            .expedition
            .as_deref()
            .is_some_and(|e| e.curses.iter().any(|s| s == "nameless"))
}

pub(crate) fn can_flare(g: &Game) -> bool {
    g.data.expedition.is_some() && view(g)["can_flare"] == true
}
