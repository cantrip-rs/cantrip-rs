use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. Then that creature's controller may pay {U}{U}. If the player does, they may copy
/// this spell and may choose a new target for that copy" (CR 707.10, 707.10c, 118.12). The controller is read before the creature
/// leaves the battlefield, so the player who pays is the one who controlled the creature when the spell resolved.
fn return_then_pay_to_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(creature);
    effects::return_first_target_to_hand(g, item)?;
    copy::may_pay_then_may_copy_this_spell(g, item, player, cost("{U}{U}"))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], return_then_pay_to_copy),
    ..oracle::STRING_OF_DISAPPEARANCES
};
