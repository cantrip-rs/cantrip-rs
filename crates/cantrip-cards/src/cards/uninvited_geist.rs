use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature deals combat damage to a player, transform it" (CR 510.2, 603.2, 701.27): the trigger is judged on
/// damage to a player only, so damage to a creature does not transform it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::transform_self,
        "When this creature deals combat damage to a player, transform it.",
    )],
    ..oracle::UNINVITED_GEIST
};
