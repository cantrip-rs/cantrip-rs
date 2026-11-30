use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::replacements::tokens_under_your_control;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::tokens::FOOD;
use cantrip_oracle as oracle;

/// "... those tokens plus an additional Food token are created instead" (CR 614.1a): one Food more in the same event,
/// however many tokens, of however many kinds, it makes (`Plus::one`). The Food is created as they are, so what the
/// effect says of them - tapped, exiled at end of combat - says it of the Food too, but it has none of the abilities
/// they were created with (ruling 2023-06-16). Having applied to the event, the effect does not apply to it again, so the
/// Food brings no other (CR 614.5).
fn plus_a_food(q: &dyn Query, me: &Asker, _: &TokenCreation) -> Vec<Plus> {
    let food = q.card_id(&FOOD);
    vec![Plus::one(food, q.token_copy(food, me.source))]
}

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
