use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(sacrifice(1, targets::filters::any)), effects::gain_one_life, "{1}, Sacrifice a permanent: You gain 1 life.")],
    ..oracle::CLAWS_OF_GIX
};
