use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on each creature" (CR 122.1, 101.4): every creature on the battlefield as it resolves, this one
/// among them, whoever controls it, all at once.
fn shrink_each_creature(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    effects::counters_on_each(g, &creatures, CounterKind::MinusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_UPKEEP, shrink_each_creature, "At the beginning of your upkeep, put a -1/-1 counter on each creature.")],
    ..oracle::HARBINGER_OF_NIGHT
};
