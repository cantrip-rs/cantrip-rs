use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::gain_one_life, "{T}: You gain 1 life.")],
    ..oracle::MARBLE_CHALICE
};
