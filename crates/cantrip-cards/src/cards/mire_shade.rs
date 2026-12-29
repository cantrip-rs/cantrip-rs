use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(Cost::sacrifice(1, filters::land_type::<{ lands::sub(Subtype::Swamp) }>)),
        effects::plus_one_counter_on_this,
        "{B}, Sacrifice a Swamp: Put a +1/+1 counter on this creature. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::MIRE_SHADE
};
