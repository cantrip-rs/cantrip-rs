use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{U}").and(sacrifice(1, targets::filters::any)),
        effects::return_first_target_to_hand,
        "{3}{U}, Sacrifice a permanent: Return target permanent to its owner's hand.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::DISPERSING_ORB
};
