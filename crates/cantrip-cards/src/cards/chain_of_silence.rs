use cantrip_api::*;
use cantrip_mechanics::{copy, effects, prevention, select, targets};
use cantrip_oracle as oracle;

const LAND: select::Selection = select::Selection::of(select::up_to(1), &[select::LAND]).called("land");

/// "Prevent all damage target creature would deal this turn" (CR 615.1, 611.2a): the granted prevention is `DAMAGE_DEALT_BY`, all of the
/// creature's damage and not only combat damage, given to the target if it is still legal (CR 608.2b).
/// "That creature's controller may sacrifice a land of their choice. If the player does, they may copy this spell and may choose a
/// new target for that copy" (CR 701.21, 707.10, 707.10c). The copy is made by the player who sacrificed the land.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::all_combat_damage_dealt_by_target_this_turn(g, item)?;
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(creature);
    if !effects::may_sacrifice(g, player, item.object, LAND)?.is_empty() {
        copy::may_copy_this_spell(g, item, player)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    granted_preventions: &[prevention::DAMAGE_DEALT_BY.text("Prevent all damage target creature would deal this turn.")],
    ..oracle::CHAIN_OF_SILENCE
};
