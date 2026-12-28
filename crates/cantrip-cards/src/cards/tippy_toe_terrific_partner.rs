use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::history;
use cantrip_mechanics::replacements::{plus_one, tokens_under_your_control};
use cantrip_mechanics::tokens::FOOD;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_oracle as oracle;

/// "... instead create those tokens plus an additional Food token" (CR 614.1a): one Food more in the same event, however many
/// tokens, of however many kinds, it makes (`replacements::plus_one`). Having applied to the event, the effect does not apply to it
/// again, so the Food brings no other (CR 614.5).
fn plus_a_food(q: &dyn Query, me: &Asker, _: &TokenCreation) -> Vec<Plus> {
    vec![plus_one(q, me, &FOOD)]
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your end step, if you gained life this turn, draw a card" (CR 603.4): an intervening "if",
        // checked as the step begins and again as the ability resolves (`history::you_gained_life_this_turn`).
        triggered(YOUR_END_STEP, |g, item| effects::draw(g, item, 1), "At the beginning of your end step, if you gained life this turn, draw a card.")
            .condition(history::you_gained_life_this_turn),
    ],
    // "If you would create one or more tokens, instead create those tokens plus an additional Food token" (CR 111.2, 614.1a):
    // a token enters under the control of the player who creates it, so "you would create" is `tokens_under_your_control`, and the Food is
    // `plus_a_food`. Peregrin Took prints the same replacement with "under your control" in its text.
    replacements: &[plus_tokens(
        tokens_under_your_control,
        plus_a_food,
        "creates those tokens plus an additional Food token instead",
    )],
    ..oracle::TIPPY_TOE_TERRIFIC_PARTNER
};

pub static EXTRA: &[&CardDef] = &[&FOOD];
