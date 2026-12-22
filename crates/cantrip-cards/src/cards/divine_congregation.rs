use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, suspend, targets};
use cantrip_oracle as oracle;

/// "You gain 2 life for each creature target player controls." (CR 119.3). The count is of creatures that player controls
/// as the spell resolves, so a player with none gains nothing (CR 608.2h).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else {
        return Ok(());
    };
    let creatures = creatures_you_control(g, player);
    g.gain_life(item.controller, 2 * creatures as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    abilities: &[suspend::ability(mana("{1}{W}"), "Suspend 5\u{2014}{1}{W}")],
    suspend: Some(SuspendDef { count: 5, cost: mana("{1}{W}") }),
    ..oracle::DIVINE_CONGREGATION
};
