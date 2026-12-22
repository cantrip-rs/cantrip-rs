use cantrip_api::*;
use cantrip_mechanics::{choose, escape};
use cantrip_oracle as oracle;

/// What it escapes with, in the order offered (`labels`).
const COUNTERS: [CounterKind; 2] = [CounterKind::PlusOne, CounterKind::Flying];

/// "This creature escapes with your choice of a +1/+1 counter or a flying counter on it" (CR 702.138c, 614.12a): chosen by its
/// controller as it enters (the ruling), and only if it escaped.
fn escapes_with_your_choice_of_counter(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    if escape::escaped(g, entering.object) {
        let card = g.card_id(&CARD);
        let chosen = choose::one_of(g, entering.controller, entering.object, vec![Label::Card(card, 0), Label::Card(card, 1)])?;
        entering.counters[COUNTERS[chosen as usize] as usize] += 1;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["+1/+1 counter", "flying counter"],
    enters: Some(escapes_with_your_choice_of_counter),
    ways: &[escape::way(mana("{4}{B}"), 5, "Escape\u{2014}{4}{B}, Exile five other cards from your graveyard")],
    ..oracle::TIZERUS_CHARGER
};
