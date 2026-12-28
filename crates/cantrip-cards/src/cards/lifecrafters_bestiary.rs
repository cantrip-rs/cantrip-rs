use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, scry 1" (CR 503.1a, 701.22a), and "Whenever you cast a creature spell, you may pay {G}. If
/// you do, draw a card." (CR 603.2, 608.2d, 118.12, 121.1): the payment is asked as the trigger resolves, for its controller.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::scry_one,
            "At the beginning of your upkeep, scry 1. (Look at the top card of your library. You may put that card on the bottom.)",
        ),
        triggered(
            triggers::CREATURE_SPELL_YOU_CAST,
            |g, item| effects::may_pay_to_draw(g, item, cost("{G}")),
            "Whenever you cast a creature spell, you may pay {G}. If you do, draw a card.",
        ),
    ],
    ..oracle::LIFECRAFTERS_BESTIARY
};
