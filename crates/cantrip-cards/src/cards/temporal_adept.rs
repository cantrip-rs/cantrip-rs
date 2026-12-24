use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}{U}{U}").and(TAP),
        effects::return_first_target_to_hand,
        "{U}{U}{U}, {T}: Return target permanent to its owner's hand.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::TEMPORAL_ADEPT
};
