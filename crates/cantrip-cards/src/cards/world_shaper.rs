use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever this creature attacks, you may mill three cards." (CR 508.1m, 701.17a)
        triggered(triggers::THIS_ATTACKS, |g, item| effects::may_mill(g, item, 3), "Whenever this creature attacks, you may mill three cards."),
        // "When this creature dies, return all land cards from your graveyard to the battlefield tapped." (CR 700.4, 603.6c)
        triggered(
            triggers::THIS_DIES,
            |g, item| lands::return_all_land_cards_from_graveyard_tapped(g, item.controller),
            "When this creature dies, return all land cards from your graveyard to the battlefield tapped.",
        ),
    ],
    ..oracle::WORLD_SHAPER
};
