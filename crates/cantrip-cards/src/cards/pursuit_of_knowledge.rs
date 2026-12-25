use cantrip_api::*;
use cantrip_mechanics::replacements::{instead_of_drawing, you_would_draw_a_card};
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

static ASK: Question = Question::new(
    "Study",
    "put a study counter on {source} instead of drawing a card?",
    "If you don't, the draw goes on as it was.",
    "Put a counter",
    "Draw",
);

/// "If you would draw a card, you may put a study counter on this enchantment instead" (CR 614.1a, 614.6, 121.6): the draw is
/// replaced when the controller answers yes, and the counter goes on this enchantment in its place; a declined draw goes on.
fn put_a_study_counter(_: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    vec![Together::PutCounters { on: asker.source, kind: CounterKind::Study, count: 1 }]
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Draw,
        you_would_draw_a_card,
        instead_of_drawing,
        "If you would draw a card, you may put a study counter on this enchantment instead.",
    )
    .then(put_a_study_counter)
    .optional(&ASK)],
    abilities: &[ability(
        remove_counters(CounterKind::Study, 3).and(SACRIFICE_THIS),
        |g, item| effects::draw(g, item, 7),
        "Remove three study counters from this enchantment, Sacrifice this enchantment: Draw seven cards.",
    )],
    ..oracle::PURSUIT_OF_KNOWLEDGE
};
