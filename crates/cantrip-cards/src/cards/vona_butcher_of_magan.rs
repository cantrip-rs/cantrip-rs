use cantrip_api::*;
use cantrip_mechanics::{effects, targets, your_turn};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(Cost::pay_life(7)),
        effects::destroy_first_target,
        "{T}, Pay 7 life: Destroy target nonland permanent. Activate only during your turn.",
    )
    .targets(&[targets::NONLAND_PERMANENT])
    .condition(your_turn)],
    ..oracle::VONA_BUTCHER_OF_MAGAN
};
