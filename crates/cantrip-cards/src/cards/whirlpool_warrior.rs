use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::shuffle_your_hand_into_library_then_draw_that_many,
            "When this creature enters, shuffle the cards from your hand into your library, then draw that many cards.",
        ),
        ability(
            cost("{R}").and(SACRIFICE_THIS),
            effects::each_player_shuffles_hand_into_library_then_draws,
            "{R}, Sacrifice this creature: Each player shuffles the cards from their hand into their library, then draws that many cards.",
        ),
    ],
    ..oracle::WHIRLPOOL_WARRIOR
};
