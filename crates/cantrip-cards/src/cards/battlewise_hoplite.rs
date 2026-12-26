use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Heroic" (CR 603.2, 601.2c): "Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature,
/// then scry 1." The counter is put on the source; the scry follows it.
fn counter_on_this_creature_then_scry_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        counter_on_this_creature_then_scry_one,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature, then scry 1.",
    )],
    ..oracle::BATTLEWISE_HOPLITE
};
