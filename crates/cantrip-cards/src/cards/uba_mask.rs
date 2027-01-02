use cantrip_api::*;
use cantrip_mechanics::{history, replacements::instead_of_drawing, top_of_library};
use cantrip_oracle as oracle;

fn any_draw(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(_))
}

/// "That player exiles that card face up instead" (CR 614.6, 607.2a): the top card of their library, exiled with this artifact. A
/// player with no card there exiles nothing, and doesn't lose for a draw that never happened (CR 704.5b).
fn exile_that_card(g: &mut dyn Game, asker: &Asker, replaced: &[Replaced]) -> Vec<Together> {
    let [Replaced { before: Proposal::Draw(draw), .. }] = replaced else { return Vec::new() };
    let top = top_of_library(g, draw.player, 1);
    g.exile_with(&top, g.linked_to(asker), false);
    Vec::new()
}

/// "Each player may play lands and cast spells from among cards they exiled with this artifact this turn": a card exiled from a
/// player's library in place of their draw is one they own (CR 400.3), whoever controls this artifact. Timing is the usual one.
fn they_exiled_it_this_turn(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    q.obj(card).owner == player && q.exiled_with(q.linked_to(asker)).contains(&card) && history::arrived_this_turn(q, card)
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Draw,
        any_draw,
        instead_of_drawing,
        "If a player would draw a card, that player exiles that card face up instead.",
    )
    .then(exile_that_card)],
    exile_casts: &[ExileCast {
        text: "Each player may play lands and cast spells from among cards they exiled with this artifact this turn.",
        from: ZoneKind::Exile,
        allows: they_exiled_it_this_turn,
        additional: Cost::NONE,
        any_type: false,
        any_color: false,
        snow_as_any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::UBA_MASK
};
