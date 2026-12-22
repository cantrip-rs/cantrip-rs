use cantrip_api::*;
use cantrip_mechanics::{graveyards, library, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +X/+X until end of turn, where X is 3 plus the number of cards named Muscle Burst in all graveyards." One
/// instruction; the graveyards are counted as the spell resolves (CR 608.2h), when this spell is on the stack and not in one.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let q: &dyn Game = g;
    let named = graveyards::cards_in_graveyards(q.state()).filter(|&id| library::object_names(q, id).contains(&"Muscle Burst")).count() as i32;
    let x = 3 + named;
    instruction(g, |g| {
        pump(g, item.object, creature, x, x);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::MUSCLE_BURST };
