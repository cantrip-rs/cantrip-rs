use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers};
use cantrip_oracle as oracle;

/// "This spell can't be countered" is the content JSON's keyword. "You have no maximum hand size" (CR 402.2, 514.1) is a play
/// rule for its controller alone. "Exile Nezahal. Return it to the battlefield tapped under its owner's control at the beginning
/// of the next end step" (CR 603.7): the discard is the cost, and the return is the delayed ability 0.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_noncreature_spell),
            effects::draw_a_card,
            "Whenever an opponent casts a noncreature spell, draw a card.",
        ),
        ability(
            discard_cards(3),
            delayed::exile_this_then_return_at_next_end_step_0,
            "Discard three cards: Exile Nezahal. Return it to the battlefield tapped under its owner's control at the beginning of the next end step.",
        ),
    ],
    delayed: &[delayed_trigger(delayed::return_exiled_tapped_to_battlefield, "Return it to the battlefield tapped under its owner's control.")],
    play_rules: &[PlayRule::MaximumHandSize(None)],
    ..oracle::NEZAHAL_PRIMAL_TIDE
};
