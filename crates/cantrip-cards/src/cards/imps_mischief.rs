use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Change the target of target spell with a single target. You lose life equal to that spell's mana value." (CR 115.7a):
/// the new target is chosen as this resolves. The life is lost whether or not the target could be changed (rulings
/// 2004-10-04, 2024-04-12), by this spell's controller, and the mana value is the spell's as it is on the stack, X
/// included (CR 202.3e).
fn retarget_and_lose_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    effects::change_first_target(g, item)?;
    let value = g.mana_value(spell) as i32;
    g.lose_life(item.controller, value);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL_WITH_A_SINGLE_TARGET], retarget_and_lose_life),
    ..oracle::IMPS_MISCHIEF
};
