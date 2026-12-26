use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_hand, delayed, effects, targets};
use cantrip_oracle as oracle;

/// "Each nontoken creature you control that wasn't cast from your hand enters ..." (CR 614.1c, 614.12): a card about to enter under
/// this permanent's controller that is a creature as it would exist there, unless it is a spell resolving that was cast from that
/// player's own hand (`cast_from_your_hand`). One put onto the battlefield from a hand was not cast at all.
fn nontoken_creature_not_cast_from_your_hand(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.controller == asker.controller
            && !q.obj(z.object).token
            && q.chars(z.object).is(CardType::Creature)
            && !cast_from_your_hand(q, z.object, z.controller))
}

/// "... with two additional +1/+1 counters on it" (CR 122.6).
fn enters_with_two_more(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += 2;
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        nontoken_creature_not_cast_from_your_hand,
        enters_with_two_more,
        "Each nontoken creature you control that wasn't cast from your hand enters with two additional +1/+1 counters on it.",
    )],
    abilities: &[
        ability(
            loyalty(1),
            delayed::exile_target_then_return_at_next_end_step_0,
            "+1: Exile up to one other target permanent you control. At the beginning of the next end step, return that card to the battlefield under its owner's control.",
        )
        .targets(&[targets::UP_TO_ONE_ANOTHER_PERMANENT_YOU_CONTROL]),
        ability(
            loyalty(-2),
            effects::return_each_target_to_hand,
            "\u{2212}2: For each opponent, return up to one target nonland permanent that player controls to its owner's hand.",
        )
        .targets(&[targets::UP_TO_ONE_NONLAND_PERMANENT_OF_EACH_OPPONENT.labelled("Nonland permanent {player} controls to return to its owner's hand")]),
    ],
    delayed: &[delayed_trigger(
        delayed::return_subject_to_battlefield,
        "At the beginning of the next end step, return that card to the battlefield under its owner's control.",
    )],
    ..oracle::VENSER_VISIONARY_TRAVELER
};
