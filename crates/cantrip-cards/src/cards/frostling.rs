use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: It deals 1 damage to target creature." The sacrifice is the cost (CR 602.2, 701.21), so the creature
/// is gone before the ability resolves and the damage comes from it as it last was on the battlefield (CR 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::damage_first_target::<1>, "Sacrifice this creature: It deals 1 damage to target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::FROSTLING
};
