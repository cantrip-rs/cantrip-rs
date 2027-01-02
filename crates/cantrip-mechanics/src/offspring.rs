//! Offspring [cost] (CR 702.175a): "You may pay an additional [cost] as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token that's a copy of it." Thundertrap Trainer and Pawpatch Recruit print it.
//!
//! A card with offspring gives `kicker(cost)` as its `kicker` and lists `trigger(text)` among its `abilities`.
//!
//! A card that gives it to spells ("Creature spells you cast gain offspring {2} as you cast them", Zinnia, Valley's Voice) lists
//! `granted(cost, text)` among its `delayed` abilities, names it in a `SpellGain`, and gives two labels for the announcement
//! ("cast without offspring", then paying it) as its `labels`.

use crate::triggers::THIS_ENTERS;
use cantrip_api::*;

/// The additional cost, paid once.
pub const fn kicker(cost: ManaCost) -> Kicker {
    Kicker { cost, extra: None, multi: false, waterbend: false }
}

/// A copy of the creature that entered, except that it is 1/1 (CR 707.2, 707.9b).
fn create_offspring(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let values = g.copiable_values(item.object).sized(1, 1);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub const fn trigger(text: &'static str) -> AbilityDef {
    triggered(THIS_ENTERS, create_offspring, text)
        .condition(crate::kicker::was_kicked)
}

/// The offspring ability a creature spell has from another object, beside any it prints or has from a third: each instance is
/// paid on its own and makes a token for its own payment.
pub const fn granted(cost: ManaCost, text: &'static str) -> AbilityDef {
    paid_as_it_is_cast_for_its_permanent(OptionalCost::new(Cost::mana(cost)), THIS_ENTERS, create_offspring, text)
}
