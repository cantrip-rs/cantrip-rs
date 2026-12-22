use cantrip_api::*;
use cantrip_mechanics::echo;
use cantrip_mechanics::lands::may_fetch_basic;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{2}{G}"), "Echo {2}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(
            THIS_ENTERS,
            |g, item| may_fetch_basic(g, item.controller, item.object, true),
            "When this creature enters, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.",
        ),
    ],
    ..oracle::YAVIMAYA_GRANGER
};
