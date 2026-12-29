use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Magic Missile deals 3 damage divided as you choose among one, two, or three targets." (CR 601.2d, 608.2b): the shares are fixed
/// as it is cast, and an illegal target's share is lost. "This spell can't be countered" is the content file's keyword.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(1, 3)], effects::damage_divided_among_targets),
    divide: Some(Divide { total: 3, reads: None }),
    ..oracle::MAGIC_MISSILE
};
