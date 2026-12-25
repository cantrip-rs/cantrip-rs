use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, effects::all_creatures_get::<-1, -1>, "When this creature dies, all creatures get -1/-1 until end of turn.")],
    ..oracle::DEATHS_HEAD_BUZZARD
};
