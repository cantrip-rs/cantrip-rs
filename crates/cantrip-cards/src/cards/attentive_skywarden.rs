use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_BATTLE_EVENT};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_BATTLE_EVENT,
        tokens::transform_target_incubator,
        "Whenever this creature deals combat damage to a player or battle, transform up to one target Incubator token you control.",
    )
    .targets(&[tokens::INCUBATOR_YOU_CONTROL.optional()])],
    ..oracle::ATTENTIVE_SKYWARDEN
};
