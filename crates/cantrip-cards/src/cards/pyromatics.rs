use cantrip_api::*;
use cantrip_mechanics::{effects, replicate, targets};
use cantrip_oracle as oracle;

/// "Pyromatics deals 1 damage to any target." (CR 120.3), replicated for {1}{R} each time it is paid (CR 702.56a, 707.10c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<1>),
    kicker: multikicker(mana("{1}{R}")),
    abilities: &[replicate::trigger("Replicate {1}{R} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)")],
    ..oracle::PYROMATICS
};
