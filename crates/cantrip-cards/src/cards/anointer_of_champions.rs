use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Target attacking creature gets +1/+1 until end of turn." (CR 602.2, 115.1, 506.4, 611.2a): the tap is the cost, and the
/// target is any attacking creature, under anyone's control, when it is chosen.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_creature_gets::<1, 1>, "{T}: Target attacking creature gets +1/+1 until end of turn.")
        .targets(&[targets::ATTACKING_CREATURE])],
    ..oracle::ANOINTER_OF_CHAMPIONS
};
