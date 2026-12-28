use cantrip_api::*;
use cantrip_mechanics::{fight, replicate, targets};
use cantrip_oracle as oracle;

/// "Target creature you control deals damage equal to its power to target creature an opponent controls." (CR 120.3, 609.7,
/// 608.2b), replicated for {2} each time it is paid (CR 702.56a, 707.10c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_AN_OPPONENT_CONTROLS], fight::first_target_bites_second),
    kicker: multikicker(mana("{2}")),
    abilities: &[replicate::trigger("Replicate {2} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)")],
    ..oracle::SUPER_COMBO
};
