use cantrip_api::*;
use cantrip_mechanics::attach::{equip, put_counter_on_that_creature};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on it": on the creature that attacked (CR 603.2, 122.1).
fn put_a_plus_one_counter_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    put_counter_on_that_creature(g, item, CounterKind::PlusOne)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            cantrip_mechanics::triggers::ATTACHED_CREATURE_ATTACKS_SUBJECT,
            put_a_plus_one_counter_on_it,
            "Whenever equipped creature attacks, put a +1/+1 counter on it.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::ARMORY_OF_IROAS
};
