use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets};
use cantrip_oracle as oracle;

/// "Choose any target. Scry 3, then reveal the top card of your library. Riddle of Lightning deals damage equal to that card's
/// mana value to that permanent or player." The damage is the revealed card's mana value (CR 120.3).
fn scry_three_then_damage_by_revealed_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(top) = effects::scry_then_reveal_top::<3>(g, item)? else { return Ok(()) };
    let mana_value = g.mana_value(top);
    damage_target(g, item, 0, mana_value);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], scry_three_then_damage_by_revealed_mana_value),
    ..oracle::RIDDLE_OF_LIGHTNING
};
