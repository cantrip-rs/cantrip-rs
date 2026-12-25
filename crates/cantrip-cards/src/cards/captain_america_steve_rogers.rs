use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on another target creature you control. That creature gains indestructible until end of turn": the
/// counter and the keyword both go to the one target, and nothing happens if it is no longer legal as this resolves.
fn plus_one_counter_and_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 1);
    g.end_sentence();
    effects::gain_indestructible_until_end_of_turn(g, item.object, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        plus_one_counter_and_indestructible,
        "Whenever Captain America attacks, put a +1/+1 counter on another target creature you control. That creature gains indestructible until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::CAPTAIN_AMERICA_STEVE_ROGERS
};
