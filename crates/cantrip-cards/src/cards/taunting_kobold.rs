use cantrip_api::*;
use cantrip_mechanics::{goad, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Goad target creature an opponent controls." (CR 701.15a, 603.3d): the shared `goad::goad_first_target`, the creature chosen as
/// the ability went on the stack, until that player's next turn.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        goad::goad_first_target,
        "Whenever this creature attacks, goad target creature an opponent controls. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::TAUNTING_KOBOLD
};
