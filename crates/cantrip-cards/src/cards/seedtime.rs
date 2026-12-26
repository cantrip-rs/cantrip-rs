use cantrip_api::*;
use cantrip_mechanics::{effects, history, your_turn};
use cantrip_oracle as oracle;

/// "Take an extra turn after this one if an opponent cast a blue spell this turn" (CR 608.2c): asked as the spell resolves, so one cast in
/// response counts.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if history::an_opponent_cast_a_blue_spell_this_turn(g, &g.item_asker(item, item.controller)) {
        effects::take_an_extra_turn(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cast_only_if: Some(your_turn),
    spell: spell(&[], effect),
    ..oracle::SEEDTIME
};
