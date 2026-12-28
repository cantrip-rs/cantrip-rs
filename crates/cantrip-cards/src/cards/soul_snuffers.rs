use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, put a -1/-1 counter on each creature." (CR 122.1a, 101.4): every creature as the ability resolves,
/// this one included (its ruling), the counters put at once.
fn a_minus_counter_on_each_creature(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    effects::counters_on_each(g, &creatures, CounterKind::MinusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, a_minus_counter_on_each_creature, "When this creature enters, put a -1/-1 counter on each creature.")],
    ..oracle::SOUL_SNUFFERS
};
