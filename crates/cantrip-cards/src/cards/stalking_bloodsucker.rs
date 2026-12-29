use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(discard_cards(1)),
        effects::this_gets::<2, 2>,
        "{1}{B}, Discard a card: This creature gets +2/+2 until end of turn.",
    )],
    ..oracle::STALKING_BLOODSUCKER
};
