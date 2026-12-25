use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "When this creature dies, draw two cards." (CR 700.4, 603.10a)
    abilities: &[triggered(THIS_DIES, |g, item| effects::draw(g, item, 2), "When this creature dies, draw two cards.")],
    ..oracle::YOUTHFUL_SCHOLAR
};
