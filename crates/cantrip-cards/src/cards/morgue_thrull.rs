use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::you_mill::<3>, "Sacrifice this creature: Mill three cards.")],
    ..oracle::MORGUE_THRULL
};
