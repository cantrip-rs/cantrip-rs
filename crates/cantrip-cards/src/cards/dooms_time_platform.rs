use cantrip_api::*;
use cantrip_mechanics::{suspend, targets, triggers};
use cantrip_oracle as oracle;

/// "Target nonland card from your graveyard" (CR 115.1).
fn nonland_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CARD_IN_YOUR_GRAVEYARD.filter)(q, asker, t) && matches!(t, Target::Object(id) if !q.chars(id).is(CardType::Land))
}

/// "Exile [it] with two time counters on it. If it doesn't have suspend, it gains suspend" (CR 702.62a, 122.1): it gains suspend only
/// if it did reach exile.
fn exile_it_with_two_time_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if let Some(card) = suspend::exile_with_time_counters(g, card, 2) {
        g.end_sentence();
        suspend::gains_suspend_if_it_lacks_it(g, item.object, card);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        exile_it_with_two_time_counters,
        "Whenever you attack, exile target nonland card from your graveyard with two time counters on it. If it doesn't have suspend, it gains suspend.",
    )
    .targets(&[target(nonland_card_in_your_graveyard)])],
    ..oracle::DOOMS_TIME_PLATFORM
};
