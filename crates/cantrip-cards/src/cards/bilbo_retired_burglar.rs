use cantrip_api::*;
use cantrip_mechanics::{the_ring, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When Bilbo enters or leaves the battlefield, the Ring tempts you" (CR 603.6a, 603.10a, 701.54a): the leave-the-battlefield
        // look-back means Bilbo's controller is the one tempted when it dies, whatever is left on the battlefield.
        triggered(
            triggers::THIS_ENTERS_OR_LEAVES,
            the_ring::the_ring_tempts_you,
            "When Bilbo enters or leaves the battlefield, the Ring tempts you.",
        ),
        // "Whenever Bilbo deals combat damage to a player, create a Treasure token" (CR 510.2, 111.10a).
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            tokens::create_a_treasure,
            "Whenever Bilbo deals combat damage to a player, create a Treasure token.",
        ),
    ],
    ..oracle::BILBO_RETIRED_BURGLAR
};
