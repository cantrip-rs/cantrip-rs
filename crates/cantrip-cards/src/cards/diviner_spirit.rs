use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, you and that player each draw that many cards" (CR 510.2, 121.1):
/// the player the damage was dealt to is the trigger's subject and the damage its amount.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::you_and_that_player_each_draw_that_many,
        "Whenever this creature deals combat damage to a player, you and that player each draw that many cards.",
    )
    .damage_amount()],
    ..oracle::DIVINER_SPIRIT
};
