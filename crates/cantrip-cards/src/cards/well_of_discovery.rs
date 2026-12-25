use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, you_control_no_untapped_lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::draw_a_card,
        "At the beginning of your end step, if you control no untapped lands, draw a card.",
    )
    .condition(you_control_no_untapped_lands)],
    ..oracle::WELL_OF_DISCOVERY
};
