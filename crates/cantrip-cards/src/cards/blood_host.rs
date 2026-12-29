use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

/// "{1}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature and you gain 2 life" (CR 118.3, 701.21, 122.1a, 119.3):
/// the counter and the life gain are one effect, both done as the ability resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(sacrifice(1, filters::another_creature)),
        effects::plus_one_counter_on_this_and_gain_life::<2>,
        "{1}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature and you gain 2 life.",
    )],
    ..oracle::BLOOD_HOST
};
