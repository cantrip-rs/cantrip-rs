use cantrip_api::*;
use cantrip_mechanics::{effects::gain_indestructible_until_end_of_turn, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control. It gains indestructible until end of turn." (CR 122.1a, 702.12b, 608.2b).
fn counter_and_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_counters(creature, CounterKind::PlusOne, 1);
        gain_indestructible_until_end_of_turn(g, item.object, creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_GAIN_LIFE,
        counter_and_indestructible,
        "Whenever you gain life, put a +1/+1 counter on target creature you control. It gains indestructible until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::SPIDER_MAN_PETER_PARKER
};
