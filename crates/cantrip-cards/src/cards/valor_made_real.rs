use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature can block any number of creatures this turn." This lifts the creature's limit on how many attackers it
/// may block (CR 509.1a) for the rest of the turn and changes nothing else.
fn valor(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::BlockCapacity(BlockCapacity::AnyNumber), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], valor), ..oracle::VALOR_MADE_REAL };
