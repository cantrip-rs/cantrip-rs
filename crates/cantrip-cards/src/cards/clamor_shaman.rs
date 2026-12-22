use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, target creature an opponent controls can't block this turn." (CR 509.1b, 611.2a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::first_target_cant_block_this_turn,
        "Whenever this creature attacks, target creature an opponent controls can't block this turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::CLAMOR_SHAMAN
};
