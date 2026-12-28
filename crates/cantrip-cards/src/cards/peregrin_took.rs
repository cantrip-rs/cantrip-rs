use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::replacements::{plus_a_food, tokens_under_your_control};
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::tokens::FOOD;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(3, filters::food),
        |g, item| effects::draw(g, item, 1),
        "Sacrifice three Foods: Draw a card.",
    )],
    // "If one or more tokens would be created under your control": whose they would be, not who makes them, and tokens of
    // every kind, not only Food (rulings 2023-06-16).
    replacements: &[plus_tokens(
        tokens_under_your_control,
        plus_a_food,
        "creates those tokens plus an additional Food token instead",
    )],
    ..oracle::PEREGRIN_TOOK
};

pub static EXTRA: &[&CardDef] = &[&FOOD];
