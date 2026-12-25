use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        |g, item| effects::draw(g, item, 3),
        "When this enchantment is put into a graveyard from the battlefield, draw three cards.",
    )],
    ..oracle::HATCHING_PLANS
};
