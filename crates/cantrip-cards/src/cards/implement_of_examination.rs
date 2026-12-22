use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{U}, Sacrifice this artifact: Draw a card."),
        triggered(THIS_DIES, |g, item| effects::draw(g, item, 1), "When this artifact is put into a graveyard from the battlefield, draw a card."),
    ],
    ..oracle::IMPLEMENT_OF_EXAMINATION
};
