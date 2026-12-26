use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        |g, item| effects::gain_life(g, item, 1),
        "Landfall \u{2014} Whenever a land you control enters, you gain 1 life.",
    )],
    ..oracle::JADDI_OFFSHOOT
};
