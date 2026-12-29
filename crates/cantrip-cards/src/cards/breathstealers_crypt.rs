use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

static PAY_THREE: Question = Question::new("PayLife", "pay {cost} so that you don't discard {subject}?", "", "Pay {cost}", "Discard it");

fn a_player_would_draw(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(_))
}

/// "... instead they draw a card and reveal it. If it's a creature card, that player discards it unless they pay 3 life" (CR 614.6,
/// 701.20a, 118.12a): of the card this draw put into their hand; a draw another effect replaced drew none here (CR 121.6c).
fn draw_reveal_and_pay_or_discard(g: &mut dyn Game, asker: &Asker, player: PlayerId) -> Result<(), Suspend> {
    let drawn = g.draw_with_receipt(player, 1);
    let Some(&card) = drawn.first() else { return Ok(()) };
    g.reveal(player, &[card]);
    g.end_sentence();
    if g.chars(card).is(CardType::Creature) && !g.may_pay(Asker { controller: player, ..*asker }, card, life(3), &PAY_THREE)? {
        g.discard(card);
    }
    Ok(())
}

fn they_draw_it_revealed(g: &mut dyn Game, asker: &Asker, replaced: &[Replaced]) -> Vec<Together> {
    for r in replaced {
        if let Proposal::Draw(d) = r.before {
            let _ = draw_reveal_and_pay_or_discard(g, asker, d.player);
        }
    }
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Draw,
        a_player_would_draw,
        replacements::instead_of_drawing,
        "draws a card and reveals it, and discards a creature card unless they pay 3 life, instead",
    )
    .then(they_draw_it_revealed)],
    ..oracle::BREATHSTEALERS_CRYPT
};
