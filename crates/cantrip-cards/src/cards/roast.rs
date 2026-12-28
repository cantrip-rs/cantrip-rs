use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Roast deals 5 damage to target creature without flying." (CR 120.3): the target is checked again as the spell resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITHOUT_FLYING], effects::damage_first_target::<5>),
    ..oracle::ROAST
};
