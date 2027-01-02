use cantrip_api::*;
use cantrip_mechanics::{exile_and_return_target_0_under_your_control, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever Meneldor deals combat damage to a player, exile up to one target creature you own, then return it to the battlefield
/// under your control." (CR 603.2, 115.1, 400.7, 110.2a): any creature you own, whoever controls it. Flying is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        exile_and_return_target_0_under_your_control,
        "Whenever Meneldor deals combat damage to a player, exile up to one target creature you own, then return it to the battlefield under your control.",
    )
    .targets(&[up_to_one(targets::CREATURE_YOU_OWN.filter)])],
    ..oracle::MENELDOR_SWIFT_SAVIOR
};
