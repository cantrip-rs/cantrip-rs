use cantrip_api::*;
use cantrip_mechanics::{counters, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        counters::give_target_another_of_each_kind,
        "Whenever this creature deals combat damage to a player, for each kind of counter on target permanent or player, give that permanent or player another counter of that kind.",
    )
    .targets(&[targets::PERMANENT_OR_PLAYER])],
    ..oracle::SKYSHIP_PLUNDERER
};
