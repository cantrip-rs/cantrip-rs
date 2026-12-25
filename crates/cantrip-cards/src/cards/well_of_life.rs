use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, you_control_no_untapped_lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::gain_life_amount::<2>,
        "At the beginning of your end step, if you control no untapped lands, you gain 2 life.",
    )
    .condition(you_control_no_untapped_lands)],
    ..oracle::WELL_OF_LIFE
};
