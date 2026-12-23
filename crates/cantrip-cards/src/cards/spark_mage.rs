use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You may have this creature deal 1 damage to target creature that player controls." The choice is made as the ability resolves
/// (CR 608.2d); declining deals nothing, and the target was chosen when the trigger went on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::may_have_this_deal_n_damage_to_target::<1>,
        "Whenever this creature deals combat damage to a player, you may have this creature deal 1 damage to target creature that player controls.",
    )
    .targets(&[target(targets::creature_that_player_controls)])],
    ..oracle::SPARK_MAGE
};
