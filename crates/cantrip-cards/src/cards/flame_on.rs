use cantrip_api::*;
use cantrip_mechanics::{effects, noncreature_nonland_cards_in_graveyard, targets};
use cantrip_oracle as oracle;

/// "Put X +1/+1 counters on target creature, where X is the number of noncreature, nonland cards in your graveyard. It gains
/// flying until end of turn." X is counted as the spell resolves (CR 608.2h); nothing if the creature is no longer a legal target.
fn counters_and_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = noncreature_nonland_cards_in_graveyard(g, item.controller) as i32;
    g.add_counters(creature, CounterKind::PlusOne, x);
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Flying);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], counters_and_flying),
    rebound: true,
    ..oracle::FLAME_ON
};
