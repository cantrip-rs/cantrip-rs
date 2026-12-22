use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::draw_a_card_and_lose_1_life, "When this creature enters, you draw a card and you lose 1 life."),
        unearth::ability(mana("{2}{B}"), "Unearth {2}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::FIRST_SPHERE_GARGANTUA
};
