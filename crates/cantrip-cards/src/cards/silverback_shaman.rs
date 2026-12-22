use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    abilities: &[
        triggered(THIS_DIES, |g, item| effects::draw(g, item, 1), "When this creature dies, draw a card."),
    ],
    ..oracle::SILVERBACK_SHAMAN
};
