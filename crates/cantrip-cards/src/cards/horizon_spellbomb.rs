use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}, {T}").and(SACRIFICE_THIS),
            |g, item| lands::search_basic_land_to_hand(g, item.controller, item.object),
            "{2}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.",
        ),
        triggered(
            triggers::THIS_DIES,
            |g, item| effects::may_pay_to_draw(g, item, cost("{G}")),
            "When this artifact is put into a graveyard from the battlefield, you may pay {G}. If you do, draw a card.",
        ),
    ],
    ..oracle::HORIZON_SPELLBOMB
};
