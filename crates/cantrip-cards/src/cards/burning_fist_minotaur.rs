use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}").and(discard_cards(1)),
        effects::this_gets::<2, 0>,
        "{1}{R}, Discard a card: This creature gets +2/+0 until end of turn.",
    )],
    ..oracle::BURNING_FIST_MINOTAUR
};
