use cantrip_api::*;
use cantrip_mechanics::{effects, modular, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each creature you control with modular" (CR 702.43a, 608.2h): the creatures that have it as this
/// resolves, Arcbound Overseer itself among them, all at once (CR 608.2, 101.4).
fn counter_on_each_creature_you_control_with_modular(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && modular::has_modular(g, id))
        .collect();
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(modular::enters::<6>),
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            counter_on_each_creature_you_control_with_modular,
            "At the beginning of your upkeep, put a +1/+1 counter on each creature you control with modular.",
        ),
        modular::TRIGGER,
    ],
    ..oracle::ARCBOUND_OVERSEER
};
