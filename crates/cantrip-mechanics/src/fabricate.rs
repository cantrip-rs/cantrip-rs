//! Fabricate N (CR 702.123a), a triggered ability: "When this permanent enters, you may put N +1/+1 counters on it. If you
//! don't, create N 1/1 colorless Servo artifact creature tokens." Each instance triggers separately (CR 702.123b). Marionette
//! Apprentice prints it with 1, Marionette Master with 3. `TRIGGER_1`, `TRIGGER_2` and `TRIGGER_3` are the three printed forms.
//!
//! The choice is made as the ability resolves. If the permanent can't take the counters for any reason - it is no longer the
//! permanent that entered (CR 400.7), or counters can't be put on it (Solemnity; CR 122.6, 101.2) - nothing is asked and the
//! Servos are created (the card's ruling of 2024-06-07).
//!
//! A card with fabricate 1 lists `TRIGGER_1` among its `abilities` and `tokens::SERVO` in its `EXTRA`.

use crate::effects::ask_may;
use crate::tokens;
use crate::triggers::THIS_ENTERS;
use cantrip_api::*;

/// Fabricate `N` as it resolves for `item`: N +1/+1 counters on the source if it can take them and its controller chooses to,
/// otherwise N Servo tokens together (CR 702.123a).
pub fn fabricate<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let can_take_counters = g.is_on_battlefield(item.object) && !g.counters_banned(item.object, item.controller, CounterKind::PlusOne);
    if can_take_counters && ask_may(g, item.controller, item.object, Purpose::PutCounters(CounterKind::PlusOne, N as u8))? {
        g.add_counters(item.object, CounterKind::PlusOne, N);
    } else {
        tokens::create(g, item.controller, &tokens::SERVO, N as u32)?;
    }
    Ok(())
}

/// Fabricate 1 (CR 702.123a).
pub const TRIGGER_1: AbilityDef = triggered(
    THIS_ENTERS,
    fabricate::<1>,
    "Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless Servo artifact creature token.)",
);

/// Fabricate 2 (CR 702.123a): "Fabricate 2 (When this creature enters, put two +1/+1 counters on it or create two 1/1 colorless
/// Servo artifact creature tokens.)" Angel of Invention, Cultivator of Blades, Elegant Edgecrafters, Visionary Augmenter and
/// Weaponcraft Enthusiast print it.
pub const TRIGGER_2: AbilityDef = triggered(
    THIS_ENTERS,
    fabricate::<2>,
    "Fabricate 2 (When this creature enters, put two +1/+1 counters on it or create two 1/1 colorless Servo artifact creature tokens.)",
);

/// Fabricate 3 (CR 702.123a): "Fabricate 3 (When this creature enters, put three +1/+1 counters on it or create three 1/1 colorless
/// Servo artifact creature tokens.)" Marionette Master prints it.
pub const TRIGGER_3: AbilityDef = triggered(
    THIS_ENTERS,
    fabricate::<3>,
    "Fabricate 3 (When this creature enters, put three +1/+1 counters on it or create three 1/1 colorless Servo artifact creature tokens.)",
);
