use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

fn winterthorn_blessing(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(mine) = targets::object(g, item, 0) {
        g.add_counters(mine, CounterKind::PlusOne, 1);
    }
    if let Some(theirs) = targets::object(g, item, 1) {
        effects::tap_these_and_keep_them_tapped(g, item, &[theirs]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[up_to_one(targets::CREATURE_YOU_CONTROL.filter), up_to_one(targets::CREATURE_YOU_DONT_CONTROL.filter)],
        winterthorn_blessing,
    ),
    ways: &[flashback::way(cost("{1}{G}{U}"), "Flashback {1}{G}{U}")],
    ..oracle::WINTERTHORN_BLESSING
};
