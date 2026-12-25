use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        |g, _| {
            effects::exile_all_creatures(g);
            Ok(())
        },
        "When this creature dies, exile all creatures.",
    )],
    ..oracle::FALSE_PROPHET
};
