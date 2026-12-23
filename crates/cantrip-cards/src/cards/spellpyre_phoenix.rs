use cantrip_api::*;
use cantrip_mechanics::{cycling, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Instant or sorcery card with a cycling ability from your graveyard" (CR 115.1, 702.29a, 702.29f).
fn instant_or_sorcery_card_with_cycling_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Instant, CardType::Sorcery])
        && t.object().is_some_and(|card| cycling::has_cycling(q, card))
}

/// "If you cycled two or more cards this turn" (CR 603.4, 702.29a): asked of the history as the end step begins and again as the
/// ability resolves. The cards this ability's controller cycled count, wherever Spellpyre Phoenix was then; one cycled twice is two.
fn you_cycled_two_or_more_cards_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history()
        .select(EventQuery::kind(EventMask::CYCLED).this_turn())
        .filter(|r| matches!(r.event, Event::Cycled { player, .. } if player == asker.controller))
        .count()
        >= 2
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::may_return_first_target_to_hand,
            "When this creature enters, you may return target instant or sorcery card with a cycling ability from your graveyard to your hand.",
        )
        .targets(&[target(instant_or_sorcery_card_with_cycling_in_your_graveyard)]),
        triggered(
            triggers::EACH_END_STEP,
            effects::return_this_to_hand,
            "At the beginning of each end step, if you cycled two or more cards this turn, return this card from your graveyard to your hand.",
        )
        .functions_in(IN_A_GRAVEYARD)
        .condition(you_cycled_two_or_more_cards_this_turn),
    ],
    ..oracle::SPELLPYRE_PHOENIX
};
