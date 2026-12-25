use cantrip_api::*;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        lands::return_a_land,
        "Whenever this creature deals combat damage to a player, return a land you control to its owner's hand.",
    )],
    ..oracle::WAYWARD_GUIDE_BEAST
};
