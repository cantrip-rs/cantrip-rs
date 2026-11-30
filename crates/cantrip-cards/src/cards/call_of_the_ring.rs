use cantrip_api::*;
use cantrip_mechanics::{effects, the_ring, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, the_ring::the_ring_tempts_you, "At the beginning of your upkeep, the Ring tempts you."),
        // "You may pay 2 life. If you do, draw a card." Only a player with the life is asked (CR 119.4).
        triggered(
            the_ring::YOU_CHOOSE_A_RING_BEARER,
            |g, item| effects::may_pay_to_draw(g, item, life(2)),
            "Whenever you choose a creature as your Ring-bearer, you may pay 2 life. If you do, draw a card.",
        ),
    ],
    ..oracle::CALL_OF_THE_RING
};
