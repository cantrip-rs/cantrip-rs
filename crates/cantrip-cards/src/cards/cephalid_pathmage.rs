use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(SACRIFICE_THIS),
        effects::target_creature_cant_be_blocked_this_turn,
        "{T}, Sacrifice this creature: Target creature can't be blocked this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::CEPHALID_PATHMAGE
};
