use cantrip_api::*;
use cantrip_mechanics::{effects, party, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, put a +1/+1 counter on it for each creature in your party" (CR 700.8a, CR 122.1): the party is
/// counted as the trigger resolves, and the counters go on this creature.
fn counters_for_each_in_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = party::size(g, item.controller) as i32;
    effects::counters_on_each(g, &[item.object], CounterKind::PlusOne, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        counters_for_each_in_party,
        "When this creature enters, put a +1/+1 counter on it for each creature in your party.",
    )],
    ..oracle::EMERIA_CAPTAIN
};
