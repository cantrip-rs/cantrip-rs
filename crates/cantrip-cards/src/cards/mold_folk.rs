use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, targets::filters::another_creature_or_an_artifact)),
        effects::plus_one_counter_on_this,
        "Mold Harvest \u{2014} {1}, Sacrifice another creature or an artifact: Put a +1/+1 counter on this creature.",
    )],
    ..oracle::MOLD_FOLK
};
