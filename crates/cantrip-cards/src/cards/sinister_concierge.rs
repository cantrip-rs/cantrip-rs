use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileSinisterConcierge",
    "exile Sinister Concierge with three time counters on it?",
    "The target creature, if any, is exiled with three time counters on it too, and each card exiled gains suspend",
    "Exile it",
    "Don't",
);

/// "You may exile it and put three time counters on it. If you do, exile up to one target creature and put three time counters on it.
/// Each card exiled this way that doesn't have suspend gains suspend." (CR 118.12, 702.62a): asked only while the card Sinister
/// Concierge became is still in the graveyard (CR 608.2d, 400.7e). A card that has suspend keeps its own, and a token is no card: it
/// ceases to exist in exile (CR 111.7).
fn exile_it_and_the_target_with_time_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let it = g.found_all_after_move(item.object);
    if it.is_empty() || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let mut exiled = suspend::exile_all_with_time_counters(g, &it, 3);
    g.end_sentence();
    if let Some(creature) = targets::object(g, item, 0) {
        exiled.extend(suspend::exile_all_with_time_counters(g, &[creature], 3));
    }
    g.end_sentence();
    instruction(g, |g| {
        for &card in &exiled {
            suspend::gains_suspend_if_it_lacks_it(g, item.object, card);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        exile_it_and_the_target_with_time_counters,
        "When this creature dies, you may exile it and put three time counters on it. If you do, exile up to one target creature and put three time counters on it. Each card exiled this way that doesn't have suspend gains suspend. (For each card with suspend, its owner removes a time counter from it at the beginning of their upkeep. When the last is removed, they may cast it without paying its mana cost. Those creature spells have haste.)",
    )
    .targets(&[targets::CREATURE.optional()])],
    ..oracle::SINISTER_CONCIERGE
};
