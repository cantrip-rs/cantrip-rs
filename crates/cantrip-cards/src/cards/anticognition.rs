use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays, effects, targets};
use cantrip_oracle as oracle;

/// "Counter target creature or planeswalker spell unless its controller pays {2}. If an opponent has eight or more cards in
/// their graveyard, instead counter that spell, then scry 2" (CR 118.12, 608.2c, 701.22). One opponent alone must have the eight, asked
/// as this resolves, and with the target gone the spell does nothing at all (CR 608.2b), no scry included.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let eight = g.state().opponents(item.controller).any(|p| g.state().graveyard_cards(p).count() >= 8);
    if eight {
        effects::counter_first_target(g, item)?;
        effects::scry_two(g, item)
    } else {
        counter_unless_pays(g, item, 0, generic(2))?;
        Ok(())
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER_SPELL], effect),
    ..oracle::ANTICOGNITION
};
