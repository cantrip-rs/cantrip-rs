use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::draw_a_card_for_each_green_creature_you_control,
        "When this creature enters, draw a card for each green creature you control.",
    )],
    ..oracle::REGAL_FORCE
};
