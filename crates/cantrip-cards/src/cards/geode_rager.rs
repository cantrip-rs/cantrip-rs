use cantrip_api::*;
use cantrip_mechanics::{goad, targets, triggers};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, goad each creature target player controls." (`goad::goad_each_creature_target_player_controls`)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        goad::goad_each_creature_target_player_controls,
        "Landfall — Whenever a land you control enters, goad each creature target player controls. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::GEODE_RAGER
};
