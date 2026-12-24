use cantrip_api::*;
use cantrip_mechanics::{earthbend, effects, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever Bumi attacks, put two +1/+1 counters on each land creature you control." (CR 122.1, 608.2): the land creatures its
/// controller controls as it resolves, all at once; a land that is not a creature (or another player's creature) gets none.
fn two_counters_on_each_land_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Land) && g.chars(id).is(CardType::Creature))
        .collect();
    effects::counters_on_each(g, &lands, CounterKind::PlusOne, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        earthbend::enters::<1>("When Bumi enters, earthbend 1."),
        triggered(
            THIS_ATTACKS,
            two_counters_on_each_land_creature_you_control,
            "Whenever Bumi attacks, put two +1/+1 counters on each land creature you control.",
        ),
    ],
    delayed: &[earthbend::RETURN],
    ..oracle::BUMI_ECLECTIC_EARTHBENDER
};
