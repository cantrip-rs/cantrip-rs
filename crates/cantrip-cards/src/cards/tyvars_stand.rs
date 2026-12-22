use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gets +X/+X and gains hexproof and indestructible until end of turn." One instruction; X is fixed as
/// the spell resolves. The keywords are continuous effects from this spell (CR 611.2a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = item.x as i32;
    instruction(g, |g| {
        pump(g, item.object, creature, x, x);
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Hexproof);
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Indestructible);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL], effect), ..oracle::TYVARS_STAND };
