use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::{THIS_ATTACKS, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, put a +1/+1 counter on each attacking creature with a +1/+1 counter on it" (CR 508.1m, 122.1):
/// the creatures attacking and carrying a +1/+1 counter as this resolves, whichever player controls them, all at once.
fn plus_one_counter_on_each_attacking_creature_with_one(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    let attackers: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| g.is_attacking(id) && g.obj(id).counters(CounterKind::PlusOne) > 0)
        .collect();
    effects::counters_on_each(g, &attackers, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::plus_one_counter_on_target, "When this creature enters, put a +1/+1 counter on target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        triggered(
            THIS_ATTACKS,
            plus_one_counter_on_each_attacking_creature_with_one,
            "Whenever this creature attacks, put a +1/+1 counter on each attacking creature with a +1/+1 counter on it.",
        ),
    ],
    ..oracle::ORAN_RIEF_OOZE
};
