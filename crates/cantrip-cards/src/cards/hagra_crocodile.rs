use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 604.1, 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[triggered(
        LANDFALL,
        effects::this_gets::<2, 2>,
        "Landfall \u{2014} Whenever a land you control enters, this creature gets +2/+2 until end of turn.",
    )],
    ..oracle::HAGRA_CROCODILE
};
