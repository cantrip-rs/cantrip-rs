use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{8}").and(TAP), effects::gain_life_amount::<10>, "{8}, {T}: You gain 10 life.")],
    ..oracle::TOWER_OF_EONS
};
