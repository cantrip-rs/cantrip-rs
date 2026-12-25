use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::loot,
        "Whenever this creature enters or deals combat damage to a player, draw a card, then discard a card.",
    )],
    ..oracle::TOMEBOUND_LICH
};
