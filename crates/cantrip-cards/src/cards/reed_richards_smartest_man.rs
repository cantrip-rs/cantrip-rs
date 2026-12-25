use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_mechanics::replacements::instead_of_drawing;
use cantrip_oracle as oracle;

/// The draws of this turn that count for "the first time you would draw a card each turn except the first card you draw during
/// each of your draw steps": every draw this turn but the first in a draw step of the player's own (CR 121.6, 614.1a).
fn draws_this_turn_that_count(q: &dyn Query, player: PlayerId) -> usize {
    let first_in_a_draw_step = q.history().any(EventQuery::kind(EventMask::DREW).player(player).this_turn().in_turn_of(player).step(Step::Draw));
    history::drawn_this_turn(q, player) - usize::from(first_in_a_draw_step)
}

/// "The first time you would draw a card each turn except the first card you draw during each of your draw steps, you draw four
/// cards instead" (CR 121.6, 614.1a): one draw of the controller's, judged as it is about to be made, when it is not the
/// first card they draw in their draw step and no draw before it this turn counts.
fn first_draw_each_turn_except_first_in_draw_step(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(d)
        if d.player == asker.controller
            && !history::first_draw_in_own_draw_step(q, d.player)
            && draws_this_turn_that_count(q, d.player) == 0)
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
