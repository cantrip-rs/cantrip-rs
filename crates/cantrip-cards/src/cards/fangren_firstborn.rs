use cantrip_api::*;
use cantrip_mechanics::effects::{self, counters_on_each};
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, put a +1/+1 counter on each attacking creature" (CR 508.1m, 122.1): every creature attacking
/// as this resolves, whichever player controls it, this one among them, all the counters put at once.
fn plus_one_counter_on_each_attacking_creature(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    let attackers: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.is_attacking(id)).collect();
    counters_on_each(g, &attackers, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        plus_one_counter_on_each_attacking_creature,
        "Whenever this creature attacks, put a +1/+1 counter on each attacking creature.",
    )],
    ..oracle::FANGREN_FIRSTBORN
};
