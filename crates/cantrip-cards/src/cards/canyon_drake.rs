use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(discard_cards_at_random(1)),
        effects::this_gets::<2, 0>,
        "{1}, Discard a card at random: This creature gets +2/+0 until end of turn.",
    )],
    ..oracle::CANYON_DRAKE
};
