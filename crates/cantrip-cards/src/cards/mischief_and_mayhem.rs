use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Up to two target creatures each get +4/+4 until end of turn." (CR 115.1, 611.2a, 608.2b): zero to two targets are chosen as the
/// spell is cast, and each one still legal as it resolves gets +4/+4 as one instruction.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effects::targets_get::<4, 4>),
    ..oracle::MISCHIEF_AND_MAYHEM
};
