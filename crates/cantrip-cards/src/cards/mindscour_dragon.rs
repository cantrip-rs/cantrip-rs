use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to an opponent, target player mills four cards." (CR 510.2, 603.2, 608.2b, 701.17a):
/// the damage must be to an opponent; the target is chosen as the trigger goes on the stack, any player may be it, and nothing
/// happens if that player is no longer a legal target as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::deals_combat_damage_to_an_opponent),
        effects::target_player_mills::<4>,
        "Whenever this creature deals combat damage to an opponent, target player mills four cards.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::MINDSCOUR_DRAGON
};
