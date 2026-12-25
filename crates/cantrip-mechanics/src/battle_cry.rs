//! Battle cry (CR 702.92a): "Whenever this creature attacks, each other attacking creature gets +1/+0 until end of
//! turn." Hero of Bladehold and Sanguine Evangelist print it.
//!
//! A card with battle cry lists `TRIGGER` among its `abilities`.

use cantrip_api::*;

fn this_attacks(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if *attacker == source => Fired::PLAIN,
        _ => None,
    }
}

/// "Each other attacking creature gets +1/+0 until end of turn" (CR 611.2c): the keyword's trigger, and the same ability worded
/// out on Wingnut, Bat on the Belfry.
pub fn pump_other_attackers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::effects::other_attacking_creatures_get_until_end_of_turn::<1, 0>(g, item)
}

pub const TRIGGER: AbilityDef = triggered(when(EventMask::ATTACKS, this_attacks), pump_other_attackers, "Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)");
