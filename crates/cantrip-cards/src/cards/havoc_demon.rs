use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, effects::all_creatures_get::<-5, -5>, "When this creature dies, all creatures get -5/-5 until end of turn.")],
    ..oracle::HAVOC_DEMON
};
