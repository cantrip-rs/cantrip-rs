use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        effects::that_player_discards_a_card,
        "Whenever this creature deals combat damage to a player, that player discards a card.",
    )],
    ..oracle::BLAZING_SPECTER
};
