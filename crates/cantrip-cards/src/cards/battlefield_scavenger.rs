use cantrip_api::*;
use cantrip_mechanics::{effects, exert, triggers::YOU_EXERT_A_CREATURE};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exert::may_exert_as_it_attacks("You may exert this creature as it attacks."),
        triggered(
            YOU_EXERT_A_CREATURE,
            |g, item| effects::may_discard_to_draw(g, item, 1),
            "Whenever you exert a creature, you may discard a card. If you do, draw a card.",
        ),
    ],
    ..oracle::BATTLEFIELD_SCAVENGER
};
