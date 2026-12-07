use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        effects::may_draw_a_card,
        "Landfall \u{2014} Whenever a land you control enters, you may draw a card.",
    )],
    // "You may play an additional land on each of your turns" (CR 305.2).
    play_rules: &[PlayRule::ExtraLandPlays(1)],
    ..oracle::AESI_TYRANT_OF_GYRE_STRAIT
};
