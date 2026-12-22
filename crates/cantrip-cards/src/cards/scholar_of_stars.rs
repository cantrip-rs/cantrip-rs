use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{artifacts_you_control, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this creature enters, if you control an artifact, draw a card.")
        .condition(|q, asker| artifacts_you_control(q, asker.controller) >= 1)],
    ..oracle::SCHOLAR_OF_STARS
};
