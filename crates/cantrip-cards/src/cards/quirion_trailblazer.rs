use cantrip_api::*;
use cantrip_mechanics::lands::may_fetch_basic;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            |g, item| may_fetch_basic(g, item.controller, item.object, true),
            "When this creature enters, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.",
        ),
    ],
    ..oracle::QUIRION_TRAILBLAZER
};
