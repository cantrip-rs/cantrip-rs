use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to an opponent, it deals that much damage to each other opponent" (CR 120.3,
/// 608.2h): the opponent hit is the subject and the amount is frozen as the trigger is put on the stack (`.damage_amount()`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::deals_combat_damage_to_an_opponent),
        effects::this_deals_that_much_damage_to_each_other_opponent,
        "Whenever this creature deals combat damage to an opponent, it deals that much damage to each other opponent.",
    )
    .damage_amount()],
    ..oracle::HYDRA_OMNIVORE
};
