use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_mechanics::replacements::instead_of_drawing;
use cantrip_oracle as oracle;

/// Whether `player` would already have drawn a card this turn, other than the first card of each of their own draw steps: every
/// draw made, and every one that wasn't because it was replaced or the library was empty (CR 121.6, 614.6;
/// `Event::WouldHaveDrawn`), each judged as it was about to be made. A time passed up is gone for the turn (the ruling on the
/// same words, Esix, Fractal Bloom, 2021-04-16). A draw replaced before the first card of a draw step was drawn would have been
/// that card, and is excepted as it is.
fn would_have_drawn_before(q: &dyn Query, player: PlayerId) -> bool {
    let mut first_of_draw_step = false;
    q.history().this_turn().iter().any(|r| match r.event {
        Event::StepBegan { step } => {
            first_of_draw_step = step == Step::Draw && r.active == player;
            false
        }
        Event::Drew { player: p, .. } if p == player => !std::mem::take(&mut first_of_draw_step),
        Event::WouldHaveDrawn { player: p } if p == player => !first_of_draw_step,
        _ => false,
    })
}

/// "The first time you would draw a card each turn except the first card you draw during each of your draw steps, you draw four
/// cards instead" (CR 121.6, 614.1a): one draw of the controller's, judged as it is about to be made.
fn first_draw_each_turn_except_first_in_draw_step(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(d)
        if d.player == asker.controller
            && !history::first_draw_in_own_draw_step(q, d.player)
            && !would_have_drawn_before(q, d.player))
}

pub static CARD: CardDef = CardDef {
    // "You have no maximum hand size." (CR 402.2)
    play_rules: &[PlayRule::MaximumHandSize(None)],
    replacements: &[replacement(
        ReplacementKind::Draw,
        first_draw_each_turn_except_first_in_draw_step,
        instead_of_drawing,
        "draws four cards instead",
    )
    .draws(4)],
    ..oracle::REED_RICHARDS_SMARTEST_MAN
};
