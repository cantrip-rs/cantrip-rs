use cantrip_api::*;
use cantrip_mechanics::{exploit, library};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            |g, item| library::look_at_top_take_one_rest_to_graveyard(g, item.controller, item.object, 4),
            "When this creature exploits a creature, look at the top four cards of your library. Put one of them into your hand and the rest into your graveyard.",
        ),
    ],
    ..oracle::GURMAG_DROWNER
};
