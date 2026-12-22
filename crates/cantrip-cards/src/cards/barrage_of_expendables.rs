use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{R}").and(sacrifice(1, cantrip_mechanics::targets::filters::creature)), effects::damage_first_target::<1>, "{R}, Sacrifice a creature: This enchantment deals 1 damage to any target.")
        .targets(&[cantrip_mechanics::targets::ANY])],
    ..oracle::BARRAGE_OF_EXPENDABLES
};
