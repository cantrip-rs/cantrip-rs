use cantrip_api::*;
use cantrip_mechanics::{library, suspend, triggers};
use cantrip_oracle as oracle;

/// "Temporal Foresight \u{2014} When this creature enters, reveal cards from the top of your library until you reveal a nonland card with
/// mana value 3 or greater. Exile that card with three time counters on it. If it doesn't have suspend, it gains suspend. Put the rest of
/// the revealed cards on the bottom of your library in a random order" (CR 701.20, 702.62a).
fn temporal_foresight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (found, rest) = library::reveal_until(g, you, &|q: &dyn Query, card: ObjectId| !q.chars(card).is(CardType::Land) && q.mana_value(card) >= 3);
    if let Some(card) = found {
        if let Some(exiled) = suspend::exile_with_time_counters(g, card, 3) {
            g.end_sentence();
            suspend::gains_suspend_if_it_lacks_it(g, item.object, exiled);
        }
    }
    g.end_sentence();
    library::rest_to_bottom_in_random_order(g, you, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        temporal_foresight,
        "Temporal Foresight \u{2014} When this creature enters, reveal cards from the top of your library until you reveal a nonland card with mana value 3 or greater. Exile that card with three time counters on it. If it doesn't have suspend, it gains suspend. Put the rest of the revealed cards on the bottom of your library in a random order.",
    )],
    ..oracle::SIBYLLINE_SOOTHSAYER
};
