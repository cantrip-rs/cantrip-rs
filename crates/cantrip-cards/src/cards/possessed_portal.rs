use cantrip_api::*;
use cantrip_mechanics::{players, replacements, targets::filters, triggers};
use cantrip_oracle as oracle;

fn any_draw(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(_))
}

/// "Each player sacrifices a permanent of their choice unless they discard a card" (CR 101.4, 118.12a, 608.2c): the players choose in
/// turn order, then everything chosen is sacrificed or discarded at once. This artifact may be the permanent.
fn each_player_sacrifices_or_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let order: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &order, |g, player| players::must_sacrifice_or_discard(g, item, player, filters::any, &mut chosen))?;
    g.together(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Draw,
        any_draw,
        replacements::instead_of_drawing,
        "If a player would draw a card, that player skips that draw instead.",
    )],
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        each_player_sacrifices_or_discards,
        "At the beginning of each end step, each player sacrifices a permanent of their choice unless they discard a card.",
    )],
    labels: &["Sacrifice a permanent", "Discard a card"],
    ..oracle::POSSESSED_PORTAL
};
