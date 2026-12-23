use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::{YOUR_END_STEP, you_control_two_or_more_tapped_creatures};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        effects::gain_life_amount::<2>,
        "At the beginning of your end step, if you control two or more tapped creatures, you gain 2 life.",
    )
    .condition(you_control_two_or_more_tapped_creatures)],
    ..oracle::FLIGHT_DECK_COORDINATOR
};
