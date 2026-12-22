use cantrip_api::*;
use cantrip_mechanics::{jump_start, targets};
use cantrip_oracle as oracle;

/// "Tap target creature. Sonic Assault deals 2 damage to that creature's controller." (CR 701.26a, 120.3) A creature already tapped
/// is a legal target, and the damage is dealt all the same.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(creature);
    let controller = g.controller(creature);
    g.damage(item.object, Target::Player(controller), 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    exile_casts: &[jump_start::CAST],
    granted_replacements: &[jump_start::EXILED_AS_IT_LEAVES_THE_STACK],
    ..oracle::SONIC_ASSAULT
};
