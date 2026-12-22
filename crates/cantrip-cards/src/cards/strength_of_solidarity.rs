use cantrip_api::*;
use cantrip_mechanics::{effects, party, targets};
use cantrip_oracle as oracle;

/// "Choose target creature you control. Put a +1/+1 counter on it for each creature in your party" (CR 700.8a, CR 122.1): the
/// party is counted as the spell resolves. An illegal target leaves the spell with nothing to do (CR 608.2b).
fn counters_for_each_in_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = party::size(g, item.controller) as i32;
    effects::counters_on_each(g, &[creature], CounterKind::PlusOne, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], counters_for_each_in_party),
    ..oracle::STRENGTH_OF_SOLIDARITY
};
