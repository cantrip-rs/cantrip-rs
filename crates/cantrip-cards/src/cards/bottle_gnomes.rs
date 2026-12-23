use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::gain_life_amount::<3>, "Sacrifice this creature: You gain 3 life.")],
    ..oracle::BOTTLE_GNOMES
};
