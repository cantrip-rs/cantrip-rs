use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Whenever an opponent draws a card except the first one they draw in each of their draw steps" (CR 603.2, 504.1): each card drawn is
/// one event, so the second card of a draw step counts, and so does any card drawn in another player's draw step.
fn an_opponent_draws_past_their_draw_steps_first(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Drew { player, .. } if *player != me.controller && !history::first_draw_in_own_draw_step(q, *player) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DREW, an_opponent_draws_past_their_draw_steps_first),
        effects::plus_one_counter_on_this,
        "Whenever an opponent draws a card except the first one they draw in each of their draw steps, put a +1/+1 counter on Leela.",
    )],
    ..oracle::LEELA_SEVATEEM_WARRIOR
};
