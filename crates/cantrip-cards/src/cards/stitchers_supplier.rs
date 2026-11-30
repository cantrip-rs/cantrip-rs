use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS_OR_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS_OR_DIES, effects::you_mill::<3>, "When this creature enters or dies, mill three cards.")],
    ..oracle::STITCHERS_SUPPLIER
};
