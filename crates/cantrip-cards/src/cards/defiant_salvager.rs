use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::filters::artifact_or_creature),
        effects::plus_one_counter_on_this,
        "Sacrifice an artifact or creature: Put a +1/+1 counter on this creature. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::DEFIANT_SALVAGER
};
