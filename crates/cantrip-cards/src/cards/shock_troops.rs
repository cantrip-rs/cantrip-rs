use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: It deals 2 damage to any target" (CR 120.3, 602.2). Sacrificing is a cost, so the creature is gone
/// before the ability resolves and the damage comes from it as it last was on the battlefield.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::damage_first_target::<2>, "Sacrifice this creature: It deals 2 damage to any target.")
        .targets(&[targets::ANY])],
    ..oracle::SHOCK_TROOPS
};
