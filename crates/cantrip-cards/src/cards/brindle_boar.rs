use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::gain_life_amount::<4>, "Sacrifice this creature: You gain 4 life.")],
    ..oracle::BRINDLE_BOAR
};
