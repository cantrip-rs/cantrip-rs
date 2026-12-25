use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+0 and gains first strike until end of turn. Up to one other target creature gets +0/+2 and gains lifelink
/// until end of turn." (CR 115.3, 611.2a): the first target is required and checked first (CR 608.2b); the other is chosen only if
/// there is one and is not the first, and it is skipped if gone while the first still gets its bonus.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_and_gains_first_strike::<2, 0>(g, item)?;
    g.end_sentence();
    let Some(creature) = targets::object(g, item, 1) else { return Ok(()) };
    instruction(g, |g| {
        pump(g, item.object, creature, 0, 2);
        effects::gain_lifelink_until_end_of_turn(g, item.object, creature);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN.between(0, 1)], effect), ..oracle::RALLY_MANEUVER };
