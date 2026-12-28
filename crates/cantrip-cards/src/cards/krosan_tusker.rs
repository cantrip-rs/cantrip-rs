use cantrip_api::*;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{2}{G}"), "Cycling {2}{G} ({2}{G}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            |g, item| lands::may_search_basic_land_to_hand(g, item.controller, item.object),
            "When you cycle this card, you may search your library for a basic land card, reveal that card, put it into your hand, then shuffle.",
        ),
    ],
    ..oracle::KROSAN_TUSKER
};
