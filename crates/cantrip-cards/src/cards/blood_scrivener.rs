use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If you would draw a card while you have no cards in hand" (CR 614.1a, 121.2): each card drawn is asked about on its own, so of two
/// drawn with an empty hand only the first is replaced (the ruling).
fn you_would_draw_with_no_cards_in_hand(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    replacements::you_would_draw_a_card(q, asker, proposal) && q.state().zone(Zone::hand(asker.controller)).is_empty()
}

/// "... instead you draw two cards and you lose 1 life" (CR 614.6, 121.6): the first of the two meets a second Blood Scrivener, not this
/// one again (CR 614.5).
fn draw_two_and_lose_one_life(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    g.draw(asker.controller, 2);
    g.lose_life(asker.controller, 1);
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Draw,
        you_would_draw_with_no_cards_in_hand,
        replacements::instead_of_drawing,
        "you draw two cards and you lose 1 life instead",
    )
    .then(draw_two_and_lose_one_life)],
    ..oracle::BLOOD_SCRIVENER
};
