use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(TAP),
        |g, item| hand::reveal_any_number_of_color_and_target_creature_gets(g, item, Color::Black, -1),
        "{2}{B}, {T}: Reveal any number of black cards in your hand. Target creature gets -X/-X until end of turn, where X is the number of cards revealed this way.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::NIGHTSHADE_SEER
};
