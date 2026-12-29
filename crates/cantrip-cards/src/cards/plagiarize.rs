use cantrip_api::*;
use cantrip_mechanics::{replacements, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, if target player would draw a card, instead ..." (CR 611.2a, 614.1a): a replacement effect about that player's
/// draws, made by this spell for its controller.
fn plagiarize(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let rule = EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: Some(player) };
    g.add_player_effect(item.controller, item.object, rule, Duration::EndOfTurn);
    Ok(())
}

fn that_player_would_draw(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(d) if q.replacement_player() == Some(d.player))
}

fn skips_that_draw(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    replacements::instead_of_drawing(q, asker, proposal);
}

/// "... and you draw a card" (CR 614.6, 614.5): a draw of the spell's controller, which the effects not yet applied to this draw meet -
/// so two players' Plagiarizes on each other cancel out (the ruling).
fn you_draw(g: &mut dyn Game, asker: &Asker, _: ObjectId, draw: &[Replaced]) -> Vec<Together> {
    replacements::you_draw_a_card(g, asker, draw)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], plagiarize),
    granted_replacements: &[granted_replacement(
        ReplacementKind::Draw,
        that_player_would_draw,
        skips_that_draw,
        "skips that draw, and Plagiarize's controller draws a card instead",
    )
    .then(you_draw)
    .text("Until end of turn, if target player would draw a card, instead that player skips that draw and you draw a card.")],
    ..oracle::PLAGIARIZE
};
