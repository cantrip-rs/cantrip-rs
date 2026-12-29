use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each creature you control. You gain 1 life for each creature you control." (CR 122.1, 119.3, 608.2c):
/// two instructions, the creatures counted as the second is carried out.
fn counters_then_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_each_creature_you_control(g, item)?;
    g.end_sentence();
    effects::gain_life_per_creature_you_control::<1>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], counters_then_life), ..oracle::PLEDGE_OF_UNITY };
