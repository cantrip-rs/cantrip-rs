use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you discard one or more nonland cards for the first time each turn" (CR 603.2, 701.9a): a nonland card, and none
/// discarded by you before it this turn; an earlier land card doesn't count. The history ends just before the events of the time
/// being judged, so each card of the first such discard finds none.
fn you_discard_a_nonland_card_for_the_first_time_each_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_discard_a_nonland_card(q, me, event)?;
    let earlier = q.history().this_turn().iter().any(|r| triggers::you_discard_a_nonland_card(q, me, &r.event).is_some());
    (!earlier).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            |g, item| effects::may_discard_to_draw(g, item, 1),
            "Whenever Veronica attacks, you may discard a card. If you do, draw a card.",
        ),
        triggered(
            when_asked(EventMask::DISCARDED, you_discard_a_nonland_card_for_the_first_time_each_turn).for_the_first_time(),
            tokens::create_a_junk_token,
            "Whenever you discard one or more nonland cards for the first time each turn, create a Junk token.",
        )
        .once_per_batch(),
    ],
    ..oracle::VERONICA_DISSIDENT_SCRIBE
};

pub static EXTRA: &[&CardDef] = &[&tokens::JUNK];
