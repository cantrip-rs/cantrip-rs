use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{THIS_ENTERS, ward}};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<3>("ward {3}"),
        triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 3), "Architect of Deception \u{2014} When this creature enters, draw three cards."),
    ],
    ..oracle::LORD_OF_CHANGE
};
