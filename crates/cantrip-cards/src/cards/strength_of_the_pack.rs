use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on each creature you control" (CR 122.1a, 608.2h): on the creatures its controller controls as it resolves.
fn two_counters_on_each_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], two_counters_on_each_creature_you_control),
    ..oracle::STRENGTH_OF_THE_PACK
};
