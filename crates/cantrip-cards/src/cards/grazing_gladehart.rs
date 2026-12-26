use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, you may gain 2 life." (CR 603.2, 119.3)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        effects::may_gain_life_amount::<2>,
        "Landfall \u{2014} Whenever a land you control enters, you may gain 2 life.",
    )],
    ..oracle::GRAZING_GLADEHART
};
