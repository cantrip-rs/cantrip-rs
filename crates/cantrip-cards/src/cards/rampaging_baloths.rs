use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::LANDFALL};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_4_4];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        tokens::create_a_4_4_beast,
        "Landfall \u{2014} Whenever a land you control enters, create a 4/4 green Beast creature token.",
    )],
    ..oracle::RAMPAGING_BALOTHS
};
