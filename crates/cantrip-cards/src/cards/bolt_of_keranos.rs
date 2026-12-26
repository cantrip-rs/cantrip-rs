use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Bolt of Keranos deals 3 damage to any target. Scry 1." (CR 120.3, 701.22a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target_then_scry::<3, 1>),
    ..oracle::BOLT_OF_KERANOS
};
