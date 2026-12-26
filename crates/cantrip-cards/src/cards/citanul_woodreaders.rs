use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{G}")),
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 2), "When this creature enters, if it was kicked, draw two cards.")
        .condition(kicker::was_kicked)],
    ..oracle::CITANUL_WOODREADERS
};
