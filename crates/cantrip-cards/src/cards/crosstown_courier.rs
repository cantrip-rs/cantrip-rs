use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, that player mills that many cards." (CR 510.2, 603.2, 701.17a):
/// the player damaged is the trigger's subject and the combat damage dealt is the number milled; a blocked Courier deals none to a
/// player and triggers nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::deals_combat_damage_to_player_subject),
        effects::that_player_mills_that_many,
        "Whenever this creature deals combat damage to a player, that player mills that many cards.",
    )],
    ..oracle::CROSSTOWN_COURIER
};
