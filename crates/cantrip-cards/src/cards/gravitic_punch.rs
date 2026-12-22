use cantrip_api::*;
use cantrip_mechanics::{jump_start, targets};
use cantrip_oracle as oracle;

/// "Target creature you control deals damage equal to its power to target player." The creature is the source (CR 120.1); with
/// either target gone there is no damage (CR 608.2b), nor with a power of 0 or less (CR 107.1b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(creature), Some(player)) = (targets::object(g, item, 0), targets::player(g, item, 1)) else { return Ok(()) };
    let power = g.chars(creature).power.unwrap_or(0).max(0) as u32;
    g.damage(creature, Target::Player(player), power);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::PLAYER], effect),
    exile_casts: &[jump_start::CAST],
    granted_replacements: &[jump_start::EXILED_AS_IT_LEAVES_THE_STACK],
    ..oracle::GRAVITIC_PUNCH
};
