use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If an opponent would begin an extra turn, that player skips that turn instead." (CR 614.10, 500.7): a turn an effect
/// created, of an opponent of this enchantment's controller as it would begin. The turn never begins, and nothing is used up:
/// the next extra turn that opponent would begin is skipped too.
fn an_opponents_extra_turn(q: &dyn Query, asker: &Asker, turn: TurnBeginning) -> bool {
    turn.extra && q.state().opponents(asker.controller).any(|o| o == turn.player)
}

/// "Whenever an opponent attacks you with two or more creatures, draws their second card each turn, or casts their second
/// spell each turn" (CR 603.2, 508.3e, 121.2, 601.2i): one triggered ability with three trigger events, each of which
/// triggers it once, for each opponent (the rulings: three times in a turn when one opponent does all three).
fn an_opponent_attacks_draws_or_casts_a_second(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::an_opponent_attacks_you_with_two_or_more_creatures(q, me, event)
        .or_else(|| triggers::an_opponent_draws_their_second_card(q, me, event))
        .or_else(|| triggers::an_opponent_casts_their_second_spell(q, me, event))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(
            EventMask(EventMask::ATTACKERS_DECLARED.0 | EventMask::DREW.0 | EventMask::SPELL_CAST.0),
            an_opponent_attacks_draws_or_casts_a_second,
        ),
        |g, item| effects::draw(g, item, 1),
        "Whenever an opponent attacks you with two or more creatures, draws their second card each turn, or casts their second spell each turn, you draw a card.",
    )],
    turn_begin: &[TurnBeginRule { applies: an_opponents_extra_turn, on_skip: None, question: None, hint: "you skip this extra turn" }],
    ..oracle::TROUBLE_IN_PAIRS
};
