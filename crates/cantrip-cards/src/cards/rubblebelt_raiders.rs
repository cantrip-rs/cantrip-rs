use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, put a +1/+1 counter on it for each attacking creature you control" (CR 508.1m, 122.1): the
/// creatures you control attacking as this resolves, this one among them, counted once.
fn plus_one_counter_for_each_attacking_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g.permanents_of(item.controller).into_iter().filter(|&id| g.is_attacking(id) && g.chars(id).is(CardType::Creature)).count() as i32;
    g.add_counters(item.object, CounterKind::PlusOne, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        plus_one_counter_for_each_attacking_creature_you_control,
        "Whenever this creature attacks, put a +1/+1 counter on it for each attacking creature you control.",
    )],
    ..oracle::RUBBLEBELT_RAIDERS
};
