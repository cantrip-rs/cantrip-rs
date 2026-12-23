use cantrip_api::*;
use cantrip_mechanics::{players, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        players::any_opponent_may_take_damage_to_sacrifice_this::<5>,
        "When this creature enters, any opponent may have it deal 5 damage to them. If a player does, sacrifice this creature.",
    )],
    ..oracle::LONGHORN_FIREBEAST
};
