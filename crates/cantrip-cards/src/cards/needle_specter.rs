use cantrip_api::*;
use cantrip_mechanics::{that_player_discards_that_many, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        that_player_discards_that_many,
        "Whenever this creature deals combat damage to a player, that player discards that many cards.",
    )
    .damage_amount()],
    ..oracle::NEEDLE_SPECTER
};
