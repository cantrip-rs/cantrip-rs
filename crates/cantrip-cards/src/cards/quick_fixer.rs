use cantrip_api::*;
use cantrip_mechanics::{attractions, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        attractions::open_an_attraction,
        "Whenever this creature deals combat damage to a player, open an Attraction.",
    )],
    ..oracle::QUICK_FIXER
};
