use cantrip_api::*;
use cantrip_mechanics::{greatest_power, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        |g, item| greatest_power::draw_if_you_control_a_greatest_power_creature(g, item, 1),
        "At the beginning of your upkeep, draw a card if you control the creature with the greatest power or tied for the greatest power.",
    )],
    ..oracle::TRIUMPH_OF_FEROCITY
};
