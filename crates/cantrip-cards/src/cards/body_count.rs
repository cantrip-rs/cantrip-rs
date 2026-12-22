use cantrip_api::*;
use cantrip_mechanics::{effects, spectacle};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::draw_for_each_of_your_creatures_that_died),
    ways: &[spectacle::way(mana("{B}"), "Spectacle {B}")],
    ..oracle::BODY_COUNT
};
