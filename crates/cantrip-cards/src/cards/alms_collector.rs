use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "If an opponent would draw two or more cards" (CR 121.2a, 614.11): one instruction to draw that many, replaced before any of
/// its draws. Two instructions to draw one each are not it.
fn an_opponent_would_draw_two_or_more(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::DrawInstruction(d) if d.count >= 2 && q.state().opponents(asker.controller).any(|p| p == d.player))
}

/// "Instead ...": none of the cards of that instruction is drawn.
fn none_of_them(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::DrawInstruction(d) = proposal {
        d.count = 0;
    }
}

/// "... you and that player each draw a card" (CR 121.2c): "that player" is the one whose draws were replaced.
fn you_and_that_player_draw(g: &mut dyn Game, asker: &Asker, parts: &[Replaced]) -> Vec<Together> {
    for part in parts {
        if let Proposal::DrawInstruction(d) = part.before {
            effects::you_and_player_each_draw(g, asker.controller, d.player, 1);
        }
    }
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    // "If an opponent would draw two or more cards, instead you and that player each draw a card."
    replacements: &[replacement(ReplacementKind::DrawInstruction, an_opponent_would_draw_two_or_more, none_of_them, "you and that player each draw a card instead")
        .then(you_and_that_player_draw)],
    ..oracle::ALMS_COLLECTOR
};
