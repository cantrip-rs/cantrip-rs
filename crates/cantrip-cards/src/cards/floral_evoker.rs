use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers::LANDFALL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(LANDFALL, effects::plus_one_counter_on_this, "Landfall \u{2014} Whenever a land you control enters, put a +1/+1 counter on this creature."),
        ability(
            cost("{G}").and(discard(1, targets::filters::creature)),
            |g, item| lands::return_target_land_card_from_graveyard_tapped(g, item, 0),
            "{G}, Discard a creature card: Return target land card from your graveyard to the battlefield tapped.",
        )
        .targets(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::FLORAL_EVOKER
};
