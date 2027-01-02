use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, select};
use cantrip_oracle as oracle;

/// "Discard three cards with different names" (CR 701.9, 201.2b, 118.3): the three are judged together, and no quality of any one of them
/// is asked.
const DISCARD_THREE_WITH_DIFFERENT_NAMES: Cost = Cost {
    parts: pay::PayParts::of(pay::PayPart { together: Some(&select::DIFFERENT_NAMES), ..pay::PayPart::new(&pay::chosen::DISCARD, 3) }),
    ..Cost::NONE
};

/// "... instead put five +1/+1 counters on Ormos" (CR 614.1a, 122.6).
fn put_five_counters_on_this(_: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    vec![Together::PutCounters { on: asker.source, kind: CounterKind::PlusOne, count: 5 }]
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Draw,
        replacements::you_would_draw_from_nothing,
        replacements::instead_of_drawing,
        "If you would draw a card while your library has no cards in it, instead put five +1/+1 counters on Ormos.",
    )
    .then(put_five_counters_on_this)],
    abilities: &[ability(
        cost("{1}{U}{U}").and(DISCARD_THREE_WITH_DIFFERENT_NAMES),
        |g, item| effects::draw(g, item, 5),
        "{1}{U}{U}, Discard three cards with different names: Draw five cards.",
    )],
    ..oracle::ORMOS_ARCHIVE_KEEPER
};
