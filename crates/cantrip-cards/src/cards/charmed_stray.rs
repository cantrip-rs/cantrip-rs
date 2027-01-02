use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each other creature you control named Charmed Stray" (CR 122.1, 201.2, 608.2h): the creatures of that
/// name its controller controls as it resolves, whatever this creature's own name is by then, but not itself.
fn plus_one_counter_on_each_other_creature_you_control_named_charmed_stray(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature) && g.chars(id).is_named("Charmed Stray"))
        .collect();
    effects::counters_on_each(g, &others, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        plus_one_counter_on_each_other_creature_you_control_named_charmed_stray,
        "When this creature enters, put a +1/+1 counter on each other creature you control named Charmed Stray.",
    )],
    ..oracle::CHARMED_STRAY
};
