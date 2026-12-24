use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Share Intelligence — Whenever Sergeant John Benton deals combat damage to a player, you and that player each draw that many
/// cards" (CR 510.2, 121.1): the same ability as Diviner Spirit's, with the player the damage was dealt to as the subject.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::you_and_that_player_each_draw_that_many,
        "Share Intelligence — Whenever Sergeant John Benton deals combat damage to a player, you and that player each draw that many cards.",
    )
    .damage_amount()],
    ..oracle::SERGEANT_JOHN_BENTON
};
