use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Arc Lightning deals 3 damage divided as you choose among one, two, or three targets." (CR 120.3, 601.2d): the total is
/// fixed at 3 and the shares are announced as the spell is cast.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(1, 3)], effects::damage_divided_among_targets),
    divide: Some(Divide { total: 3, reads: None }),
    ..oracle::ARC_LIGHTNING
};
