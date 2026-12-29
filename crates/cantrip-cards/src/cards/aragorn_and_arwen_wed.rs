use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each other creature you control. You gain 1 life for each other creature you control." (CR 122.1a,
/// 119.3, 608.2c): two instructions in order, each asking the creatures as it is carried out, neither counting Aragorn and Arwen.
fn counters_then_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_each_other_creature_you_control(g, item)?;
    g.end_sentence();
    effects::gain_life_per_other_creature_you_control::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        counters_then_life,
        "Whenever Aragorn and Arwen enters or attacks, put a +1/+1 counter on each other creature you control. You gain 1 life for each other creature you control.",
    )],
    ..oracle::ARAGORN_AND_ARWEN_WED
};
