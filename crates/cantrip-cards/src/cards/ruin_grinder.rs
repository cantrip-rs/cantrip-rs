use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, typecycling};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_DIES,
            effects::each_player_may_discard_hand_and_draw_seven,
            "When this creature dies, each player may discard their hand and draw seven cards.",
        ),
        typecycling::ability(
            Subtype::Mountain,
            mana("{2}"),
            "Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it, put it into your hand, then shuffle.)",
        ),
    ],
    ..oracle::RUIN_GRINDER
};
