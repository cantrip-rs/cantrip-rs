use cantrip_api::*;
use cantrip_mechanics::{effects, melee, triggers};
use cantrip_oracle as oracle;

/// Melee (CR 702.121a), and "Whenever this creature deals combat damage to an opponent, it deals that much damage to each other
/// opponent" (CR 120.3, 608.2h): the same trigger Hydra Omnivore prints, the amount frozen as the trigger goes on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[
        melee::TRIGGER,
        triggered(
            when(EventMask::DAMAGE, triggers::deals_combat_damage_to_an_opponent),
            effects::this_deals_that_much_damage_to_each_other_opponent,
            "Whenever this creature deals combat damage to an opponent, it deals that much damage to each other opponent.",
        )
        .damage_amount(),
    ],
    ..oracle::GRENZOS_RUFFIANS
};
