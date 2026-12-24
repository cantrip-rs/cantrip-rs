use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        |g, item| effects::draw(g, item, 2),
        "Whenever this creature attacks, draw two cards.",
    )],
    ..oracle::TWO_HEADED_HELLKITE
};
