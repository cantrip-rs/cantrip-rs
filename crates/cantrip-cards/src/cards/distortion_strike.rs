use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+0 until end of turn and can't be blocked this turn."
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_cant_be_blocked_this_turn::<1, 0>),
    rebound: true,
    ..oracle::DISTORTION_STRIKE
};
