use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets, time_travel::time_travel_times, top_of_library};
use cantrip_oracle as oracle;

fn artifact_the_slots_opponent_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id) && q.chars(id).is(CardType::Artifact))
}

/// "For each opponent, ... up to one target artifact that player controls" (CR 601.2c, 115.1d).
const UP_TO_ONE_ARTIFACT_OF_EACH_OPPONENT: TargetSpec =
    target(artifact_the_slots_opponent_controls).between(0, TargetSpec::EACH_OPPONENT).labelled("Artifact {player} controls to destroy");

/// "Exile the top five cards of your library. For each nonland card exiled this way, put a number of time counters on that card
/// equal to its mana value. If it doesn't have suspend, it gains suspend." (CR 202.3, 122.1, 702.62a): a card with mana value 0
/// gains suspend and has no counter, so it isn't suspended (the ruling).
fn exile_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut cards = g.exile_all(&top_of_library(g, item.controller, 5));
    cards.retain(|&card| g.obj(card).zone.is(ZoneKind::Exile) && !g.chars(card).is(CardType::Land));
    g.end_sentence();
    let counters: Vec<_> = cards.iter().map(|&card| (card, CounterKind::Time, g.mana_value(card) as i32)).collect();
    g.add_counters_together(&counters);
    g.end_sentence();
    instruction(g, |g| {
        for &card in &cards {
            suspend::gains_suspend_if_it_lacks_it(g, item.object, card);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            exile_five,
            "I \u{2014} Exile the top five cards of your library. For each nonland card exiled this way, put a number of time counters on that card equal to its mana value. If it doesn't have suspend, it gains suspend.",
        ),
        chapter(2, time_travel_times::<2>, "II \u{2014} Time travel, then time travel."),
        chapter(3, effects::destroy_each_target, "III \u{2014} For each opponent, destroy up to one target artifact that player controls.")
            .targets(&[UP_TO_ONE_ARTIFACT_OF_EACH_OPPONENT]),
    ],
    ..oracle::THE_PARTING_OF_THE_WAYS
};
