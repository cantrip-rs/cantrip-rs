use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Leaf Arrow deals 3 damage to target creature with flying" (CR 120.3, 601.2c): the spell's one target must be a creature with
/// flying when it is cast and still be one as it resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_FLYING], effects::damage_first_target::<3>),
    ..oracle::LEAF_ARROW
};
