use cantrip_api::*;
use cantrip_mechanics::{triggers, vote};
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on this creature for each sprout vote. You gain 3 life for each harvest vote."
fn sprout_and_harvest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let [sprout, harvest] = vote::for_options::<2>(g, item, &CARD)?.map(|voters| voters.len() as i32);
    g.add_counters(item.object, CounterKind::PlusOne, 2 * sprout);
    g.gain_life(item.controller, 3 * harvest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        sprout_and_harvest,
        "Council's dilemma — When this creature enters, starting with you, each player votes for sprout or harvest. Put two +1/+1 counters on this creature for each sprout vote. You gain 3 life for each harvest vote.",
    )],
    labels: &["sprout", "harvest"],
    ..oracle::ORCHARD_ELEMENTAL
};
