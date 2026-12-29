use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Up to two target creatures each get +2/+0 until end of turn." (CR 115.1, 611.2a, 608.2b): zero to two targets are chosen as the
/// spell is cast, and each one still legal as it resolves gets +2/+0 as one instruction.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effects::targets_get::<2, 0>),
    ..oracle::NAHIRIS_STONEBLADES
};
