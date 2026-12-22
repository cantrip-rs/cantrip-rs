use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::each_player_discards_a_card,
        "Whenever this creature deals combat damage to a player, each player discards a card.",
    )],
    ..oracle::STRONGHOLD_RATS
};
