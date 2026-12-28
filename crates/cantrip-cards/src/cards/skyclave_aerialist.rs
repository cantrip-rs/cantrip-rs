use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_TRANSFORMS,
        |g, item| library::look_at_top_land_onto_battlefield_else_hand(g, item, false),
        "When this creature transforms into Skyclave Invader, look at the top card of your library. If it's a land card, you may put it onto the battlefield. If you don't put the card onto the battlefield, put it into your hand.",
    )],
    ..oracle::SKYCLAVE_INVADER
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}{G/P}"), effects::transform_self, "{4}{G/P}: Transform this creature. Activate only as a sorcery.").sorcery_speed()],
    back: Some(&BACK),
    ..oracle::SKYCLAVE_AERIALIST
};
