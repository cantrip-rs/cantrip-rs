use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{PROWESS, THIS_DIES}};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Prowess (CR 702.108a). "When this creature dies, draw a card." (CR 700.4, 603.10a)
    abilities: &[PROWESS, triggered(THIS_DIES, |g, item| effects::draw(g, item, 1), "When this creature dies, draw a card.")],
    ..oracle::JESKAI_SAGE
};
