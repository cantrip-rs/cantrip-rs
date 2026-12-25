use cantrip_api::*;
use cantrip_mechanics::{effects, modular, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each other artifact creature you control" (CR 122.1a): the ones its controller controls as it
/// resolves, together.
fn counter_on_each_other_artifact_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Artifact) && g.chars(id).is(CardType::Creature))
        .collect();
    effects::counters_on_each(g, &others, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(modular::enters::<2>),
    abilities: &[
        triggered(
            THIS_ENTERS,
            counter_on_each_other_artifact_creature,
            "When this creature enters, put a +1/+1 counter on each other artifact creature you control.",
        ),
        modular::TRIGGER,
    ],
    ..oracle::ARCBOUND_SHIKARI
};
